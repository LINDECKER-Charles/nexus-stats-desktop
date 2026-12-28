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
             close_to_tray, follow_unlisted_videos)
         VALUES (1, :language, :sync_interval_minutes, :notifications_enabled,
             :daily_digest_enabled, :daily_digest_time, :launch_at_startup, :close_to_tray,
             :follow_unlisted_videos)",
        named_params! {
            ":language": to_json(&settings.language)?,
            ":sync_interval_minutes": settings.sync_interval_minutes,
            ":notifications_enabled": settings.notifications_enabled,
            ":daily_digest_enabled": settings.daily_digest_enabled,
            ":daily_digest_time": settings.daily_digest_time,
            ":launch_at_startup": settings.launch_at_startup,
            ":close_to_tray": settings.close_to_tray,
            ":follow_unlisted_videos": settings.follow_unlisted_videos,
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
        follow_unlisted_videos: follow_unlisted_videos(row)?,
    })
}

/// The settings of a former database, about to be adopted, were saved before videos existed.
fn follow_unlisted_videos(row: &Row<'_>) -> rusqlite::Result<bool> {
    match row.get("follow_unlisted_videos") {
        Err(rusqlite::Error::InvalidColumnName(_)) => {
            Ok(Settings::default().follow_unlisted_videos)
        }
        read => read,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::LanguagePreference;
    use crate::storage::migrations::{self, APPLICATION};

    #[test]
    fn settings_saved_before_the_videos_keep_their_values_and_read_unlisted_videos() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrations::apply(&mut conn, &APPLICATION[..1]).unwrap();
        conn.execute(
            r#"INSERT INTO settings VALUES (1, '"fr"', 60, 0, 1, '08:00', 1, 0)"#,
            [],
        )
        .unwrap();
        let expected = Settings {
            language: LanguagePreference::Fr,
            sync_interval_minutes: 60,
            notifications_enabled: false,
            daily_digest_enabled: true,
            daily_digest_time: "08:00".to_owned(),
            launch_at_startup: true,
            close_to_tray: false,
            follow_unlisted_videos: true,
        };
        assert_eq!(load(&conn).unwrap(), expected, "as a former database");

        migrations::apply(&mut conn, APPLICATION).unwrap();
        assert_eq!(load(&conn).unwrap(), expected);
    }
}
