//! Videos with the figures typed by the user.

use rusqlite::Connection;

use super::typed;
use crate::clock::Clock;
use crate::domain::{
    ModVideos, Video, VideoCounts, VideoDay, VideoFigures, VideoHistory, VideoTotals,
};
use crate::error::{CoreError, CoreResult};
use crate::storage::mods;
use crate::storage::videos::{self, Selection};

pub fn histories(
    conn: &Connection,
    clock: &dyn Clock,
    selection: Selection<'_>,
) -> CoreResult<Vec<VideoHistory>> {
    let mut mods = videos::mods(conn)?;
    let mut days = videos::days(conn, clock.today())?;
    Ok(videos::list(conn, selection)?
        .into_iter()
        .map(|stored| {
            let days = days.remove(&stored.id).unwrap_or_default();
            let video = Video {
                id: stored.id,
                platform: stored.platform,
                url: stored.url,
                title: stored.title,
                thumbnail_url: stored.thumbnail_url,
                published_on: stored.published_on,
                account_id: stored.account_id,
                mods: mods.remove(&stored.id).unwrap_or_default(),
                figures: figures(&days),
            };
            VideoHistory { video, days }
        })
        .collect())
}

pub fn one(conn: &Connection, clock: &dyn Clock, id: i64) -> CoreResult<Video> {
    histories(conn, clock, Selection::One(id))?
        .pop()
        .map(|history| history.video)
        .ok_or_else(|| CoreError::InvalidInput(format!("no video {id}")))
}

pub fn of_mod(conn: &Connection, clock: &dyn Clock, mod_uid: &str) -> CoreResult<ModVideos> {
    if mods::reference(conn, mod_uid)?.is_none() {
        return Err(CoreError::ModNotFound(mod_uid.to_owned()));
    }
    let videos = histories(conn, clock, Selection::OfMod(mod_uid))?;
    Ok(ModVideos {
        totals: totals(videos.iter().map(|history| &history.video)),
        videos,
    })
}

pub fn totals<'a>(videos: impl Iterator<Item = &'a Video>) -> VideoTotals {
    videos.fold(VideoTotals::default(), |totals, video| VideoTotals {
        videos: totals.videos.saturating_add(1),
        views: typed::plus(totals.views, video.figures.views.as_ref()),
        likes: typed::plus(totals.likes, video.figures.likes.as_ref()),
        comments: typed::plus(totals.comments, video.figures.comments.as_ref()),
    })
}

/// Each counter is compared with the last day it was typed itself, not with the previous row.
fn figures(days: &[VideoDay]) -> VideoFigures {
    let latest = |counter: fn(&VideoCounts) -> Option<u64>| {
        typed::latest(
            days.iter()
                .filter_map(|reading| Some((reading.day, counter(&reading.counts)?))),
        )
    };
    VideoFigures {
        views: latest(|counts| counts.views),
        likes: latest(|counts| counts.likes),
        comments: latest(|counts| counts.comments),
    }
}
