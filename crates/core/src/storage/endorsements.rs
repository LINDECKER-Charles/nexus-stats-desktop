use std::collections::HashMap;
use std::ops::Range;

use jiff::Timestamp;
use rusqlite::{Connection, named_params};

use super::convert::instant;
use crate::domain::Endorsement;
use crate::error::CoreResult;
use crate::nexus::{RemoteEndorsement, profile_url};

/// Oldest instant from which the endorsements of a mod are all known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coverage {
    Everything,
    From {
        instant: Timestamp,
        /// Where to resume to read what is older. `None` starts from the latest endorsement.
        history_cursor: Option<String>,
    },
}

/// Returns `false` when the member had already endorsed the mod. Endorsing again after a withdrawal
/// moves the date, as Nexus Mods does, but is not a new endorsement.
pub fn insert(
    conn: &Connection,
    mod_uid: &str,
    endorsement: &RemoteEndorsement,
) -> CoreResult<bool> {
    let params = named_params! {
        ":mod_uid": mod_uid,
        ":member_id": endorsement.member_id,
        ":member_name": endorsement.member_name,
        ":member_avatar_url": endorsement.member_avatar_url,
        ":endorsed_at": endorsement.endorsed_at.as_second(),
    };
    let inserted = conn
        .prepare_cached(
            "INSERT INTO endorsements (mod_uid, member_id, member_name, member_avatar_url,
                                       endorsed_at)
             VALUES (:mod_uid, :member_id, :member_name, :member_avatar_url, :endorsed_at)
             ON CONFLICT DO NOTHING",
        )?
        .execute(params)?
        > 0;
    if !inserted {
        conn.prepare_cached(
            "UPDATE endorsements
             SET member_name = :member_name, member_avatar_url = :member_avatar_url,
                 endorsed_at = :endorsed_at
             WHERE mod_uid = :mod_uid AND member_id = :member_id",
        )?
        .execute(params)?;
    }
    Ok(inserted)
}

/// Remembers a successful fetch. `None` keeps the known cursor and coverage.
pub fn mark_synced(
    conn: &Connection,
    mod_uid: &str,
    counter: u32,
    cursor: Option<&str>,
    coverage: Option<&Coverage>,
) -> CoreResult<()> {
    conn.prepare_cached(
        "UPDATE mods
         SET endorsements_synced_count = ?2, endorsements_cursor = COALESCE(?3, endorsements_cursor)
         WHERE uid = ?1",
    )?
    .execute((mod_uid, counter, cursor))?;
    if let Some(coverage) = coverage {
        let (from, history_cursor) = match coverage {
            Coverage::Everything => (None, None),
            Coverage::From {
                instant,
                history_cursor,
            } => (Some(instant.as_second()), history_cursor.as_deref()),
        };
        conn.prepare_cached(
            "UPDATE mods SET endorsements_covered_from = ?2, endorsements_history_cursor = ?3
             WHERE uid = ?1",
        )?
        .execute((mod_uid, from, history_cursor))?;
    }
    Ok(())
}

pub fn count_by_mod(
    conn: &Connection,
    period: &Range<Timestamp>,
) -> CoreResult<HashMap<String, u32>> {
    let mut statement = conn.prepare_cached(
        "SELECT mod_uid, COUNT(*) FROM endorsements
         WHERE endorsed_at >= ?1 AND endorsed_at < ?2 GROUP BY mod_uid",
    )?;
    let rows = statement.query_map([period.start.as_second(), period.end.as_second()], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Most recent first.
pub fn latest_of(conn: &Connection, mod_uid: &str, limit: u32) -> CoreResult<Vec<Endorsement>> {
    let mut statement = conn.prepare_cached(
        "SELECT * FROM endorsements WHERE mod_uid = ?1
         ORDER BY endorsed_at DESC, member_id DESC LIMIT ?2",
    )?;
    let rows = statement.query_map((mod_uid, limit), |row| {
        let member_name: String = row.get("member_name")?;
        Ok(Endorsement {
            member_id: row.get("member_id")?,
            member_profile_url: profile_url(&member_name),
            member_name,
            member_avatar_url: row.get("member_avatar_url")?,
            endorsed_at: instant(row, "endorsed_at")?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
