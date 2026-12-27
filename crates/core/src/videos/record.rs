use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::Transaction;

use super::collect::{Gains, Snapshot};
use super::{ReadingOutcome, Target};
use crate::alerts::{self, VideoFiring, VideoObservation};
use crate::clock::Clock;
use crate::domain::{ActivityKind, ActivitySubject, VideoCounts};
use crate::error::CoreResult;
use crate::storage::videos::{self, FollowedVideo};
use crate::storage::{activity, alerts as rule_store, channels, video_stats};
use crate::sync::Notice;

/// Writes what was read and tells what the rules make of it.
pub fn record(
    tx: &Transaction<'_>,
    clock: &dyn Clock,
    target: &Target,
    snapshot: &Snapshot,
) -> CoreResult<ReadingOutcome> {
    let (channel, today) = (target.current_channel(tx)?, clock.today());
    channels::mark_read(tx, channel.id, &snapshot.channel, clock.now())?;
    channels::record_followers(tx, channel.id, today, snapshot.channel.followers)?;
    videos::refresh(tx, channel.id, &snapshot.videos, today)?;

    // Read again: the user may have followed other videos during the requests.
    let followed = videos::followed(tx, channel.id)?;
    let observations = record_counters(tx, clock, &followed, snapshot)?;
    record_gains(
        tx,
        clock,
        &answered(target, &followed, &snapshot.gains),
        &snapshot.gains,
    )?;
    Ok(ReadingOutcome {
        notices: fire_alerts(tx, clock, &observations)?,
        retry_after_secs: snapshot.gains.retry_after_secs,
    })
}

/// Only the videos that were read before are observed: a first reading is silent.
fn record_counters(
    tx: &Transaction<'_>,
    clock: &dyn Clock,
    followed: &[FollowedVideo],
    snapshot: &Snapshot,
) -> CoreResult<Vec<VideoObservation>> {
    let today = clock.today();
    let before = video_stats::latest_reading(tx, today)?;
    let mut mods = videos::mods_by_video(tx)?;
    let counts: HashMap<&str, VideoCounts> = snapshot
        .videos
        .iter()
        .map(|remote| (remote.external_id.as_str(), remote.counts))
        .collect();
    let mut observations = Vec::new();
    for video in followed {
        let Some(after) = counts.get(video.external_id.as_str()).copied() else {
            continue;
        };
        let before = before.get(&video.id).copied();
        let known = before.map(|before| video_stats::last_known(tx, video.id, today, before));
        video_stats::record(tx, video.id, today, &after)?;
        if let Some((before, known)) = before.zip(known.transpose()?) {
            let mods = mods.remove(&video.id).unwrap_or_default();
            observations.push(VideoObservation {
                video_id: video.id,
                mod_uids: mods.into_iter().map(|reference| reference.uid).collect(),
                before,
                known,
                after,
            });
        }
    }
    Ok(observations)
}

/// Leaves out a video that was unfollowed then followed again during the requests: only its latest
/// days may have been asked, and all its past is needed.
fn answered<'a>(
    target: &Target,
    followed: &'a [FollowedVideo],
    gains: &Gains,
) -> HashMap<&'a str, i64> {
    let asked: HashMap<i64, Option<Date>> = target
        .followed
        .iter()
        .map(|video| (video.id, video.gains_until))
        .collect();
    followed
        .iter()
        .filter(|video| gains.answered.contains(&video.external_id))
        .filter(|video| asked.get(&video.id) == Some(&video.gains_until))
        .map(|video| (video.external_id.as_str(), video.id))
        .collect()
}

fn record_gains(
    tx: &Transaction<'_>,
    clock: &dyn Clock,
    ids: &HashMap<&str, i64>,
    gains: &Gains,
) -> CoreResult<()> {
    for gain in &gains.days {
        if let Some(id) = ids.get(gain.external_id.as_str()) {
            video_stats::record_gain(tx, *id, gain.day, &gain.counts)?;
        }
    }
    for id in ids.values() {
        videos::mark_gains_asked(tx, *id, clock.today())?;
    }
    Ok(())
}

fn fire_alerts(
    tx: &Transaction<'_>,
    clock: &dyn Clock,
    observations: &[VideoObservation],
) -> CoreResult<Vec<Notice>> {
    let rules = rule_store::rules(tx)?;
    let fired = rule_store::fired_for_videos(tx)?;
    alerts::evaluate_videos(&rules, observations, &fired)
        .into_iter()
        .map(|firing| {
            rule_store::record_for_video(tx, &firing)?;
            announce(tx, clock, firing)
        })
        .collect()
}

fn announce(tx: &Transaction<'_>, clock: &dyn Clock, firing: VideoFiring) -> CoreResult<Notice> {
    let subject = ActivitySubject::Video(videos::require(tx, firing.video_id)?.reference);
    let kind = ActivityKind::VideoAlertTriggered {
        trigger: firing.trigger,
        value: firing.value,
        previous: firing.previous,
    };
    let item = activity::insert(tx, subject, clock.now(), false, kind)?;
    Ok(Notice::Alert(item))
}
