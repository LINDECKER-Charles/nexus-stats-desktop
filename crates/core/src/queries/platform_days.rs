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
