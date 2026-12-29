//! What the followed videos of each platform did on a day: totals as known at the end of that day
//! and the day before. Video periods also use changes between readings of the same counter.

use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::{Connection, Row, named_params};

use super::typed;
use crate::clock::Clock;
use crate::days;
use crate::domain::{
    CounterOfDay, CounterTotal, DailyVideo, PlatformDay, VideoChanges, VideoCounter, VideoCounts,
    VideoPartial, VideoPeriod,
};
use crate::error::CoreResult;
use crate::storage::channels::{self, StoredChannel};
use crate::storage::convert::{instant, optional_count, optional_day, to_db, to_json};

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
pub fn videos_on(conn: &Connection, clock: &dyn Clock, day: Date) -> CoreResult<Vec<DailyVideo>> {
    use crate::storage::videos;

    let mut links = videos::mods_by_video(conn)?;
    let dates: Vec<_> = days::window(day, 31).collect();
    let mut history = readings(conn, &dates)?;
    let mut statement = conn.prepare_cached(
        "SELECT v.id, c.platform, v.url AS video_url, v.title, v.published_at,
                v.thumbnail_url AS video_thumbnail_url, s.day, s.views, s.likes, s.comments
         FROM videos v JOIN channels c ON c.id=v.channel_id
         LEFT JOIN video_stats s ON s.video_id=v.id AND s.day=
            (SELECT MAX(day) FROM video_stats WHERE video_id=v.id AND day<=:day)
         WHERE v.followed ORDER BY v.published_at DESC, v.id DESC",
    )?;
    let rows = statement.query_map(named_params! { ":day": day.to_string() }, |row| {
        let id = row.get("id")?;
        let published_on = clock.day_of(instant(row, "published_at")?);
        let readings = history.remove(&id).unwrap_or_default();
        let readings = &readings[..dates.len()];
        Ok(DailyVideo {
            published_on,
            video: videos::reference_from_row(row, id)?,
            mods: links.remove(&id).unwrap_or_default(),
            read_on: optional_day(row, "day")?,
            totals: counts(row)?,
            gained: readings
                .last()
                .map_or_else(VideoCounts::default, |r| r.gained),
            periods: [1, 7, 30]
                .into_iter()
                .map(|days| period(days, &dates, readings, published_on))
                .collect(),
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[derive(Clone, Copy, Default)]
struct Reading {
    totals: VideoCounts,
    gained: VideoCounts,
}

/// One batch for all followed videos, with one extra day for the 30-day baseline. Index each
/// calendar day explicitly so a missing reading can never silently take the place of yesterday's.
fn readings(conn: &Connection, dates: &[Date]) -> CoreResult<HashMap<i64, [Reading; 31]>> {
    let mut statement = conn.prepare_cached(
        "SELECT v.id, d.key, s.views, s.likes, s.comments,
                g.views AS gained_views, g.likes AS gained_likes, g.comments AS gained_comments
         FROM videos v CROSS JOIN json_each(?1) d
         LEFT JOIN video_stats s ON s.video_id = v.id AND s.day = d.value
         LEFT JOIN video_gains g ON g.video_id = v.id AND g.day = d.value
         WHERE v.followed AND (s.day IS NOT NULL OR g.day IS NOT NULL)",
    )?;
    let mut history: HashMap<i64, [Reading; 31]> = HashMap::new();
    let mut rows = statement.query([to_json(&dates)?])?;
    while let Some(row) = rows.next()? {
        let index = usize::from(row.get::<_, u8>("key")?);
        history.entry(row.get("id")?).or_default()[index] = Reading {
            totals: counts(row)?,
            gained: VideoCounts {
                views: optional_count(row, "gained_views")?,
                likes: optional_count(row, "gained_likes")?,
                comments: optional_count(row, "gained_comments")?,
            },
        };
    }
    Ok(history)
}

fn period(days: u8, dates: &[Date], readings: &[Reading], published_on: Date) -> VideoPeriod {
    let first = dates.len().saturating_sub(usize::from(days));
    let published = dates.partition_point(|day| *day < published_on);
    let measure = |counter| change(counter, readings, first, published);
    let views = measure(VideoCounter::Views);
    let likes = measure(VideoCounter::Likes);
    let comments = measure(VideoCounter::Comments);
    VideoPeriod {
        days,
        gained: VideoChanges {
            views: views.value,
            likes: likes.value,
            comments: comments.value,
        },
        partial: VideoPartial {
            views: views.partial,
            likes: likes.partial,
            comments: comments.partial,
        },
        observed: views.observed || likes.observed || comments.observed,
    }
}

struct Change {
    value: Option<i64>,
    partial: bool,
    observed: bool,
}

/// A difference can cover several days inside the window, never days outside it. A reported
/// gain closes the interval: a later difference must start from a fresh total to avoid overlap.
fn change(counter: VideoCounter, readings: &[Reading], first: usize, published: usize) -> Change {
    let mut previous = if published < first {
        readings[first - 1]
            .totals
            .get(counter)
            .map(|value| (first, to_db(value)))
    } else {
        None
    };
    let mut covered = 0;
    let mut sum = 0_i64;
    let mut observed = false;
    let mut reported = false;
    for (index, reading) in readings.iter().enumerate().skip(first) {
        // A platform's calendar can put the first views before the local publication date.
        // Honour these reports but never add those views again through a zero baseline.
        if index == published
            && !readings[..published]
                .iter()
                .any(|r| r.gained.get(counter).is_some())
        {
            previous = Some((index, 0));
        }
        let total = reading
            .totals
            .get(counter)
            .map(to_db)
            .filter(|_| index >= published);
        if let Some(gained) = reading.gained.get(counter) {
            sum = sum.saturating_add(to_db(gained));
            reported = true;
            covered += usize::from(index >= published);
            previous = None;
        } else if let (Some((start, before)), Some(now)) = (previous, total) {
            sum = sum.saturating_add(now - before);
            covered += index + 1 - start;
            observed = true;
        }
        if let Some(now) = total {
            previous = Some((index + 1, now));
        }
    }
    let known = reported || observed;
    Change {
        value: known.then_some(sum),
        partial: known && covered < readings.len() - first.max(published),
        observed,
    }
}
