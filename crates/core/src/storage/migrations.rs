use rusqlite::{Connection, TransactionBehavior};

use crate::error::{CoreError, CoreResult};

/// Applied in order; the position is the schema version. Released entries must never change.
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_initial.sql"),
    include_str!("migrations/0002_analytics.sql"),
];

pub fn migrate(conn: &mut Connection) -> CoreResult<()> {
    apply(conn, MIGRATIONS)
}

fn apply(conn: &mut Connection, migrations: &[&str]) -> CoreResult<()> {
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

fn version(conn: &Connection) -> CoreResult<usize> {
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
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let created = tables(&conn);
        migrate(&mut conn).unwrap();
        assert!(created > 0);
        assert_eq!(tables(&conn), created);
        assert_eq!(version(&conn).unwrap(), MIGRATIONS.len());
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
        assert!(matches!(migrate(&mut conn), Err(CoreError::Storage(_))));
        assert_eq!(tables(&conn), 0);
    }
}
