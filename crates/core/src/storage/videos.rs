use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, Row, named_params};

use super::convert::{day as day_column, optional_count, optional_day, to_db};
use super::mods::reference_from_row;
use crate::domain::{ModRef, Platform, VideoCounts, VideoDay};
use crate::error::{CoreError, CoreResult};
use crate::social::links::VideoLink;

#[derive(Debug, Clone)]
pub struct StoredVideo {
    pub id: i64,
    pub platform: Platform,
    pub url: String,
    pub title: String,
    pub thumbnail_url: Option<String>,
    pub published_on: Option<Date>,
    pub account_id: Option<i64>,
}

/// Everything the user can change about a video.
#[derive(Debug, Clone)]
pub struct Description {
    pub title: String,
    pub thumbnail_url: Option<String>,
    pub published_on: Option<Date>,
    pub account_id: Option<i64>,
}

#[derive(Debug, Clone, Copy)]
pub enum Selection<'a> {
    All,
    One(i64),
    OfMod(&'a str),
}

/// Most recently published first, then those whose day is unknown.
pub fn list(conn: &Connection, selection: Selection<'_>) -> CoreResult<Vec<StoredVideo>> {
    let (id, mod_uid) = match selection {
        Selection::All => (None, None),
        Selection::One(id) => (Some(id), None),
        Selection::OfMod(uid) => (None, Some(uid)),
    };
    let mut statement = conn.prepare_cached(
        "SELECT * FROM videos
         WHERE (:id IS NULL OR id = :id)
           AND (:mod_uid IS NULL
                OR id IN (SELECT video_id FROM video_mods WHERE mod_uid = :mod_uid))
         ORDER BY published_on DESC NULLS LAST, id DESC",
    )?;
    let rows = statement.query_map(named_params! { ":id": id, ":mod_uid": mod_uid }, from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn identify(conn: &Connection, link: &VideoLink) -> CoreResult<Option<i64>> {
    Ok(conn
        .prepare_cached("SELECT id FROM videos WHERE platform = ?1 AND external_id = ?2")?
        .query_row((link.platform, &link.id), |row| row.get(0))
        .optional()?)
}

/// A reading of an unknown video would be refused by the database, without saying which one.
pub fn require(conn: &Connection, id: i64) -> CoreResult<()> {
    let known: bool = conn
        .prepare_cached("SELECT EXISTS (SELECT 1 FROM videos WHERE id = ?1)")?
        .query_row([id], |row| row.get(0))?;
    known.then_some(()).ok_or_else(|| unknown(id))
}

pub fn unknown(id: i64) -> CoreError {
    CoreError::InvalidInput(format!("no video {id}"))
}

pub fn insert(conn: &Connection, link: &VideoLink, video: &Description) -> CoreResult<i64> {
    if identify(conn, link)?.is_some() {
        return Err(CoreError::AlreadyExists("this video".to_owned()));
    }
    conn.execute(
        "INSERT INTO videos (platform, external_id, url, title, thumbnail_url, published_on,
                             account_id)
         VALUES (:platform, :external_id, :url, :title, :thumbnail_url, :published_on, :account_id)",
        named_params! {
            ":platform": link.platform,
            ":external_id": link.id,
            ":url": link.url,
            ":title": video.title,
            ":thumbnail_url": video.thumbnail_url,
            ":published_on": video.published_on.map(|day| day.to_string()),
            ":account_id": video.account_id,
        },
    )?;
    Ok(conn.last_insert_rowid())
}

/// The figures already recorded are those of one video: its link cannot lead to another one.
pub fn replace(
    conn: &Connection,
    id: i64,
    link: &VideoLink,
    video: &Description,
) -> CoreResult<()> {
    if identify(conn, link)? != Some(id) {
        return Err(CoreError::InvalidInput(format!(
            "the link is not the one of video {id}"
        )));
    }
    conn.execute(
        "UPDATE videos
         SET title = :title, thumbnail_url = :thumbnail_url, published_on = :published_on,
             account_id = :account_id
         WHERE id = :id",
        named_params! {
            ":id": id,
            ":title": video.title,
            ":thumbnail_url": video.thumbnail_url,
            ":published_on": video.published_on.map(|day| day.to_string()),
            ":account_id": video.account_id,
        },
    )?;
    Ok(())
}

/// Attaches a video to these mods and to no other. They must all be known.
pub fn attach(conn: &Connection, id: i64, mod_uids: &[String]) -> CoreResult<()> {
    conn.execute("DELETE FROM video_mods WHERE video_id = ?1", [id])?;
    let mut attach = conn
        .prepare_cached("INSERT OR IGNORE INTO video_mods (video_id, mod_uid) VALUES (?1, ?2)")?;
    for uid in mod_uids {
        attach.execute((id, uid))?;
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> CoreResult<()> {
    conn.execute("DELETE FROM videos WHERE id = ?1", [id])?;
    Ok(())
}

/// A counter that was not typed keeps the number already given that day.
pub fn record(conn: &Connection, id: i64, day: Date, counts: &VideoCounts) -> CoreResult<()> {
    conn.prepare_cached(
        "INSERT INTO video_stats (video_id, day, views, likes, comments)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (video_id, day) DO UPDATE
         SET views = COALESCE(excluded.views, views), likes = COALESCE(excluded.likes, likes),
             comments = COALESCE(excluded.comments, comments)",
    )?
    .execute((
        id,
        day.to_string(),
        counts.views.map(to_db),
        counts.likes.map(to_db),
        counts.comments.map(to_db),
    ))?;
    Ok(())
}

/// Every reading up to a day by video, oldest first.
pub fn days(conn: &Connection, last: Date) -> CoreResult<HashMap<i64, Vec<VideoDay>>> {
    let mut statement =
        conn.prepare_cached("SELECT * FROM video_stats WHERE day <= ?1 ORDER BY video_id, day")?;
    let rows = statement.query_map([last.to_string()], |row| {
        let counts = VideoCounts {
            views: optional_count(row, "views")?,
            likes: optional_count(row, "likes")?,
            comments: optional_count(row, "comments")?,
        };
        let day = day_column(row, "day")?;
        Ok((row.get("video_id")?, VideoDay { day, counts }))
    })?;
    let mut by_video: HashMap<i64, Vec<VideoDay>> = HashMap::new();
    for row in rows {
        let (id, day) = row?;
        by_video.entry(id).or_default().push(day);
    }
    Ok(by_video)
}

/// Mods by video, in alphabetical order.
pub fn mods(conn: &Connection) -> CoreResult<HashMap<i64, Vec<ModRef>>> {
    let mut statement = conn.prepare_cached(
        "SELECT v.video_id, m.* FROM video_mods v JOIN mods m ON m.uid = v.mod_uid
         ORDER BY m.name, m.uid",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((row.get("video_id")?, reference_from_row(row)?))
    })?;
    let mut by_video: HashMap<i64, Vec<ModRef>> = HashMap::new();
    for row in rows {
        let (id, reference) = row?;
        by_video.entry(id).or_default().push(reference);
    }
    Ok(by_video)
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<StoredVideo> {
    Ok(StoredVideo {
        id: row.get("id")?,
        platform: row.get("platform")?,
        url: row.get("url")?,
        title: row.get("title")?,
        thumbnail_url: row.get("thumbnail_url")?,
        published_on: optional_day(row, "published_on")?,
        account_id: row.get("account_id")?,
    })
}
