use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, params};

use super::{Clip, Event, Snapshot, require};
use crate::domain::VideoCounts;
use crate::error::CoreResult;
use crate::storage::{channels, convert::to_json, video_stats, videos};

pub(super) fn apply(conn: &Connection, channel: i64, data: &Snapshot) -> CoreResult<bool> {
    conn.execute(
        "UPDATE channels SET name=?2, url=?3, authorized_at=?4, last_read_at=?5 WHERE id=?1",
        (
            channel,
            &data.name,
            &data.url,
            data.authorized_at,
            data.last_read_at,
        ),
    )?;
    for row in &data.followers {
        channels::record_followers(conn, channel, row.day, row.followers)?;
    }
    let mut existing = catalogue(conn, channel)?;
    let mut erased = false;
    for video in &data.videos {
        let before = existing.remove(&video.external_id);
        require(before.as_ref().is_none_or(|(_, _, v)| v != "private"))?;
        let id = upsert(conn, channel, video)?;
        if video.followed {
            follow(conn, id, video)?;
        } else if before.is_some_and(|(_, followed, _)| followed) {
            videos::unfollow(conn, id)?;
            erased = true;
        }
    }
    for (id, _, _) in existing.into_values() {
        conn.execute("DELETE FROM videos WHERE id=?1", [id])?;
        erased = true;
    }
    Ok(erased)
}

type Existing = HashMap<String, (i64, bool, String)>;
fn catalogue(conn: &Connection, channel: i64) -> CoreResult<Existing> {
    Ok(conn
        .prepare_cached(
            "SELECT id, external_id, followed, visibility FROM videos WHERE channel_id=?1",
        )?
        .query_map([channel], |row| {
            Ok((
                row.get::<_, String>(1)?,
                (
                    row.get::<_, i64>(0)?,
                    row.get::<_, bool>(2)?,
                    row.get::<_, String>(3)?,
                ),
            ))
        })?
        .collect::<rusqlite::Result<HashMap<_, _>>>()?)
}

fn upsert(conn: &Connection, channel: i64, v: &Clip) -> CoreResult<i64> {
    Ok(conn
        .prepare_cached(
            "INSERT INTO videos (channel_id, external_id, url, title, description, thumbnail_url,
             visibility, published_at, missing_since, gains_until)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
         ON CONFLICT(channel_id, external_id) DO UPDATE SET
             url=excluded.url, title=excluded.title, description=excluded.description,
             thumbnail_url=excluded.thumbnail_url, visibility=excluded.visibility,
             published_at=excluded.published_at, missing_since=excluded.missing_since,
             gains_until=excluded.gains_until RETURNING id",
        )?
        .query_row(
            params![
                channel,
                v.external_id,
                v.url,
                v.title,
                v.description,
                v.thumbnail_url,
                v.visibility,
                v.published_at,
                v.missing_since.map(|d| d.to_string()),
                v.gains_until.map(|d| d.to_string())
            ],
            |row| row.get(0),
        )?)
}

fn follow(conn: &Connection, id: i64, video: &Clip) -> CoreResult<()> {
    videos::follow(conn, id, &video.mod_uids)?;
    for (rows, gain) in [(&video.stats, false), (&video.gains, true)] {
        for row in rows {
            let counts = VideoCounts {
                views: row.views,
                likes: row.likes,
                comments: row.comments,
            };
            if gain {
                video_stats::record_gain(conn, id, row.day, &counts)?;
            } else {
                video_stats::record(conn, id, row.day, &counts)?;
            }
        }
    }
    activity(conn, id, &video.activity)
}

fn activity(conn: &Connection, id: i64, events: &[Event]) -> CoreResult<()> {
    let existing = conn
        .prepare_cached(
            "SELECT occurred_at, kind FROM activity WHERE video_id=?1 AND category='video'",
        )?
        .query_map([id], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<HashSet<_>>>()?;
    let mut insert = conn.prepare_cached(
        "INSERT INTO activity (video_id, occurred_at, read, category, kind)
         VALUES (?1, ?2, ?3, 'video', ?4)",
    )?;
    let mut mark = conn.prepare_cached(
        "UPDATE activity SET read=1 WHERE video_id=?1 AND occurred_at=?2 AND kind=?3 AND read=0",
    )?;
    for event in events {
        let key = (event.occurred_at, to_json(&event.kind)?);
        if !existing.contains(&key) {
            insert.execute((id, key.0, event.read, key.1))?;
        } else if event.read {
            mark.execute((id, key.0, key.1))?;
        }
    }
    Ok(())
}
