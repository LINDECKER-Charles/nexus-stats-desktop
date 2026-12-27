//! Accounts of the user on the platforms, one per platform.

use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, Row, named_params};

use super::convert::{
    day, instant, optional_count, optional_instant, optional_json, to_db, to_json,
};
use crate::domain::{CounterReading, Platform, PreviousReading};
use crate::error::{CoreError, CoreResult, IpcError};
use crate::platforms::RemoteChannel;

#[derive(Debug, Clone)]
pub struct StoredChannel {
    /// Changes when another account takes the place of this one.
    pub id: i64,
    pub platform: Platform,
    pub external_id: String,
    pub name: String,
    pub url: String,
    pub authorized_at: Timestamp,
    pub last_read_at: Option<Timestamp>,
    pub last_error: Option<IpcError>,
}

/// In the order they were connected.
pub fn all(conn: &Connection) -> CoreResult<Vec<StoredChannel>> {
    let mut statement = conn.prepare_cached("SELECT * FROM channels ORDER BY id")?;
    let rows = statement.query_map([], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn require(conn: &Connection, platform: Platform) -> CoreResult<StoredChannel> {
    conn.prepare_cached("SELECT * FROM channels WHERE platform = ?1")?
        .query_row([platform], from_row)
        .optional()?
        .ok_or(CoreError::NotConnected)
}

/// The access was just given. The same account keeps everything read before, another one starts
/// afresh.
pub fn replace(
    conn: &Connection,
    platform: Platform,
    remote: &RemoteChannel,
    now: Timestamp,
) -> CoreResult<()> {
    conn.execute(
        "DELETE FROM channels WHERE platform = ?1 AND external_id <> ?2",
        (platform, &remote.external_id),
    )?;
    conn.execute(
        "INSERT INTO channels (platform, external_id, name, url, authorized_at)
         VALUES (:platform, :external_id, :name, :url, :now)
         ON CONFLICT (platform) DO UPDATE
         SET name = excluded.name, url = excluded.url, authorized_at = excluded.authorized_at,
             last_error = NULL",
        named_params! {
            ":platform": platform,
            ":external_id": remote.external_id,
            ":name": remote.name,
            ":url": remote.url,
            ":now": now.as_second(),
        },
    )?;
    Ok(())
}

pub fn mark_read(
    conn: &Connection,
    id: i64,
    remote: &RemoteChannel,
    now: Timestamp,
) -> CoreResult<()> {
    conn.execute(
        "UPDATE channels
         SET name = ?2, url = ?3, authorized_at = ?4, last_read_at = ?4, last_error = NULL
         WHERE id = ?1",
        (id, &remote.name, &remote.url, now.as_second()),
    )?;
    Ok(())
}

pub fn mark_failed(conn: &Connection, id: i64, error: &IpcError) -> CoreResult<()> {
    conn.execute(
        "UPDATE channels SET last_error = ?2 WHERE id = ?1",
        (id, to_json(error)?),
    )?;
    Ok(())
}

/// Everything read on the platform goes with it.
pub fn erase(conn: &Connection, platform: Platform) -> CoreResult<()> {
    conn.execute("DELETE FROM channels WHERE platform = ?1", [platform])?;
    Ok(())
}

pub fn record_followers(
    conn: &Connection,
    id: i64,
    today: Date,
    followers: Option<u64>,
) -> CoreResult<()> {
    conn.execute(
        "INSERT INTO channel_stats (channel_id, day, followers) VALUES (?1, ?2, ?3)
         ON CONFLICT (channel_id, day) DO UPDATE SET followers = excluded.followers",
        (id, today.to_string(), followers.map(to_db)),
    )?;
    Ok(())
}

/// `None` when the latest reading did not give any.
pub fn followers(conn: &Connection, id: i64, today: Date) -> CoreResult<Option<CounterReading>> {
    let mut statement = conn.prepare_cached(
        "WITH latest AS (SELECT MAX(day) AS day FROM channel_stats
                         WHERE channel_id = ?1 AND day <= ?2)
         SELECT s.day, s.followers
         FROM channel_stats s, latest
         WHERE s.channel_id = ?1
           AND (s.day = latest.day OR (s.day < latest.day AND s.followers IS NOT NULL))
         ORDER BY s.day DESC
         LIMIT 2",
    )?;
    let rows = statement.query_map((id, today.to_string()), |row| {
        Ok((day(row, "day")?, optional_count(row, "followers")?))
    })?;
    let rows = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let Some(&(day, Some(value))) = rows.first() else {
        return Ok(None);
    };
    let previous = rows.get(1).and_then(|(day, value)| {
        Some(PreviousReading {
            value: (*value)?,
            day: *day,
        })
    });
    Ok(Some(CounterReading {
        value,
        day,
        previous,
    }))
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<StoredChannel> {
    Ok(StoredChannel {
        id: row.get("id")?,
        platform: row.get("platform")?,
        external_id: row.get("external_id")?,
        name: row.get("name")?,
        url: row.get("url")?,
        authorized_at: instant(row, "authorized_at")?,
        last_read_at: optional_instant(row, "last_read_at")?,
        last_error: optional_json(row, "last_error")?,
    })
}
