use rusqlite::{Connection, Row, named_params};

use super::history::{Scope, history};
use super::posts;
use crate::clock::Clock;
use crate::days;
use crate::domain::{ModDetail, ModOverview};
use crate::error::{CoreError, CoreResult};
use crate::storage::convert::{count, instant, optional_instant};
use crate::storage::endorsements;
use crate::storage::mods::reference_from_row;

const RECENT_DAYS: i32 = 7;
const DETAIL_HISTORY_DAYS: i32 = 90;
const RECENT_ENDORSEMENTS: u32 = 50;

/// Public mods, most downloaded first.
pub fn list(conn: &Connection, clock: &dyn Clock) -> CoreResult<Vec<ModOverview>> {
    overviews(conn, clock, None)
}

/// Also answers for a mod that left the public list, whose history is kept.
pub fn detail(conn: &Connection, clock: &dyn Clock, uid: &str) -> CoreResult<ModDetail> {
    let overview = overviews(conn, clock, Some(uid))?
        .pop()
        .ok_or_else(|| CoreError::ModNotFound(uid.to_owned()))?;
    Ok(ModDetail {
        overview,
        history: history(
            conn,
            clock,
            Scope::Mod(uid),
            clock.today(),
            DETAIL_HISTORY_DAYS,
        )?,
        posts_history: posts::history(conn, uid, clock.today(), DETAIL_HISTORY_DAYS)?,
        recent_endorsements: endorsements::latest_of(conn, uid, RECENT_ENDORSEMENTS)?,
    })
}

fn overviews(
    conn: &Connection,
    clock: &dyn Clock,
    uid: Option<&str>,
) -> CoreResult<Vec<ModOverview>> {
    let today = clock.today();
    let recent = days::window_start(today, RECENT_DAYS);
    let bounds = clock.bounds_of(today);
    let mut statement = conn.prepare_cached(
        "SELECT m.*,
                (SELECT COALESCE(SUM(downloads_close - downloads_open), 0) FROM daily_stats
                 WHERE mod_uid = m.uid AND day = :today) AS downloads_today,
                (SELECT COALESCE(SUM(downloads_close - downloads_open), 0) FROM daily_stats
                 WHERE mod_uid = m.uid AND day BETWEEN :recent AND :today) AS downloads_recent,
                (SELECT COUNT(*) FROM endorsements
                 WHERE mod_uid = m.uid
                   AND endorsed_at >= :today_start AND endorsed_at < :today_end)
                    AS endorsements_today,
                (SELECT COUNT(*) FROM endorsements
                 WHERE mod_uid = m.uid
                   AND endorsed_at >= :recent_start AND endorsed_at < :today_end)
                    AS endorsements_recent,
                (SELECT MAX(endorsed_at) FROM endorsements WHERE mod_uid = m.uid)
                    AS last_endorsed_at
         FROM mods m
         WHERE m.uid = :uid OR (:uid IS NULL AND m.archived_on IS NULL)
         ORDER BY m.downloads DESC, m.name, m.uid",
    )?;
    let rows = statement.query_map(
        named_params! {
            ":uid": uid,
            ":today": today.to_string(),
            ":recent": recent.to_string(),
            ":today_start": bounds.start.as_second(),
            ":today_end": bounds.end.as_second(),
            ":recent_start": clock.start_of(recent).as_second(),
        },
        overview_from_row,
    )?;
    let mut overviews = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let mut latest_posts = posts::latest(conn, today)?;
    for overview in &mut overviews {
        overview.posts = latest_posts.remove(&overview.reference.uid);
    }
    Ok(overviews)
}

/// The posts are not part of the row: they are read apart.
fn overview_from_row(row: &Row<'_>) -> rusqlite::Result<ModOverview> {
    Ok(ModOverview {
        reference: reference_from_row(row)?,
        category: row.get("category")?,
        version: row.get("version")?,
        created_at: instant(row, "created_at")?,
        updated_at: instant(row, "updated_at")?,
        downloads: count(row, "downloads")?,
        endorsements: row.get("endorsements")?,
        downloads_today: row.get("downloads_today")?,
        endorsements_today: row.get("endorsements_today")?,
        downloads_last_7_days: row.get("downloads_recent")?,
        endorsements_last_7_days: row.get("endorsements_recent")?,
        last_endorsed_at: optional_instant(row, "last_endorsed_at")?,
        posts: None,
    })
}
