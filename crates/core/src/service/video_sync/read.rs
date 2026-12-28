use jiff::civil::Date;
use rusqlite::{Connection, Row};

use super::{Audience, Clip, Event, Reading, Snapshot};
use crate::error::CoreResult;
use crate::storage::channels::StoredChannel;
use crate::storage::convert::{day, json, optional_count, optional_day};

pub(super) fn snapshot(
    conn: &Connection,
    member: u32,
    channel: StoredChannel,
    today: Date,
) -> CoreResult<Snapshot> {
    let followers = rows(
        conn,
        "SELECT day, followers FROM channel_stats WHERE channel_id=?1 ORDER BY day",
        channel.id,
        |row| {
            Ok(Audience {
                day: day(row, "day")?,
                followers: optional_count(row, "followers")?,
            })
        },
    )?;
    let videos = catalogue(conn, channel.id, today)?;
    Ok(Snapshot {
        version: 1,
        member,
        scope: channel.platform,
        external_id: channel.external_id,
        name: channel.name,
        url: channel.url,
        authorized_at: channel.authorized_at.as_second(),
        last_read_at: channel.last_read_at.map(jiff::Timestamp::as_second),
        followers,
        videos,
    })
}

fn catalogue(conn: &Connection, channel: i64, today: Date) -> CoreResult<Vec<Clip>> {
    let mut videos = Vec::new();
    let mut statement = conn.prepare_cached(
        "SELECT * FROM videos WHERE channel_id=?1 AND visibility <> 'private' ORDER BY external_id",
    )?;
    let mut records = statement.query([channel])?;
    while let Some(row) = records.next()? {
        let item = clip(conn, row)?;
        if !item.expired(today) {
            videos.push(item);
        }
    }
    Ok(videos)
}

fn clip(conn: &Connection, row: &Row<'_>) -> CoreResult<Clip> {
    let id = row.get("id")?;
    let mut clip = Clip {
        external_id: row.get("external_id")?,
        url: row.get("url")?,
        title: row.get("title")?,
        description: row.get("description")?,
        thumbnail_url: row.get("thumbnail_url")?,
        visibility: row.get("visibility")?,
        published_at: row.get("published_at")?,
        missing_since: optional_day(row, "missing_since")?,
        followed: row.get("followed")?,
        gains_until: optional_day(row, "gains_until")?,
        mod_uids: vec![],
        stats: vec![],
        gains: vec![],
        activity: vec![],
    };
    if clip.followed {
        history(conn, id, &mut clip)?;
    }
    Ok(clip)
}

fn history(conn: &Connection, id: i64, clip: &mut Clip) -> CoreResult<()> {
    clip.mod_uids = rows(
        conn,
        "SELECT mod_uid FROM video_mods WHERE video_id=?1 ORDER BY mod_uid",
        id,
        |row| row.get(0),
    )?;
    clip.stats = rows(
        conn,
        "SELECT * FROM video_stats WHERE video_id=?1 ORDER BY day",
        id,
        reading,
    )?;
    clip.gains = rows(
        conn,
        "SELECT * FROM video_gains WHERE video_id=?1 ORDER BY day",
        id,
        reading,
    )?;
    clip.activity = rows(conn,
            "SELECT occurred_at, MAX(read) AS read, kind FROM activity
             WHERE video_id=?1 AND category='video' GROUP BY occurred_at, kind ORDER BY occurred_at, kind",
            id, |row| Ok(Event { occurred_at: row.get(0)?, read: row.get(1)?, kind: json(row, "kind")? }))?;
    Ok(())
}

fn reading(row: &Row<'_>) -> rusqlite::Result<Reading> {
    Ok(Reading {
        day: day(row, "day")?,
        views: optional_count(row, "views")?,
        likes: optional_count(row, "likes")?,
        comments: optional_count(row, "comments")?,
    })
}

fn rows<T>(
    conn: &Connection,
    sql: &str,
    id: i64,
    decode: fn(&Row<'_>) -> rusqlite::Result<T>,
) -> CoreResult<Vec<T>> {
    Ok(conn
        .prepare_cached(sql)?
        .query_map([id], decode)?
        .collect::<rusqlite::Result<_>>()?)
}
