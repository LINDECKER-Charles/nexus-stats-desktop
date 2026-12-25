use rusqlite::Connection;

use super::convert::{count, to_db};
use crate::domain::MonthPoint;
use crate::error::CoreResult;

const MONTHS: u32 = 12;

pub fn replace(conn: &Connection, months: &[MonthPoint]) -> CoreResult<()> {
    conn.execute("DELETE FROM monthly_downloads", [])?;
    let mut insert = conn.prepare_cached(
        "INSERT OR REPLACE INTO monthly_downloads (year, month, downloads, unique_downloads)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for point in months {
        insert.execute((
            point.year,
            point.month,
            to_db(point.downloads),
            to_db(point.unique_downloads),
        ))?;
    }
    Ok(())
}

/// Latest months, oldest first.
pub fn latest(conn: &Connection) -> CoreResult<Vec<MonthPoint>> {
    let mut months: Vec<MonthPoint> = conn
        .prepare_cached("SELECT * FROM monthly_downloads ORDER BY year DESC, month DESC LIMIT ?1")?
        .query_map([MONTHS], |row| {
            Ok(MonthPoint {
                year: row.get("year")?,
                month: row.get("month")?,
                downloads: count(row, "downloads")?,
                unique_downloads: count(row, "unique_downloads")?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    months.reverse();
    Ok(months)
}
