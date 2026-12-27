use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, Row};

use super::convert::{count, day as day_column, to_db};
use super::posts::Reading;
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::social::links::AccountLink;

#[derive(Debug, Clone)]
pub struct StoredAccount {
    pub id: i64,
    pub platform: Platform,
    pub url: String,
    pub name: String,
}

/// In the order they were added.
pub fn all(conn: &Connection) -> CoreResult<Vec<StoredAccount>> {
    let mut statement = conn.prepare_cached("SELECT * FROM social_accounts ORDER BY id")?;
    let rows = statement.query_map([], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn find(conn: &Connection, id: i64) -> CoreResult<StoredAccount> {
    conn.prepare_cached("SELECT * FROM social_accounts WHERE id = ?1")?
        .query_row([id], from_row)
        .optional()?
        .ok_or_else(|| CoreError::InvalidInput(format!("no social account {id}")))
}

pub fn insert(conn: &Connection, link: &AccountLink, name: &str) -> CoreResult<i64> {
    refuse_duplicate(conn, link, None)?;
    conn.execute(
        "INSERT INTO social_accounts (platform, url, name) VALUES (?1, ?2, ?3)",
        (link.platform, &link.url, name),
    )?;
    Ok(conn.last_insert_rowid())
}

/// The link may change, as an author can take another name, but the followers already recorded
/// belong to one platform.
pub fn replace(conn: &Connection, id: i64, link: &AccountLink, name: &str) -> CoreResult<()> {
    if find(conn, id)?.platform != link.platform {
        return Err(CoreError::InvalidInput(
            "a social account cannot move to another platform".to_owned(),
        ));
    }
    refuse_duplicate(conn, link, Some(id))?;
    conn.execute(
        "UPDATE social_accounts SET url = ?2, name = ?3 WHERE id = ?1",
        (id, &link.url, name),
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> CoreResult<()> {
    conn.execute("DELETE FROM social_accounts WHERE id = ?1", [id])?;
    Ok(())
}

pub fn record_followers(conn: &Connection, id: i64, day: Date, followers: u64) -> CoreResult<()> {
    conn.execute(
        "INSERT INTO social_account_stats (account_id, day, followers) VALUES (?1, ?2, ?3)
         ON CONFLICT (account_id, day) DO UPDATE SET followers = excluded.followers",
        (id, day.to_string(), to_db(followers)),
    )?;
    Ok(())
}

/// Every reading up to a day by account, oldest first.
pub fn followers(conn: &Connection, last: Date) -> CoreResult<HashMap<i64, Vec<Reading>>> {
    let mut statement = conn.prepare_cached(
        "SELECT * FROM social_account_stats WHERE day <= ?1 ORDER BY account_id, day",
    )?;
    let rows = statement.query_map([last.to_string()], |row| {
        let reading = (day_column(row, "day")?, count(row, "followers")?);
        Ok((row.get("account_id")?, reading))
    })?;
    let mut by_account: HashMap<i64, Vec<Reading>> = HashMap::new();
    for row in rows {
        let (id, reading) = row?;
        by_account.entry(id).or_default().push(reading);
    }
    Ok(by_account)
}

fn refuse_duplicate(conn: &Connection, link: &AccountLink, id: Option<i64>) -> CoreResult<()> {
    let known: Option<i64> = conn
        .prepare_cached("SELECT id FROM social_accounts WHERE url = ?1")?
        .query_row([&link.url], |row| row.get(0))
        .optional()?;
    if known.is_some() && known != id {
        return Err(CoreError::AlreadyExists("this social account".to_owned()));
    }
    Ok(())
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<StoredAccount> {
    Ok(StoredAccount {
        id: row.get("id")?,
        platform: row.get("platform")?,
        url: row.get("url")?,
        name: row.get("name")?,
    })
}
