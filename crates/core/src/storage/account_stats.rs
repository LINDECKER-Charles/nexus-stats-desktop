use jiff::civil::Date;
use rusqlite::{Connection, Row};

use super::convert::{count, day as day_column, to_db};
use crate::domain::Account;
use crate::error::CoreResult;

/// Last values seen on one local day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountReading {
    pub day: Date,
    pub unique_downloads: u64,
    pub kudos: u64,
    pub profile_views: u64,
}

pub fn observe(conn: &Connection, day: Date, account: &Account) -> CoreResult<()> {
    conn.prepare_cached(
        "INSERT INTO account_stats (day, unique_downloads, kudos, profile_views)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (day) DO UPDATE
         SET unique_downloads = excluded.unique_downloads, kudos = excluded.kudos,
             profile_views = excluded.profile_views",
    )?
    .execute((
        day.to_string(),
        to_db(account.unique_downloads),
        account.kudos,
        account.profile_views,
    ))?;
    Ok(())
}

/// Readings up to `last`, oldest first, starting with the one that `first` is compared with.
pub fn readings(conn: &Connection, first: Date, last: Date) -> CoreResult<Vec<AccountReading>> {
    let mut statement = conn.prepare_cached(
        "SELECT * FROM account_stats
         WHERE day <= ?2
           AND day >= COALESCE((SELECT MAX(day) FROM account_stats WHERE day < ?1), ?1)
         ORDER BY day",
    )?;
    let rows = statement.query_map([first.to_string(), last.to_string()], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<AccountReading> {
    Ok(AccountReading {
        day: day_column(row, "day")?,
        unique_downloads: count(row, "unique_downloads")?,
        kudos: count(row, "kudos")?,
        profile_views: count(row, "profile_views")?,
    })
}
