//! Videos and channels, as last read. Counters are shown as the platforms gave them: they are only
//! ever added up within one platform.

use std::collections::HashMap;

use rusqlite::Connection;

use super::typed;
use crate::clock::Clock;
use crate::domain::{
    Channel, CounterReading, ModRef, ModVideos, Platform, PlatformTotals, Video, VideoFigures,
    VideoHistory, VideosOverview,
};
use crate::error::{CoreError, CoreResult};
use crate::storage::channels::{self, StoredChannel};
use crate::storage::videos::{self, Selection, StoredVideo};
use crate::storage::{mods, video_stats};
use crate::videos::access;
use crate::videos::suggestions::Suggester;

pub fn overview(conn: &Connection, clock: &dyn Clock) -> CoreResult<VideosOverview> {
    let channels = channels(conn, clock)?;
    let videos = load(conn, clock, Selection::Followed)?;
    Ok(VideosOverview {
        totals: totals(&channels, &videos),
        channels,
        videos,
        not_followed: videos::count_not_followed(conn)?,
    })
}

/// Every video of the channels, most recently published first.
pub fn library(conn: &Connection, clock: &dyn Clock) -> CoreResult<Vec<Video>> {
    load(conn, clock, Selection::Everything)
}

pub fn history(conn: &Connection, clock: &dyn Clock, id: i64) -> CoreResult<VideoHistory> {
    let stored = videos::require(conn, id)?;
    Ok(VideoHistory {
        video: Details::load(conn, clock)?.complete(stored),
        days: video_stats::days(conn, id, clock.today())?,
    })
}

pub fn of_mod(conn: &Connection, clock: &dyn Clock, uid: &str) -> CoreResult<ModVideos> {
    if mods::reference(conn, uid)?.is_none() {
        return Err(CoreError::ModNotFound(uid.to_owned()));
    }
    let videos = load(conn, clock, Selection::About(uid))?;
    Ok(ModVideos {
        totals: totals(&channels(conn, clock)?, &videos),
        videos,
    })
}

pub fn channel(conn: &Connection, clock: &dyn Clock, platform: Platform) -> CoreResult<Channel> {
    describe(conn, clock, channels::require(conn, platform)?)
}

fn channels(conn: &Connection, clock: &dyn Clock) -> CoreResult<Vec<Channel>> {
    channels::all(conn)?
        .into_iter()
        .map(|stored| describe(conn, clock, stored))
        .collect()
}

fn describe(conn: &Connection, clock: &dyn Clock, stored: StoredChannel) -> CoreResult<Channel> {
    Ok(Channel {
        followers: channels::followers(conn, stored.id, clock.today())?,
        erased_on: access::erased_on(&stored, clock),
        platform: stored.platform,
        name: stored.name,
        url: stored.url,
        last_read_at: stored.last_read_at,
        last_error: stored.last_error,
    })
}

fn load(conn: &Connection, clock: &dyn Clock, selection: Selection<'_>) -> CoreResult<Vec<Video>> {
    let stored = videos::list(conn, selection)?;
    let mut details = Details::load(conn, clock)?;
    Ok(stored
        .into_iter()
        .map(|video| details.complete(video))
        .collect())
}

/// What is known of the videos beyond what their platform lists.
struct Details {
    mods: HashMap<i64, Vec<ModRef>>,
    figures: HashMap<i64, VideoFigures>,
    suggester: Suggester,
}

impl Details {
    fn load(conn: &Connection, clock: &dyn Clock) -> CoreResult<Self> {
        Ok(Self {
            mods: videos::mods_by_video(conn)?,
            figures: video_stats::figures(conn, clock.today())?,
            suggester: Suggester::new(mods::public_references(conn)?),
        })
    }

    fn complete(&mut self, stored: StoredVideo) -> Video {
        let id = stored.reference.id;
        let mods = self.mods.remove(&id).unwrap_or_default();
        let suggested_mods = if mods.is_empty() {
            self.suggester
                .suggest(&stored.reference.title, &stored.description)
        } else {
            Vec::new()
        };
        Video {
            reference: stored.reference,
            visibility: stored.visibility,
            published_at: stored.published_at,
            followed: stored.followed,
            mods,
            suggested_mods,
            figures: self.figures.remove(&id).unwrap_or_default(),
        }
    }
}

/// In the order of the channels, for those with a video among `videos`.
fn totals(channels: &[Channel], videos: &[Video]) -> Vec<PlatformTotals> {
    channels
        .iter()
        .filter_map(|channel| of_platform(channel.platform, videos))
        .collect()
}

fn of_platform(platform: Platform, videos: &[Video]) -> Option<PlatformTotals> {
    let figures: Vec<VideoFigures> = videos
        .iter()
        .filter(|video| video.reference.platform == platform)
        .map(|video| video.figures)
        .collect();
    let total = |counter: fn(&VideoFigures) -> Option<CounterReading>| {
        typed::total(figures.iter().map(|it| counter(it).map(|it| it.value)))
    };
    (!figures.is_empty()).then(|| PlatformTotals {
        platform,
        videos: u32::try_from(figures.len()).unwrap_or(u32::MAX),
        views: total(|it| it.views),
        likes: total(|it| it.likes),
        comments: total(|it| it.comments),
    })
}
