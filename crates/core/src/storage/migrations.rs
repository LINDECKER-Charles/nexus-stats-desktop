use rusqlite::{Connection, TransactionBehavior};

use crate::error::{CoreError, CoreResult};

/// Applied in order; the position is the schema version. Released entries must never change.
pub const PROFILE: &[&str] = &[
    include_str!("migrations/0001_initial.sql"),
    include_str!("migrations/0002_analytics.sql"),
    include_str!("migrations/0003_application_settings.sql"),
    include_str!("migrations/0004_videos_and_posts.sql"),
    include_str!("migrations/0005_nexus_status.sql"),
];

/// Same rules, for the database shared by all the profiles.
pub const APPLICATION: &[&str] = &[
    include_str!("migrations/application/0001_initial.sql"),
    include_str!("migrations/application/0002_unlisted_videos.sql"),
];

pub fn apply(conn: &mut Connection, migrations: &[&str]) -> CoreResult<()> {
    let current = version(conn)?;
    if current > migrations.len() {
        return Err(CoreError::Storage(format!(
            "the database uses schema {current}, this version of the application supports up to {}",
            migrations.len()
        )));
    }
    for (index, sql) in migrations.iter().enumerate().skip(current) {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", saturating_version(index + 1))?;
        tx.commit()?;
    }
    Ok(())
}

pub fn version(conn: &Connection) -> CoreResult<usize> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    usize::try_from(version)
        .map_err(|_| CoreError::Storage(format!("unknown schema version {version}")))
}

fn saturating_version(version: usize) -> i64 {
    i64::try_from(version).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables(conn: &Connection) -> i64 {
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
            [],
            |row| row.get(0),
        )
        .unwrap()
    }

    #[test]
    fn creates_the_schema_once() {
        for migrations in [PROFILE, APPLICATION] {
            let mut conn = Connection::open_in_memory().unwrap();
            apply(&mut conn, migrations).unwrap();
            let created = tables(&conn);
            apply(&mut conn, migrations).unwrap();
            assert!(created > 0);
            assert_eq!(tables(&conn), created);
            assert_eq!(version(&conn).unwrap(), migrations.len());
        }
    }

    #[test]
    fn applies_only_the_missing_migrations() {
        let mut conn = Connection::open_in_memory().unwrap();
        let first = "CREATE TABLE a (id INTEGER) STRICT; INSERT INTO a VALUES (1);";
        apply(&mut conn, &[first]).unwrap();
        apply(&mut conn, &[first, "ALTER TABLE a ADD COLUMN b INTEGER;"]).unwrap();
        let row: (i64, Option<i64>) = conn
            .query_row("SELECT id, b FROM a", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(row, (1, None));
        assert_eq!(version(&conn).unwrap(), 2);
    }

    /// Every table that 0.2.1 could fill, in an order that respects the references.
    const RELEASED_ROWS: &str = "
        INSERT INTO account (member_id, name, avatar_url, profile_url, public_mod_count,
                             unique_downloads, kudos, profile_views, monthly_complete)
        VALUES (101, 'Some Author', '', '', 1, 2, 3, 4, 1);
        INSERT INTO mods (uid, name, game_name, url, version, adult_content, created_at, updated_at,
                          downloads, endorsements, archived_on)
        VALUES ('a', 'Mod a', 'Some Game', '', '1.0', 0, 1, 2, 300, 4, NULL),
               ('b', 'Mod b', 'Some Game', '', '1.0', 1, 1, 2, 500, 6, '2026-02-01');
        INSERT INTO daily_stats VALUES ('a', '2026-01-01', NULL, 100, 200, 3),
                                       ('a', '2026-01-02', '2026-01-01', 200, 300, 4);
        INSERT INTO endorsements VALUES ('a', 9, 'Ada', NULL, 1700000000);
        INSERT INTO monthly_downloads VALUES (2026, 1, 40, 30);
        INSERT INTO account_stats VALUES ('2026-01-01', 1, 2, 3);
        INSERT INTO activity (occurred_at, read, mod_uid, category, kind)
        VALUES (1700000000, 0, 'a', 'mod', '{}');
        INSERT INTO alert_rules (mod_uid, trigger, enabled) VALUES ('a', '{}', 1);
        INSERT INTO alert_firings VALUES (1, 'a', 'x');";

    /// Tables that can be filled, with their columns.
    fn columns(conn: &Connection) -> Vec<(String, String)> {
        let query = "SELECT t.name, group_concat(c.name)
                     FROM sqlite_schema t JOIN pragma_table_info(t.name) c
                     WHERE t.type = 'table' AND t.name NOT LIKE 'sqlite_%'
                     GROUP BY t.name";
        let mut statement = conn.prepare(query).unwrap();
        let tables = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
        tables.unwrap().map(Result::unwrap).collect()
    }

    /// Rows of a table, as text.
    fn rows(conn: &Connection, table: &str, columns: &str) -> Vec<String> {
        let mut statement = conn
            .prepare(&format!("SELECT {columns} FROM {table}"))
            .unwrap();
        let width = statement.column_count();
        let rows = statement.query_map([], |row| {
            (0..width)
                .map(|index| Ok(format!("{:?}", row.get_ref(index)?)))
                .collect::<rusqlite::Result<Vec<_>>>()
        });
        rows.unwrap().map(|row| row.unwrap().join("|")).collect()
    }

    #[test]
    fn a_database_of_the_previous_release_keeps_every_row() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        apply(&mut conn, &PROFILE[..3]).unwrap();
        conn.execute_batch(RELEASED_ROWS).unwrap();
        let released: Vec<_> = columns(&conn)
            .into_iter()
            .map(|(table, columns)| {
                let rows = rows(&conn, &table, &columns);
                assert!(!rows.is_empty(), "{table}");
                (table, columns, rows)
            })
            .collect();

        apply(&mut conn, PROFILE).unwrap();

        assert_eq!(version(&conn).unwrap(), PROFILE.len());
        assert_eq!(
            crate::storage::account::require(&conn)
                .unwrap()
                .account
                .nexus_status,
            None
        );
        for (table, columns, before) in &released {
            let after = rows(&conn, table, columns);
            assert!(after.starts_with(before), "{table}: {after:?}");
            // The rules about videos join those of the user.
            let added = if table == "alert_rules" { 2 } else { 0 };
            assert_eq!(after.len(), before.len() + added, "{table}");
        }
        for table in ["channels", "videos", "video_stats", "mod_posts"] {
            assert_eq!(rows(&conn, table, "*"), Vec::<String>::new());
        }
        let rules = crate::storage::alerts::VIDEO_TRIGGERS.map(|trigger| {
            let trigger = serde_json::to_string(&trigger).unwrap();
            format!("Text({:?})|Integer(1)", trigger.as_bytes())
        });
        assert_eq!(rows(&conn, "alert_rules", "trigger, enabled")[1..], rules);
    }

    #[test]
    fn a_failing_migration_leaves_the_previous_schema() {
        let mut conn = Connection::open_in_memory().unwrap();
        let result = apply(
            &mut conn,
            &["CREATE TABLE a (id INTEGER) STRICT; CREATE TABLE a (id INTEGER) STRICT;"],
        );
        assert!(matches!(result, Err(CoreError::Storage(_))));
        assert_eq!(tables(&conn), 0);
        assert_eq!(version(&conn).unwrap(), 0);
    }

    #[test]
    fn refuses_a_database_from_a_newer_application() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "user_version", 999).unwrap();
        assert!(matches!(
            apply(&mut conn, PROFILE),
            Err(CoreError::Storage(_))
        ));
        assert_eq!(tables(&conn), 0);
    }
}
