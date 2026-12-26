use rusqlite::{Connection, OptionalExtension, Row, named_params};

use super::convert::{json, to_json};
use crate::domain::Settings;
use crate::error::CoreResult;

pub fn load(conn: &Connection) -> CoreResult<Settings> {
    Ok(find(conn)?.unwrap_or_default())
}

/// `None` as long as nothing was ever changed.
pub fn find(conn: &Connection) -> CoreResult<Option<Settings>> {
    Ok(conn
        .prepare_cached("SELECT * FROM settings")?
        .query_row([], from_row)
        .optional()?)
}

pub fn save(conn: &Connection, settings: &Settings) -> CoreResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (id, language, sync_interval_minutes,
             notifications_enabled, daily_digest_enabled, daily_digest_time, launch_at_startup,
             close_to_tray)
         VALUES (1, :language, :sync_interval_minutes, :notifications_enabled,
             :daily_digest_enabled, :daily_digest_time, :launch_at_startup, :close_to_tray)",
        named_params! {
            ":language": to_json(&settings.language)?,
            ":sync_interval_minutes": settings.sync_interval_minutes,
            ":notifications_enabled": settings.notifications_enabled,
            ":daily_digest_enabled": settings.daily_digest_enabled,
            ":daily_digest_time": settings.daily_digest_time,
            ":launch_at_startup": settings.launch_at_startup,
            ":close_to_tray": settings.close_to_tray,
        },
    )?;
    Ok(())
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<Settings> {
    Ok(Settings {
        language: json(row, "language")?,
        sync_interval_minutes: row.get("sync_interval_minutes")?,
        notifications_enabled: row.get("notifications_enabled")?,
        daily_digest_enabled: row.get("daily_digest_enabled")?,
        daily_digest_time: row.get("daily_digest_time")?,
        launch_at_startup: row.get("launch_at_startup")?,
        close_to_tray: row.get("close_to_tray")?,
    })
}
