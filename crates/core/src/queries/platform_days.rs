//! What the followed videos of each platform did on a day: totals as known at the end of that day
//! and of the day before, and the gains the platform gives itself. Nothing is subtracted here.

use jiff::civil::Date;
use rusqlite::{Connection, Row, named_params};

use super::typed;
use crate::days;
use crate::domain::{CounterOfDay, CounterTotal, PlatformDay, VideoCounts};
use crate::error::CoreResult;
use crate::storage::channels::{self, StoredChannel};
use crate::storage::convert::{optional_count, optional_day};

/// One entry per connected channel, in their order.
pub fn of_day(conn: &Connection, day: Date) -> CoreResult<Vec<PlatformDay>> {
    channels::all(conn)?
        .iter()
        .map(|channel| of_channel(conn, channel, day))
        .collect()
}

fn of_channel(conn: &Connection, channel: &StoredChannel, day: Date) -> CoreResult<PlatformDay> {
    let eve = days::previous(day);
    let latest = latest_counts(conn, channel.id, day)?;
    let before = latest_counts(conn, channel.id, eve)?;
    let gained = gains(conn, channel.id, day)?;
    let counter = |pick: fn(&VideoCounts) -> Option<u64>| CounterOfDay {
        total: typed::total(latest.iter().map(pick)),
        previous: known(typed::total(before.iter().map(pick))),
        gained: pick(&gained),
    };
    Ok(PlatformDay {
        platform: channel.platform,
        videos: u32::try_from(latest.len()).unwrap_or(u32::MAX),
        read_on: last_read(conn, channel.id, day)?,
        previous_on: last_read(conn, channel.id, eve)?,
        views: counter(|it| it.views),
        likes: counter(|it| it.likes),
        comments: counter(|it| it.comments),
        followers: channels::followers(conn, channel.id, day)?,
    })
}

fn known(total: CounterTotal) -> Option<CounterTotal> {
    total.value.map(|_| total)
}

/// Counters of the latest reading of each followed video up to that day, all unknown for a video
/// that was not read by then.
fn latest_counts(conn: &Connection, channel: i64, day: Date) -> CoreResult<Vec<VideoCounts>> {
    let mut statement = conn.prepare_cached(
        "SELECT s.views, s.likes, s.comments
         FROM videos v
         LEFT JOIN video_stats s ON s.video_id = v.id AND s.day =
             (SELECT MAX(day) FROM video_stats WHERE video_id = v.id AND day <= :day)
         WHERE v.channel_id = :channel AND v.followed",
    )?;
    let rows = statement.query_map(
        named_params! { ":channel": channel, ":day": day.to_string() },
        counts,
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// A platform publishes a day for the whole channel at once: a followed video without a gain that
/// day gained nothing.
fn gains(conn: &Connection, channel: i64, day: Date) -> CoreResult<VideoCounts> {
    let mut statement = conn.prepare_cached(
        "SELECT SUM(g.views) AS views, SUM(g.likes) AS likes, SUM(g.comments) AS comments
         FROM video_gains g JOIN videos v ON v.id = g.video_id
         WHERE v.channel_id = :channel AND v.followed AND g.day = :day",
    )?;
    Ok(statement.query_row(
        named_params! { ":channel": channel, ":day": day.to_string() },
        counts,
    )?)
}

fn last_read(conn: &Connection, channel: i64, day: Date) -> CoreResult<Option<Date>> {
    let mut statement = conn.prepare_cached(
        "SELECT MAX(s.day) AS day
         FROM video_stats s JOIN videos v ON v.id = s.video_id
         WHERE v.channel_id = :channel AND v.followed AND s.day <= :day",
    )?;
    Ok(statement.query_row(
        named_params! { ":channel": channel, ":day": day.to_string() },
        |row| optional_day(row, "day"),
    )?)
}

fn counts(row: &Row<'_>) -> rusqlite::Result<VideoCounts> {
    Ok(VideoCounts {
        views: optional_count(row, "views")?,
        likes: optional_count(row, "likes")?,
        comments: optional_count(row, "comments")?,
    })
}

/// Keep mod links outside the counters query so a shared video cannot multiply the totals.
pub fn videos_on(conn: &Connection, day: Date) -> CoreResult<Vec<crate::domain::DailyVideo>> {
    use crate::storage::videos;

    let mut links = videos::mods_by_video(conn)?;
    let mut statement = conn.prepare_cached(
        "SELECT v.id, c.platform, v.url AS video_url, v.title,
                v.thumbnail_url AS video_thumbnail_url, s.day, s.views, s.likes, s.comments,
                g.views AS gained_views, g.likes AS gained_likes, g.comments AS gained_comments
         FROM videos v JOIN channels c ON c.id=v.channel_id
         LEFT JOIN video_stats s ON s.video_id=v.id AND s.day=
            (SELECT MAX(day) FROM video_stats WHERE video_id=v.id AND day<=:day)
         LEFT JOIN video_gains g ON g.video_id=v.id AND g.day=:day
         WHERE v.followed ORDER BY v.published_at DESC, v.id DESC",
    )?;
    let rows = statement.query_map(named_params! { ":day": day.to_string() }, |row| {
        let id = row.get("id")?;
        Ok(crate::domain::DailyVideo {
            video: videos::reference_from_row(row, id)?,
            mods: links.remove(&id).unwrap_or_default(),
            read_on: optional_day(row, "day")?,
            totals: counts(row)?,
            gained: VideoCounts {
                views: optional_count(row, "gained_views")?,
                likes: optional_count(row, "gained_likes")?,
                comments: optional_count(row, "gained_comments")?,
            },
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
