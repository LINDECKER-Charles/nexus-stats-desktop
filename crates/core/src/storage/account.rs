use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, Row, named_params};

use super::convert::{count, optional_day, optional_instant, to_db};
use crate::domain::Account;
use crate::error::{CoreError, CoreResult};

/// The tracked account and where its history stands.
#[derive(Debug, Clone)]
pub struct Tracking {
    /// Changes every time an account starts being tracked, even when it is the same one.
    pub id: i64,
    pub account: Account,
    pub first_sync_at: Option<Timestamp>,
    pub last_sync_at: Option<Timestamp>,
    pub last_digest_day: Option<Date>,
}

pub fn find(conn: &Connection) -> CoreResult<Option<Tracking>> {
    Ok(conn
        .prepare_cached("SELECT * FROM account")?
        .query_row([], from_row)
        .optional()?)
}

pub fn require(conn: &Connection) -> CoreResult<Tracking> {
    find(conn)?.ok_or(CoreError::NotTracking)
}

pub fn insert(conn: &Connection, account: &Account) -> CoreResult<()> {
    conn.execute(
        "INSERT INTO account (member_id, name, avatar_url, profile_url, public_mod_count,
                              unique_downloads, kudos, profile_views, nexus_status)
         VALUES (:member_id, :name, :avatar_url, :profile_url, :public_mod_count,
                 :unique_downloads, :kudos, :profile_views, :nexus_status)",
        named_params! {
            ":member_id": account.member_id,
            ":name": account.name,
            ":avatar_url": account.avatar_url,
            ":profile_url": account.profile_url,
            ":public_mod_count": account.public_mod_count,
            ":unique_downloads": to_db(account.unique_downloads),
            ":kudos": account.kudos,
            ":profile_views": account.profile_views,
            ":nexus_status": account.nexus_status,
        },
    )?;
    Ok(())
}

pub fn update_profile(conn: &Connection, account: &Account) -> CoreResult<()> {
    conn.execute(
        "UPDATE account
         SET name = :name, avatar_url = :avatar_url, profile_url = :profile_url,
             public_mod_count = :public_mod_count, unique_downloads = :unique_downloads,
             kudos = :kudos, profile_views = :profile_views, nexus_status = :nexus_status",
        named_params! {
            ":name": account.name,
            ":avatar_url": account.avatar_url,
            ":profile_url": account.profile_url,
            ":public_mod_count": account.public_mod_count,
            ":unique_downloads": to_db(account.unique_downloads),
            ":kudos": account.kudos,
            ":profile_views": account.profile_views,
            ":nexus_status": account.nexus_status,
        },
    )?;
    Ok(())
}

pub fn mark_synced(conn: &Connection, at: Timestamp) -> CoreResult<()> {
    conn.execute(
        "UPDATE account
         SET first_sync_at = COALESCE(first_sync_at, ?1), last_sync_at = ?1",
        [at.as_second()],
    )?;
    Ok(())
}

pub fn mark_digest_sent(conn: &Connection, day: Date) -> CoreResult<()> {
    conn.execute("UPDATE account SET last_digest_day = ?1", [day.to_string()])?;
    Ok(())
}

/// Erases the account and everything derived from it. What belongs to a mod goes with the mod, but
/// for the activity: it has no index on the mod, and cascading would scan it once per mod.
pub fn erase(conn: &Connection) -> CoreResult<()> {
    conn.execute_batch(
        "DELETE FROM videos;
         DELETE FROM channels;
         DELETE FROM alert_rules;
         DELETE FROM activity;
         DELETE FROM mods;
         DELETE FROM monthly_downloads;
         DELETE FROM account_stats;
         DELETE FROM account;",
    )?;
    Ok(())
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<Tracking> {
    Ok(Tracking {
        id: row.get("tracking_id")?,
        account: Account {
            member_id: row.get("member_id")?,
            name: row.get("name")?,
            avatar_url: row.get("avatar_url")?,
            profile_url: row.get("profile_url")?,
            public_mod_count: row.get("public_mod_count")?,
            unique_downloads: count(row, "unique_downloads")?,
            kudos: row.get("kudos")?,
            profile_views: row.get("profile_views")?,
            // Recovery inspects older profile files read-only, before migration.
            nexus_status: match row.get("nexus_status") {
                Err(rusqlite::Error::InvalidColumnName(_)) => None,
                value => value?,
            },
        },
        first_sync_at: optional_instant(row, "first_sync_at")?,
        last_sync_at: optional_instant(row, "last_sync_at")?,
        last_digest_day: optional_day(row, "last_digest_day")?,
    })
}
