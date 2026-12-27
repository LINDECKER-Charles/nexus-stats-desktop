use std::collections::{HashMap, HashSet};

use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, Row, named_params};

use super::convert::{count, to_db};
use crate::domain::ModRef;
use crate::error::CoreResult;
use crate::nexus::{RemoteMod, mod_url};

/// What a new observation is compared with.
#[derive(Debug, Clone)]
pub struct StoredMod {
    pub version: String,
    pub downloads: u64,
    pub endorsements: u32,
    pub endorsement_sync: EndorsementSync,
}

/// How far the endorsements of a mod were fetched.
#[derive(Debug, Clone, Default)]
pub struct EndorsementSync {
    pub cursor: Option<String>,
    /// Counter at the last successful fetch. Comparing the live counter with it, rather than with
    /// the previous one, retries a failed fetch and never repeats a successful one.
    pub synced_count: Option<u32>,
}

pub fn all(conn: &Connection) -> CoreResult<HashMap<String, StoredMod>> {
    let mut statement = conn.prepare_cached("SELECT * FROM mods")?;
    let rows = statement.query_map([], |row| {
        let stored = StoredMod {
            version: row.get("version")?,
            downloads: count(row, "downloads")?,
            endorsements: row.get("endorsements")?,
            endorsement_sync: EndorsementSync {
                cursor: row.get("endorsements_cursor")?,
                synced_count: row.get("endorsements_synced_count")?,
            },
        };
        Ok((row.get("uid")?, stored))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn reference(conn: &Connection, uid: &str) -> CoreResult<Option<ModRef>> {
    Ok(conn
        .prepare_cached("SELECT * FROM mods WHERE uid = ?1")?
        .query_row([uid], reference_from_row)
        .optional()?)
}

/// Those on the public list, most downloaded first.
pub fn public_references(conn: &Connection) -> CoreResult<Vec<ModRef>> {
    let mut statement = conn.prepare_cached(
        "SELECT * FROM mods WHERE archived_on IS NULL ORDER BY downloads DESC, name, uid",
    )?;
    let rows = statement.query_map([], reference_from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Expects the columns of `mods` under their own names.
pub fn reference_from_row(row: &Row<'_>) -> rusqlite::Result<ModRef> {
    Ok(ModRef {
        uid: row.get("uid")?,
        name: row.get("name")?,
        game_name: row.get("game_name")?,
        url: row.get("url")?,
        thumbnail_url: row.get("thumbnail_url")?,
        adult_content: row.get("adult_content")?,
    })
}

pub fn reference_of(remote: &RemoteMod) -> ModRef {
    ModRef {
        uid: remote.uid.clone(),
        name: remote.name.clone(),
        game_name: remote.game_name.clone(),
        url: mod_url(&remote.game_domain, remote.mod_id),
        thumbnail_url: remote.thumbnail_url.clone(),
        adult_content: remote.adult_content,
    }
}

/// Stores the mod as published. A mod that was archived is visible again.
pub fn upsert(conn: &Connection, remote: &RemoteMod) -> CoreResult<()> {
    conn.prepare_cached(
        "INSERT INTO mods (uid, name, game_name, url, thumbnail_url, category, version,
                           adult_content, created_at, updated_at, downloads, endorsements)
         VALUES (:uid, :name, :game_name, :url, :thumbnail_url, :category, :version,
                 :adult_content, :created_at, :updated_at, :downloads, :endorsements)
         ON CONFLICT (uid) DO UPDATE
         SET name = excluded.name, game_name = excluded.game_name, url = excluded.url,
             thumbnail_url = excluded.thumbnail_url, category = excluded.category,
             version = excluded.version, adult_content = excluded.adult_content,
             created_at = excluded.created_at, updated_at = excluded.updated_at,
             downloads = excluded.downloads, endorsements = excluded.endorsements,
             archived_on = NULL",
    )?
    .execute(named_params! {
        ":uid": remote.uid,
        ":name": remote.name,
        ":game_name": remote.game_name,
        ":url": mod_url(&remote.game_domain, remote.mod_id),
        ":thumbnail_url": remote.thumbnail_url,
        ":category": remote.category,
        ":version": remote.version,
        ":adult_content": remote.adult_content,
        ":created_at": remote.created_at.as_second(),
        ":updated_at": remote.updated_at.as_second(),
        ":downloads": to_db(remote.downloads),
        ":endorsements": remote.endorsements,
    })?;
    Ok(())
}

/// Hides the mods that are no longer public. Their history is kept.
pub fn archive_missing(conn: &Connection, visible: &HashSet<&str>, today: Date) -> CoreResult<()> {
    let current: Vec<String> = conn
        .prepare_cached("SELECT uid FROM mods WHERE archived_on IS NULL")?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut archive = conn.prepare_cached("UPDATE mods SET archived_on = ?2 WHERE uid = ?1")?;
    for uid in current.iter().filter(|uid| !visible.contains(uid.as_str())) {
        archive.execute((uid, today.to_string()))?;
    }
    Ok(())
}
