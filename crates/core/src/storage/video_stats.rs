//! Counters of the followed videos: what was read each day, and what the platform says of a day.

use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, Row, named_params};

use super::convert::{day as day_column, optional_count, optional_day, to_db};
use crate::alerts::PreviousCounts;
use crate::domain::{CounterReading, PreviousReading, VideoCounts, VideoDay, VideoFigures};
use crate::error::CoreResult;

/// Replaces what was read earlier the same day.
pub fn record(conn: &Connection, video_id: i64, day: Date, counts: &VideoCounts) -> CoreResult<()> {
    let upsert = "INSERT INTO video_stats (video_id, day, views, likes, comments)
                  VALUES (:video_id, :day, :views, :likes, :comments)
                  ON CONFLICT (video_id, day) DO UPDATE
                  SET views = excluded.views, likes = excluded.likes,
                      comments = excluded.comments";
    write(conn, upsert, video_id, day, counts)
}

/// Replaces what the platform said of that day before.
pub fn record_gain(
    conn: &Connection,
    video_id: i64,
    day: Date,
    counts: &VideoCounts,
) -> CoreResult<()> {
    let upsert = "INSERT INTO video_gains (video_id, day, views, likes, comments)
                  VALUES (:video_id, :day, :views, :likes, :comments)
                  ON CONFLICT (video_id, day) DO UPDATE
                  SET views = excluded.views, likes = excluded.likes,
                      comments = excluded.comments";
    write(conn, upsert, video_id, day, counts)
}

fn write(
    conn: &Connection,
    upsert: &str,
    video_id: i64,
    day: Date,
    counts: &VideoCounts,
) -> CoreResult<()> {
    conn.prepare_cached(upsert)?.execute(named_params! {
        ":video_id": video_id,
        ":day": day.to_string(),
        ":views": counts.views.map(to_db),
        ":likes": counts.likes.map(to_db),
        ":comments": counts.comments.map(to_db),
    })?;
    Ok(())
}

