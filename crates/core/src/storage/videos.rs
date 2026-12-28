//! Videos of the channels, followed or not, and the mods they are about.

use std::collections::{HashMap, HashSet};

use jiff::civil::Date;
use jiff::{Timestamp, ToSpan};
use rusqlite::{Connection, OptionalExtension, Row, named_params};

use super::convert::{instant, optional_day};
use super::mods;
use crate::domain::{ModRef, VideoRef, Visibility};
use crate::error::{CoreError, CoreResult};
use crate::platforms::RemoteVideo;

#[derive(Debug, Clone)]
pub struct StoredVideo {
    pub reference: VideoRef,
    pub description: String,
    pub visibility: Visibility,
    pub published_at: Timestamp,
    pub followed: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum Selection<'a> {
    Everything,
    Followed,
    /// Followed or not.
    One(i64),
    /// Followed ones that are about a mod.
    About(&'a str),
}

/// What a reading needs to know about a followed video.
#[derive(Debug, Clone)]
pub struct FollowedVideo {
    pub id: i64,
    pub external_id: String,
    /// Last day whose gains were asked to the platform.
    pub gains_until: Option<Date>,
}

/// Most recently published first.
pub fn list(conn: &Connection, selection: Selection<'_>) -> CoreResult<Vec<StoredVideo>> {
    let (only_followed, id, mod_uid) = match selection {
        Selection::Everything => (false, None, None),
        Selection::Followed => (true, None, None),
        Selection::One(id) => (false, Some(id), None),
        Selection::About(mod_uid) => (true, None, Some(mod_uid)),
    };
    let mut statement = conn.prepare_cached(
        "SELECT v.id, c.platform, v.url AS video_url, v.title,
                v.thumbnail_url AS video_thumbnail_url, v.description, v.visibility,
                v.published_at, v.followed
         FROM videos v JOIN channels c ON c.id = v.channel_id
         WHERE (NOT :only_followed OR v.followed)
           AND (:id IS NULL OR v.id = :id)
           AND (:mod_uid IS NULL
                OR EXISTS (SELECT 1 FROM video_mods WHERE video_id = v.id AND mod_uid = :mod_uid))
         ORDER BY v.published_at DESC, v.id DESC",
    )?;
    let rows = statement.query_map(
        named_params! { ":only_followed": only_followed, ":id": id, ":mod_uid": mod_uid },
        |row| {
            Ok(StoredVideo {
                reference: reference_from_row(row, row.get("id")?)?,
                description: row.get("description")?,
                visibility: row.get("visibility")?,
                published_at: instant(row, "published_at")?,
                followed: row.get("followed")?,
            })
        },
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn require(conn: &Connection, id: i64) -> CoreResult<StoredVideo> {
    list(conn, Selection::One(id))?
        .pop()
        .ok_or_else(|| unknown(id))
}

pub fn count_not_followed(conn: &Connection) -> CoreResult<u32> {
    Ok(conn
        .prepare_cached("SELECT COUNT(*) FROM videos WHERE NOT followed")?
        .query_row([], |row| row.get(0))?)
}

/// Whether a followed video has no figure yet.
pub fn awaits_figures(conn: &Connection) -> CoreResult<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM videos v WHERE followed
                        AND NOT EXISTS (SELECT 1 FROM video_stats WHERE video_id = v.id))",
        [],
        |row| row.get(0),
    )?)
}

/// Mods of every video, by name. Those that left the public list are kept.
pub fn mods_by_video(conn: &Connection) -> CoreResult<HashMap<i64, Vec<ModRef>>> {
    let mut statement = conn.prepare_cached(
        "SELECT l.video_id, m.* FROM video_mods l JOIN mods m ON m.uid = l.mod_uid
         ORDER BY m.name, m.uid",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((row.get("video_id")?, mods::reference_from_row(row)?))
    })?;
    let mut by_video: HashMap<i64, Vec<ModRef>> = HashMap::new();
    for row in rows {
        let (video_id, reference) = row?;
        by_video.entry(video_id).or_default().push(reference);
    }
    Ok(by_video)
}

