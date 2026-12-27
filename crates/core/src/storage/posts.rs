use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::{Connection, Row};

use super::convert::{count, day as day_column, to_db};
use crate::error::CoreResult;

/// A number typed on a local day.
pub type Reading = (Date, u64);

pub fn record(conn: &Connection, mod_uid: &str, day: Date, posts: u64) -> CoreResult<()> {
    conn.prepare_cached(
        "INSERT INTO mod_posts (mod_uid, day, posts) VALUES (?1, ?2, ?3)
         ON CONFLICT (mod_uid, day) DO UPDATE SET posts = excluded.posts",
    )?
    .execute((mod_uid, day.to_string(), to_db(posts)))?;
    Ok(())
}

/// The two latest readings of every mod up to a day, oldest first: enough for a gain.
pub fn latest(conn: &Connection, last: Date) -> CoreResult<HashMap<String, Vec<Reading>>> {
    let mut statement = conn.prepare_cached(
        "SELECT mod_uid, day, posts
         FROM (SELECT *, ROW_NUMBER() OVER (PARTITION BY mod_uid ORDER BY day DESC) AS rank
               FROM mod_posts WHERE day <= ?1)
         WHERE rank <= 2
         ORDER BY mod_uid, day",
    )?;
    let rows = statement.query_map([last.to_string()], |row| {
        Ok((row.get("mod_uid")?, reading(row)?))
    })?;
    let mut by_mod: HashMap<String, Vec<Reading>> = HashMap::new();
    for row in rows {
        let (mod_uid, reading) = row?;
        by_mod.entry(mod_uid).or_default().push(reading);
    }
    Ok(by_mod)
}

/// Readings of a mod up to `last`, oldest first, starting with the one that `first` is compared
/// with.
pub fn of_mod(
    conn: &Connection,
    mod_uid: &str,
    first: Date,
    last: Date,
) -> CoreResult<Vec<Reading>> {
    let mut statement = conn.prepare_cached(
        "SELECT day, posts FROM mod_posts
         WHERE mod_uid = ?1 AND day <= ?3
           AND day >= COALESCE(
               (SELECT MAX(day) FROM mod_posts WHERE mod_uid = ?1 AND day < ?2), ?2)
         ORDER BY day",
    )?;
    let rows = statement.query_map((mod_uid, first.to_string(), last.to_string()), reading)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn reading(row: &Row<'_>) -> rusqlite::Result<Reading> {
    Ok((day_column(row, "day")?, count(row, "posts")?))
}
