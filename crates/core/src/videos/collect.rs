use std::collections::{HashMap, HashSet};

use jiff::ToSpan;
use jiff::civil::Date;

use super::Target;
use crate::clock::Clock;
use crate::days;
use crate::domain::VideoCounts;
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteChannel, RemoteGain, RemoteVideo, VideoPlatform};
use crate::secrets::Secret;
use crate::storage::videos::FollowedVideo;

/// Days asked again: `YouTube` publishes them two or three days late, then corrects them.
const REVISED_DAYS: i32 = 7;

/// Everything one reading brought back.
pub struct Snapshot {
    pub channel: RemoteChannel,
    pub videos: Vec<RemoteVideo>,
    pub gains: Gains,
}

#[derive(Default)]
pub struct Gains {
    /// Videos whose gains were asked and answered today, even when there is none.
    pub answered: HashSet<String>,
    pub days: Vec<RemoteGain>,
    pub retry_after_secs: Option<u64>,
}

/// An access is only lost once a token that was just renewed is refused: everything read with it is
/// erased some time after.
pub async fn collect(
    connections: &dyn Connections,
    clock: &dyn Clock,
    target: &Target,
) -> CoreResult<Snapshot> {
    let (member_id, platform) = (target.member_id, target.channel.platform);
    let reader = connections.reader(platform);
    let token = connections.token(member_id, platform).await?;
    match ask(reader, clock, target, &token).await {
        Err(CoreError::PlatformRefused(_)) => {
            let token = connections.renew(member_id, platform, &token).await?;
            ask(reader, clock, target, &token).await
        }
        answer => answer,
    }
}

async fn ask(
    reader: &dyn VideoPlatform,
    clock: &dyn Clock,
    target: &Target,
    token: &Secret,
) -> CoreResult<Snapshot> {
    let channel = reader.channel(token).await?;
    if channel.external_id != target.channel.external_id {
        return Err(CoreError::PlatformRefused(
            "the access is that of another account".to_owned(),
        ));
    }
    let mut videos = reader.videos(token).await?;
    videos.retain(|video| video.visibility.is_read(target.unlisted));
    let requests = plan(clock, &target.followed, &videos);
    Ok(Snapshot {
        channel,
        videos,
        gains: ask_gains(reader, token, requests, clock.today()).await?,
    })
}

struct Request {
    external_ids: Vec<String>,
    from: Date,
}

/// At most two requests: the videos that were just followed need all their past, the others only the
/// latest days.
fn plan(clock: &dyn Clock, followed: &[FollowedVideo], listed: &[RemoteVideo]) -> Vec<Request> {
    let today = clock.today();
    let known: HashMap<&str, Option<Date>> = followed
        .iter()
        .map(|video| (video.external_id.as_str(), video.gains_until))
        .collect();
    let (mut whole_past, mut latest_days) = (Vec::new(), Vec::new());
    for video in listed {
        match known.get(video.external_id.as_str()) {
            Some(None) => whole_past.push((video, first_day(clock, video))),
            Some(Some(until)) if *until != today => {
                // It is ahead when the clock went back.
                let revised = (*until).min(today).saturating_sub(REVISED_DAYS.days());
                latest_days.push((video, first_day(clock, video).max(revised)));
            }
            _ => {}
        }
    }
    [whole_past, latest_days]
        .into_iter()
        .filter_map(|videos| {
            let from = videos.iter().map(|(_, first)| *first).min()?;
            let ids = videos.iter().map(|(video, _)| video.external_id.clone());
            Some(Request {
                external_ids: ids.collect(),
                from: from.min(today),
            })
        })
        .collect()
}

/// The days of a platform are not those of the user: the first one may have begun the day before.
fn first_day(clock: &dyn Clock, video: &RemoteVideo) -> Date {
    days::previous(clock.day_of(video.published_at))
}

/// Gains are optional: a passing failure leaves them for the next reading, without losing the
/// counters. An access that is refused stops everything.
async fn ask_gains(
    reader: &dyn VideoPlatform,
    token: &Secret,
    requests: Vec<Request>,
    today: Date,
) -> CoreResult<Gains> {
    let mut gains = Gains::default();
    for Request { external_ids, from } in requests {
        match reader.gains(token, &external_ids, from, today).await {
            Ok(days) => {
                gains.days.extend(days.unwrap_or_default());
                gains.answered.extend(external_ids);
            }
            Err(error @ (CoreError::PlatformRefused(_) | CoreError::NotConnected)) => {
                return Err(error);
            }
            Err(error) => {
                log::warn!("the gains of the videos are left for the next reading: {error}");
                if let CoreError::RateLimited { retry_after_secs } = error {
                    gains.retry_after_secs = retry_after_secs;
                }
                break;
            }
        }
    }
    // What a platform would say of a day without any figure is that it does not know.
    gains
        .days
        .retain(|gain| gain.counts != VideoCounts::default());
    Ok(gains)
}
