//! Endorsements older than those the synchronisation reads, filled in from the most recent to the
//! oldest.

use jiff::{Timestamp, ToSpan};
use rusqlite::{Connection, OptionalExtension, Row};

use super::convert::instant;
use crate::error::CoreResult;
use crate::nexus::EndorsementPage;

/// A mod whose oldest endorsements are still unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryPosition {
    pub mod_uid: String,
    /// Where the previous step stopped. `None` starts from the latest endorsement.
    pub cursor: Option<String>,
    covered_from: Timestamp,
}

/// Public mods to complete, the least covered first: the history of an account is known as far back
/// as the one of its least covered mod.
pub fn pending(conn: &Connection) -> CoreResult<Vec<HistoryPosition>> {
    let mut statement = conn.prepare_cached(
        "SELECT uid, endorsements_history_cursor, endorsements_covered_from FROM mods
         WHERE archived_on IS NULL AND endorsements_synced_count IS NOT NULL
           AND endorsements_covered_from IS NOT NULL
         ORDER BY endorsements_covered_from DESC, uid",
    )?;
    let rows = statement.query_map([], position_from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Records the page read from `position`, and how far the history is known from then on. Does
/// nothing when a synchronisation moved the mod meanwhile: the page is then read again.
///
/// Only what precedes the known history is written: what follows belongs to the synchronisation,
/// which would otherwise not announce it.
pub fn record(
    conn: &Connection,
    position: &HistoryPosition,
    page: &EndorsementPage,
) -> CoreResult<()> {
    if current(conn, &position.mod_uid)?.as_ref() != Some(position) {
        return Ok(());
    }
    let mut insert = conn.prepare_cached(
        "INSERT INTO endorsements (mod_uid, member_id, member_name, member_avatar_url, endorsed_at)
         VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT DO NOTHING",
    )?;
    for item in &page.items {
        if item.endorsed_at < position.covered_from {
            insert.execute((
                &position.mod_uid,
                item.member_id,
                &item.member_name,
                &item.member_avatar_url,
                item.endorsed_at.as_second(),
            ))?;
        }
    }
    conn.prepare_cached(
        "UPDATE mods SET endorsements_covered_from = ?2, endorsements_history_cursor = ?3,
             endorsements_history_refusals =
                 CASE WHEN endorsements_covered_from IS ?2 THEN endorsements_history_refusals
                      ELSE 0 END
         WHERE uid = ?1",
    )?
    .execute((
        &position.mod_uid,
        coverage_after(position, page).map(Timestamp::as_second),
        &page.older,
    ))?;
    Ok(())
}

/// Starts again from the latest endorsement after a refusal, as the cursor may have expired. It
/// takes many requests to come back that far: when it does not help, the waits get twice as long
/// each time.
pub fn refused(conn: &Connection, position: &HistoryPosition) -> CoreResult<()> {
    if current(conn, &position.mod_uid)?.as_ref() != Some(position) {
        return Ok(());
    }
    let refusals: u32 = conn
        .prepare_cached(
            "UPDATE mods SET endorsements_history_refusals = endorsements_history_refusals + 1
             WHERE uid = ?1 RETURNING endorsements_history_refusals",
        )?
        .query_row([&position.mod_uid], |row| row.get(0))?;
    if refusals.is_power_of_two() {
        conn.execute(
            "UPDATE mods SET endorsements_history_cursor = NULL WHERE uid = ?1",
            [&position.mod_uid],
        )?;
    }
    Ok(())
}

/// `None` once everything is known. Other endorsements may share the instant of the oldest one and
/// be on the next page, so the history is only known after that instant.
fn coverage_after(position: &HistoryPosition, page: &EndorsementPage) -> Option<Timestamp> {
    page.older.as_ref()?;
    let known_from = page
        .oldest_at
        .and_then(|oldest| oldest.checked_add(1.second()).ok())
        .unwrap_or(position.covered_from);
    Some(known_from.min(position.covered_from))
}

fn current(conn: &Connection, mod_uid: &str) -> CoreResult<Option<HistoryPosition>> {
    Ok(conn
        .prepare_cached(
            "SELECT uid, endorsements_history_cursor, endorsements_covered_from FROM mods
             WHERE uid = ?1 AND endorsements_covered_from IS NOT NULL",
        )?
        .query_row([mod_uid], position_from_row)
        .optional()?)
}

fn position_from_row(row: &Row<'_>) -> rusqlite::Result<HistoryPosition> {
    Ok(HistoryPosition {
        mod_uid: row.get("uid")?,
        cursor: row.get("endorsements_history_cursor")?,
        covered_from: instant(row, "endorsements_covered_from")?,
    })
}