pub fn followed(conn: &Connection, channel_id: i64) -> CoreResult<Vec<FollowedVideo>> {
    let mut statement = conn.prepare_cached(
        "SELECT id, external_id, gains_until FROM videos
         WHERE channel_id = ?1 AND followed ORDER BY published_at DESC, id DESC",
    )?;
    let rows = statement.query_map([channel_id], |row| {
        Ok(FollowedVideo {
            id: row.get("id")?,
            external_id: row.get("external_id")?,
            gains_until: optional_day(row, "gains_until")?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// An incomplete answer, or a video made private for a while, must not cost its history.
pub(crate) const MISSING_DAYS: i32 = 7;

/// Makes the library of a channel what the platform lists. A video that is missing was removed by
/// its author: it goes with everything known about it, after a while when it is followed.
pub fn refresh(
    conn: &Connection,
    channel_id: i64,
    listed: &[RemoteVideo],
    today: Date,
) -> CoreResult<()> {
    for remote in listed {
        upsert(conn, channel_id, remote)?;
    }
    let listed: HashSet<&str> = listed.iter().map(|it| it.external_id.as_str()).collect();
    let known: Vec<(i64, String)> = conn
        .prepare_cached("SELECT id, external_id FROM videos WHERE channel_id = ?1")?
        .query_map([channel_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut miss = conn.prepare_cached(
        "UPDATE videos SET missing_since = COALESCE(missing_since, ?2) WHERE id = ?1",
    )?;
    let mut delete = conn.prepare_cached(
        "DELETE FROM videos WHERE id = ?1 AND (NOT followed OR missing_since <= ?2)",
    )?;
    let missing_for_long = today.saturating_sub(MISSING_DAYS.days()).to_string();
    for (id, external_id) in known {
        if !listed.contains(external_id.as_str()) {
            miss.execute((id, today.to_string()))?;
            delete.execute((id, &missing_for_long))?;
        }
    }
    Ok(())
}

fn upsert(conn: &Connection, channel_id: i64, remote: &RemoteVideo) -> CoreResult<()> {
    conn.prepare_cached(
        "INSERT INTO videos (channel_id, external_id, url, title, description, thumbnail_url,
                             visibility, published_at)
         VALUES (:channel_id, :external_id, :url, :title, :description, :thumbnail_url,
                 :visibility, :published_at)
         ON CONFLICT (channel_id, external_id) DO UPDATE
         SET url = excluded.url, title = excluded.title, description = excluded.description,
             thumbnail_url = excluded.thumbnail_url, visibility = excluded.visibility,
             published_at = excluded.published_at, missing_since = NULL",
    )?
    .execute(named_params! {
        ":channel_id": channel_id,
        ":external_id": remote.external_id,
        ":url": remote.url,
        ":title": remote.title,
        ":description": remote.description,
        ":thumbnail_url": remote.thumbnail_url,
        ":visibility": remote.visibility,
        ":published_at": remote.published_at.as_second(),
    })?;
    Ok(())
}

/// Follows a video and replaces its mods. Tells whether it was not followed before.
pub fn follow(conn: &Connection, id: i64, mod_uids: &[String]) -> CoreResult<bool> {
    let was_followed: bool = conn
        .prepare_cached("SELECT followed FROM videos WHERE id = ?1")?
        .query_row([id], |row| row.get(0))
        .optional()?
        .ok_or_else(|| unknown(id))?;
    conn.execute("UPDATE videos SET followed = 1 WHERE id = ?1", [id])?;
    conn.execute("DELETE FROM video_mods WHERE video_id = ?1", [id])?;
    let mut link = conn
        .prepare_cached("INSERT OR IGNORE INTO video_mods (video_id, mod_uid) VALUES (?1, ?2)")?;
    for uid in mod_uids {
        if mods::reference(conn, uid)?.is_none() {
            return Err(CoreError::ModNotFound(uid.clone()));
        }
        link.execute((id, uid))?;
    }
    Ok(!was_followed)
}

/// Erases its figures, those that the activity feed quotes included, and what it was linked to.
pub fn unfollow(conn: &Connection, id: i64) -> CoreResult<()> {
    let changed = conn.execute(
        "UPDATE videos SET followed = 0, gains_until = NULL WHERE id = ?1",
        [id],
    )?;
    if changed == 0 {
        return Err(unknown(id));
    }
    for erase in [
        "DELETE FROM video_mods WHERE video_id = ?1",
        "DELETE FROM video_stats WHERE video_id = ?1",
        "DELETE FROM video_gains WHERE video_id = ?1",
        "DELETE FROM video_alert_firings WHERE video_id = ?1",
        "DELETE FROM activity WHERE video_id = ?1",
    ] {
        conn.prepare_cached(erase)?.execute([id])?;
    }
    Ok(())
}

pub fn mark_gains_asked(conn: &Connection, id: i64, until: Date) -> CoreResult<()> {
    conn.prepare_cached("UPDATE videos SET gains_until = ?2 WHERE id = ?1")?
        .execute((id, until.to_string()))?;
    Ok(())
}

/// Expects the columns of `videos` under the names given by the activity feed.
pub fn reference_from_row(row: &Row<'_>, id: i64) -> rusqlite::Result<VideoRef> {
    Ok(VideoRef {
        id,
        platform: row.get("platform")?,
        url: row.get("video_url")?,
        title: row.get("title")?,
        thumbnail_url: row.get("video_thumbnail_url")?,
    })
}

fn unknown(id: i64) -> CoreError {
    CoreError::InvalidInput(format!("no video {id}"))
}