/// Latest figures of every followed video that was read, each counter next to its last known value
/// of an earlier day.
pub fn figures(conn: &Connection, today: Date) -> CoreResult<HashMap<i64, VideoFigures>> {
    let mut statement = conn.prepare_cached(
        "SELECT v.id, l.day, l.views, l.likes, l.comments,
                w.day AS views_day, w.views AS views_before,
                k.day AS likes_day, k.likes AS likes_before,
                c.day AS comments_day, c.comments AS comments_before
         FROM videos v
         JOIN video_stats l ON l.video_id = v.id AND l.day =
             (SELECT MAX(day) FROM video_stats WHERE video_id = v.id AND day <= ?1)
         LEFT JOIN video_stats w ON w.video_id = v.id AND w.day =
             (SELECT MAX(day) FROM video_stats
              WHERE video_id = v.id AND day < l.day AND views IS NOT NULL)
         LEFT JOIN video_stats k ON k.video_id = v.id AND k.day =
             (SELECT MAX(day) FROM video_stats
              WHERE video_id = v.id AND day < l.day AND likes IS NOT NULL)
         LEFT JOIN video_stats c ON c.video_id = v.id AND c.day =
             (SELECT MAX(day) FROM video_stats
              WHERE video_id = v.id AND day < l.day AND comments IS NOT NULL)
         WHERE v.followed",
    )?;
    let rows = statement.query_map([today.to_string()], |row| {
        let figures = VideoFigures {
            views: reading(row, "views", "views_day", "views_before")?,
            likes: reading(row, "likes", "likes_day", "likes_before")?,
            comments: reading(row, "comments", "comments_day", "comments_before")?,
        };
        Ok((row.get("id")?, figures))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn reading(
    row: &Row<'_>,
    counter: &str,
    day_before: &str,
    value_before: &str,
) -> rusqlite::Result<Option<CounterReading>> {
    let Some(value) = optional_count(row, counter)? else {
        return Ok(None);
    };
    let before = optional_day(row, day_before)?.zip(optional_count(row, value_before)?);
    Ok(Some(CounterReading {
        value,
        day: day_column(row, "day")?,
        previous: before.map(|(day, value)| PreviousReading { value, day }),
    }))
}

/// Counters at the latest reading of every video, whatever its day.
///
/// A change of time zone or of system clock can bring an earlier day back. The rows of the days
/// after it still count, each counter by its highest value: nothing they announced is repeated.
pub fn latest_reading(conn: &Connection, today: Date) -> CoreResult<HashMap<i64, PreviousCounts>> {
    let mut statement = conn.prepare_cached(
        "SELECT s.* FROM videos v JOIN video_stats s ON s.video_id = v.id
         WHERE v.followed AND s.day >= COALESCE(
             (SELECT MAX(day) FROM video_stats WHERE video_id = v.id AND day <= ?1), '')
         ORDER BY s.video_id, s.day",
    )?;
    let mut rows = statement.query([today.to_string()])?;
    let mut latest: HashMap<i64, PreviousCounts> = HashMap::new();
    while let Some(row) = rows.next()? {
        let day = day_column(row, "day")?;
        let counts = counts(row, ["views", "likes", "comments"])?;
        latest
            .entry(row.get("video_id")?)
            .and_modify(|first| {
                raise(&mut first.views, counts.views, day);
                raise(&mut first.likes, counts.likes, day);
                raise(&mut first.comments, counts.comments, day);
            })
            .or_insert_with(|| {
                let known = |value: Option<u64>| value.map(|value| PreviousReading { value, day });
                PreviousCounts {
                    views: known(counts.views),
                    likes: known(counts.likes),
                    comments: known(counts.comments),
                }
            });
    }
    Ok(latest)
}

/// Completes the latest reading of a video: a counter that it did not give takes its last known
/// value, whatever its age.
pub fn last_known(
    conn: &Connection,
    video_id: i64,
    today: Date,
    latest: PreviousCounts,
) -> CoreResult<PreviousCounts> {
    let find = |reading: Option<PreviousReading>, counter: &str| match reading {
        Some(reading) => Ok(Some(reading)),
        None => last_value(conn, video_id, today, counter),
    };
    Ok(PreviousCounts {
        views: find(latest.views, "views")?,
        likes: find(latest.likes, "likes")?,
        comments: find(latest.comments, "comments")?,
    })
}

fn last_value(
    conn: &Connection,
    video_id: i64,
    today: Date,
    counter: &str,
) -> CoreResult<Option<PreviousReading>> {
    let query = format!(
        "SELECT day, {counter} AS value FROM video_stats
         WHERE video_id = ?1 AND day <= ?2 AND {counter} IS NOT NULL
         ORDER BY day DESC LIMIT 1"
    );
    let mut statement = conn.prepare_cached(&query)?;
    let reading = statement.query_row((video_id, today.to_string()), |row| {
        let value = optional_count(row, "value")?.unwrap_or_default();
        let day = day_column(row, "day")?;
        Ok(PreviousReading { value, day })
    });
    Ok(reading.optional()?)
}

/// A counter that the latest reading did not give stays unknown.
fn raise(reading: &mut Option<PreviousReading>, later: Option<u64>, day: Date) {
    if let (Some(reading), Some(value)) = (reading, later)
        && value > reading.value
    {
        *reading = PreviousReading { value, day };
    }
}

/// Days with a figure up to `today`, oldest first.
pub fn days(conn: &Connection, video_id: i64, today: Date) -> CoreResult<Vec<VideoDay>> {
    let mut statement = conn.prepare_cached(
        "SELECT d.day, s.views, s.likes, s.comments,
                g.views AS views_gained, g.likes AS likes_gained, g.comments AS comments_gained
         FROM (SELECT day FROM video_stats WHERE video_id = ?1
               UNION SELECT day FROM video_gains WHERE video_id = ?1) d
         LEFT JOIN video_stats s ON s.video_id = ?1 AND s.day = d.day
         LEFT JOIN video_gains g ON g.video_id = ?1 AND g.day = d.day
         WHERE d.day <= ?2
         ORDER BY d.day",
    )?;
    let rows = statement.query_map((video_id, today.to_string()), |row| {
        let gained = counts(row, ["views_gained", "likes_gained", "comments_gained"])?;
        Ok(VideoDay {
            day: day_column(row, "day")?,
            totals: counts(row, ["views", "likes", "comments"])?,
            gained: (!gained.is_unknown()).then_some(gained),
        })
    })?;
    let mut days = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    days.retain(|day| day.gained.is_some() || !day.totals.is_unknown());
    Ok(days)
}

/// Expects the columns of the views, the likes and the comments, in this order.
fn counts(row: &Row<'_>, columns: [&str; 3]) -> rusqlite::Result<VideoCounts> {
    let [views, likes, comments] = columns;
    Ok(VideoCounts {
        views: optional_count(row, views)?,
        likes: optional_count(row, likes)?,
        comments: optional_count(row, comments)?,
    })
}
