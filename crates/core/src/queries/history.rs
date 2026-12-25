use std::collections::HashMap;

use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::{Connection, named_params};

use crate::clock::Clock;
use crate::days;
use crate::domain::DayPoint;
use crate::error::CoreResult;
use crate::storage::convert::{day as day_column, instant, optional_day, optional_instant};

/// Mods a history adds up.
#[derive(Debug, Clone, Copy)]
pub enum Scope<'a> {
    /// The whole account. A mod stops counting the day it leaves the public list.
    Account,
    Mod(&'a str),
}

impl<'a> Scope<'a> {
    const fn mod_uid(self) -> Option<&'a str> {
        match self {
            Self::Account => None,
            Self::Mod(uid) => Some(uid),
        }
    }
}

/// One point per calendar day, oldest first.
pub fn history(
    conn: &Connection,
    clock: &dyn Clock,
    scope: Scope<'_>,
    last: Date,
    length: i32,
) -> CoreResult<Vec<DayPoint>> {
    let first = days::window_start(last, length);
    let downloads = downloads_by_day(conn, scope, first, last)?;
    let endorsements = endorsements_by_day(conn, clock, scope, first, last)?;
    let coverage = Coverage::load(conn, scope)?;
    Ok(days::window(last, length)
        .map(|day| DayPoint {
            day,
            downloads: downloads.get(&day).copied(),
            endorsements: coverage
                .includes(clock.start_of(day))
                .then(|| endorsements.get(&day).copied().unwrap_or(0)),
        })
        .collect())
}

fn downloads_by_day(
    conn: &Connection,
    scope: Scope<'_>,
    first: Date,
    last: Date,
) -> CoreResult<HashMap<Date, i64>> {
    let mut statement = conn.prepare_cached(
        "SELECT s.day AS day, SUM(s.downloads_close - s.downloads_open) AS gained
         FROM daily_stats s JOIN mods m ON m.uid = s.mod_uid
         WHERE s.day BETWEEN :first AND :last
           AND (m.uid = :uid
                OR (:uid IS NULL AND (m.archived_on IS NULL OR m.archived_on > s.day)))
         GROUP BY s.day",
    )?;
    let rows = statement.query_map(
        named_params! {
            ":first": first.to_string(),
            ":last": last.to_string(),
            ":uid": scope.mod_uid(),
        },
        |row| Ok((day_column(row, "day")?, row.get("gained")?)),
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn endorsements_by_day(
    conn: &Connection,
    clock: &dyn Clock,
    scope: Scope<'_>,
    first: Date,
    last: Date,
) -> CoreResult<HashMap<Date, u32>> {
    let mut statement = conn.prepare_cached(
        "SELECT e.endorsed_at AS endorsed_at, m.archived_on AS archived_on
         FROM endorsements e JOIN mods m ON m.uid = e.mod_uid
         WHERE e.endorsed_at >= :start AND e.endorsed_at < :end AND (:uid IS NULL OR m.uid = :uid)",
    )?;
    let rows = statement.query_map(
        named_params! {
            ":start": clock.start_of(first).as_second(),
            ":end": clock.bounds_of(last).end.as_second(),
            ":uid": scope.mod_uid(),
        },
        |row| {
            Ok((
                instant(row, "endorsed_at")?,
                optional_day(row, "archived_on")?,
            ))
        },
    )?;
    let mut by_day = HashMap::new();
    for row in rows {
        let (endorsed_at, archived_on) = row?;
        let day = clock.day_of(endorsed_at);
        if scope.mod_uid().is_some() || archived_on.is_none_or(|archived| archived > day) {
            *by_day.entry(day).or_default() += 1;
        }
    }
    Ok(by_day)
}

/// Instants whose endorsements are known. An account is covered as far as its least covered mod;
/// mods whose endorsements could not be fetched yet are left out, as the next synchronisation
/// retries them.
enum Coverage {
    Nothing,
    Since(Timestamp),
    Everything,
}

impl Coverage {
    fn load(conn: &Connection, scope: Scope<'_>) -> CoreResult<Self> {
        let (fetched, from): (u32, _) = conn
            .prepare_cached(
                "SELECT COUNT(*) AS fetched, MAX(endorsements_covered_from) AS covered_from
                 FROM mods
                 WHERE endorsements_synced_count IS NOT NULL AND (?1 IS NULL OR uid = ?1)",
            )?
            .query_row([scope.mod_uid()], |row| {
                Ok((row.get("fetched")?, optional_instant(row, "covered_from")?))
            })?;
        Ok(match (fetched, from) {
            (0, _) => Self::Nothing,
            (_, Some(from)) => Self::Since(from),
            (_, None) => Self::Everything,
        })
    }

    fn includes(&self, start_of_day: Timestamp) -> bool {
        match self {
            Self::Nothing => false,
            Self::Since(from) => start_of_day >= *from,
            Self::Everything => true,
        }
    }
}
