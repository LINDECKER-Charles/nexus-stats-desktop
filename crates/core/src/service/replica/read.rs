use rusqlite::{Connection, Row};

use super::{Daily, Endorsement, Event, Mod, MonthlyTotal, Reading, Snapshot, VERSION};
use crate::error::CoreResult;
use crate::storage::{account, convert};

pub(super) fn snapshot(conn: &Connection) -> CoreResult<Snapshot> {
    let tracking = account::require(conn)?;
    Ok(Snapshot {
        has_receipts: false,
        version: VERSION,
        account: tracking.account,
        first_sync_at: tracking.first_sync_at.map(jiff::Timestamp::as_second),
        last_sync_at: tracking.last_sync_at.map(jiff::Timestamp::as_second),
        monthly_complete: conn
            .query_row("SELECT monthly_complete FROM account", [], |r| r.get(0))?,
        mods: rows(conn, "SELECT * FROM mods ORDER BY uid", item)?,
        daily_stats: rows(
            conn,
            "SELECT * FROM daily_stats ORDER BY mod_uid, day",
            daily,
        )?,
        account_stats: rows(conn, "SELECT * FROM account_stats ORDER BY day", reading)?,
        endorsements: rows(
            conn,
            "SELECT * FROM endorsements ORDER BY mod_uid, member_id",
            endorsement,
        )?,
        monthly_downloads: rows(
            conn,
            "SELECT * FROM monthly_downloads ORDER BY year, month",
            month,
        )?,
        activity: rows(
            conn,
            "SELECT DISTINCT mod_uid, occurred_at, kind FROM activity
             WHERE category IN ('mod', 'endorsement') AND video_id IS NULL
             ORDER BY occurred_at, mod_uid, kind",
            event,
        )?,
    })
}

fn rows<T>(
    conn: &Connection,
    sql: &str,
    decode: fn(&Row<'_>) -> rusqlite::Result<T>,
) -> CoreResult<Vec<T>> {
    Ok(conn
        .prepare_cached(sql)?
        .query_map([], decode)?
        .collect::<rusqlite::Result<_>>()?)
}

fn item(row: &Row<'_>) -> rusqlite::Result<Mod> {
    Ok(Mod {
        uid: row.get("uid")?,
        name: row.get("name")?,
        game_name: row.get("game_name")?,
        url: row.get("url")?,
        thumbnail_url: row.get("thumbnail_url")?,
        category: row.get("category")?,
        version: row.get("version")?,
        adult_content: row.get("adult_content")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        downloads: convert::count(row, "downloads")?,
        endorsements: row.get("endorsements")?,
        archived_on: row.get("archived_on")?,
        endorsements_synced_count: row.get("endorsements_synced_count")?,
        endorsements_covered_from: row.get("endorsements_covered_from")?,
    })
}

fn daily(row: &Row<'_>) -> rusqlite::Result<Daily> {
    Ok(Daily {
        mod_uid: row.get("mod_uid")?,
        day: row.get("day")?,
        baseline_day: row.get("baseline_day")?,
        downloads_open: row.get("downloads_open")?,
        downloads_close: convert::count(row, "downloads_close")?,
        endorsements_close: row.get("endorsements_close")?,
    })
}

fn reading(row: &Row<'_>) -> rusqlite::Result<Reading> {
    Ok(Reading {
        day: row.get("day")?,
        unique_downloads: convert::count(row, "unique_downloads")?,
        kudos: row.get("kudos")?,
        profile_views: row.get("profile_views")?,
    })
}

fn endorsement(row: &Row<'_>) -> rusqlite::Result<Endorsement> {
    Ok(Endorsement {
        mod_uid: row.get("mod_uid")?,
        member_id: row.get("member_id")?,
        member_name: row.get("member_name")?,
        member_avatar_url: row.get("member_avatar_url")?,
        endorsed_at: row.get("endorsed_at")?,
    })
}

fn month(row: &Row<'_>) -> rusqlite::Result<MonthlyTotal> {
    Ok(MonthlyTotal {
        year: row.get("year")?,
        month: row.get("month")?,
        downloads: convert::count(row, "downloads")?,
        unique_downloads: convert::count(row, "unique_downloads")?,
    })
}

fn event(row: &Row<'_>) -> rusqlite::Result<Event> {
    Ok(Event {
        mod_uid: row.get("mod_uid")?,
        occurred_at: row.get("occurred_at")?,
        kind: convert::json(row, "kind")?,
    })
}
