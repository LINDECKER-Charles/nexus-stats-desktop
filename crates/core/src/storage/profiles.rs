//! List of the profiles followed, in the database of the application.

use rusqlite::{Connection, Row, named_params};

use super::convert::{json, to_json};
use crate::domain::Account;
use crate::error::{CoreError, CoreResult};

#[derive(Debug, Clone)]
pub struct StoredProfile {
    pub account: Account,
    pub active: bool,
}

/// In the order they were added.
pub fn list(conn: &Connection) -> CoreResult<Vec<StoredProfile>> {
    let mut statement =
        conn.prepare_cached("SELECT account, active FROM profiles ORDER BY position")?;
    let rows = statement.query_map([], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Adds a profile and shows it.
pub fn insert(conn: &Connection, account: &Account) -> CoreResult<()> {
    register(conn, account)?;
    activate(conn, account.member_id)
}

/// Adds a profile without showing it. Its files are no longer to be erased.
pub fn register(conn: &Connection, account: &Account) -> CoreResult<()> {
    forget_erasure(conn, account.member_id)?;
    conn.execute(
        "INSERT INTO profiles (member_id, account, active) VALUES (:member_id, :account, 0)",
        named_params! { ":member_id": account.member_id, ":account": to_json(account)? },
    )?;
    Ok(())
}

pub fn update_account(conn: &Connection, account: &Account) -> CoreResult<()> {
    conn.execute(
        "UPDATE profiles SET account = :account WHERE member_id = :member_id",
        named_params! { ":member_id": account.member_id, ":account": to_json(account)? },
    )?;
    Ok(())
}

pub fn activate(conn: &Connection, member_id: u32) -> CoreResult<()> {
    // One statement would break the unique index while it goes through the rows.
    conn.execute("UPDATE profiles SET active = 0 WHERE active = 1", [])?;
    let changed = conn.execute(
        "UPDATE profiles SET active = 1 WHERE member_id = ?1",
        [member_id],
    )?;
    if changed == 0 {
        return Err(CoreError::NotTracking);
    }
    Ok(())
}

/// Takes a profile off the list and asks for its files to be erased. Another one is shown when it
/// was the active one.
pub fn remove(conn: &Connection, member_id: u32) -> CoreResult<()> {
    require_erasure(conn, member_id)?;
    conn.execute("DELETE FROM profiles WHERE member_id = ?1", [member_id])?;
    show_one(conn)
}

/// Shows the first profile when none is on screen.
pub fn show_one(conn: &Connection) -> CoreResult<()> {
    conn.execute(
        "UPDATE profiles SET active = 1
         WHERE position = (SELECT MIN(position) FROM profiles)
           AND NOT EXISTS (SELECT 1 FROM profiles WHERE active = 1)",
        [],
    )?;
    Ok(())
}

pub fn require_erasure(conn: &Connection, member_id: u32) -> CoreResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO erasures (member_id) VALUES (?1)",
        [member_id],
    )?;
    Ok(())
}

pub fn forget_erasure(conn: &Connection, member_id: u32) -> CoreResult<()> {
    conn.execute("DELETE FROM erasures WHERE member_id = ?1", [member_id])?;
    Ok(())
}

pub fn erasures(conn: &Connection) -> CoreResult<Vec<u32>> {
    let mut statement = conn.prepare_cached("SELECT member_id FROM erasures")?;
    let rows = statement.query_map([], |row| row.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<StoredProfile> {
    Ok(StoredProfile {
        account: json(row, "account")?,
        active: row.get("active")?,
    })
}
