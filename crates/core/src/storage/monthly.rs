use rusqlite::{Connection, OptionalExtension, Row};

use super::convert::{count, to_db};
use crate::domain::MonthPoint;
use crate::error::CoreResult;
use crate::nexus::{MONTHS_PER_PAGE, MonthlyPage};

const DASHBOARD_MONTHS: i64 = 12;
const EVERY_MONTH: i64 = -1;

/// Stores the latest months as published now, and keeps the older ones.
pub fn refresh(conn: &Connection, latest: &MonthlyPage) -> CoreResult<()> {
    if leaves_a_gap(conn, latest)? {
        conn.execute("DELETE FROM monthly_downloads", [])?;
        conn.execute("UPDATE account SET monthly_complete = 0", [])?;
    }
    record(conn, latest)?;
    // The history was closed by an answer that did not hold any month yet.
    let is_first_page =
        usize::try_from(known(conn)?).is_ok_and(|known| known <= latest.months.len());
    if latest.has_older && is_first_page {
        conn.execute("UPDATE account SET monthly_complete = 0", [])?;
    }
    Ok(())
}

/// Stores any page of the history. Reading a page again is harmless.
pub fn record(conn: &Connection, page: &MonthlyPage) -> CoreResult<()> {
    let mut insert = conn.prepare_cached(
        "INSERT OR REPLACE INTO monthly_downloads (year, month, downloads, unique_downloads)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for point in &page.months {
        insert.execute((
            point.year,
            point.month,
            to_db(point.downloads),
            to_db(point.unique_downloads),
        ))?;
    }
    if !page.has_older {
        conn.execute("UPDATE account SET monthly_complete = 1", [])?;
    }
    Ok(())
}

/// Page holding the first month still missing, counted from 1; `None` once all are known. What is
/// stored is always the beginning of the list, which goes from the latest month to the oldest.
pub fn next_page(conn: &Connection) -> CoreResult<Option<u32>> {
    let complete: bool =
        conn.query_row("SELECT monthly_complete FROM account", [], |row| row.get(0))?;
    Ok(if complete {
        None
    } else {
        Some(known(conn)? / MONTHS_PER_PAGE + 1)
    })
}

pub fn known(conn: &Connection) -> CoreResult<u32> {
    Ok(conn
        .prepare_cached("SELECT COUNT(*) FROM monthly_downloads")?
        .query_row([], |row| row.get(0))?)
}

/// The last twelve months at most, oldest first.
pub fn latest(conn: &Connection) -> CoreResult<Vec<MonthPoint>> {
    load(conn, DASHBOARD_MONTHS)
}

/// Every known month, oldest first.
pub fn all(conn: &Connection) -> CoreResult<Vec<MonthPoint>> {
    load(conn, EVERY_MONTH)
}

fn load(conn: &Connection, limit: i64) -> CoreResult<Vec<MonthPoint>> {
    let mut months: Vec<MonthPoint> = conn
        .prepare_cached("SELECT * FROM monthly_downloads ORDER BY year DESC, month DESC LIMIT ?1")?
        .query_map([limit], from_row)?
        .collect::<rusqlite::Result<_>>()?;
    months.reverse();
    Ok(months)
}

/// Whether the application stayed closed for so long that months are missing in between.
fn leaves_a_gap(conn: &Connection, latest: &MonthlyPage) -> CoreResult<bool> {
    let newest_known = conn
        .prepare_cached("SELECT * FROM monthly_downloads ORDER BY year DESC, month DESC LIMIT 1")?
        .query_row([], from_row)
        .optional()?;
    Ok(match (newest_known, latest.months.first()) {
        (Some(known), Some(oldest)) => rank(&known) + 1 < rank(oldest),
        _ => false,
    })
}

fn rank(point: &MonthPoint) -> i64 {
    i64::from(point.year) * 12 + i64::from(point.month)
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<MonthPoint> {
    Ok(MonthPoint {
        year: row.get("year")?,
        month: row.get("month")?,
        downloads: count(row, "downloads")?,
        unique_downloads: count(row, "unique_downloads")?,
    })
}
