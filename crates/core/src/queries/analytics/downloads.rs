//! Downloads read during a period, by day and by mod.

use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::{Connection, Row, named_params};

use super::horizon::Horizon;
use super::readings::{Reading, Readings};
use super::scope::Scope;
use crate::days;
use crate::domain::DayRange;
use crate::error::CoreResult;
use crate::storage::convert::{day as day_column, optional_day};

/// What a mod gained over a period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModGain {
    /// `None` when it was only discovered.
    pub gained: Option<i64>,
    /// Oldest day that the gains are counted from.
    baseline: Option<Date>,
    /// Day it was discovered.
    pub known_from: Option<Date>,
}

impl ModGain {
    /// Set when the gain also covers days before the period.
    pub fn since(self, range: DayRange) -> Option<Date> {
        self.baseline
            .filter(|day| *day < days::previous(range.first))
    }
}

/// First reading of a mod released since the application last looked: all of its downloads date
/// from its release.
struct Birth {
    uid: String,
    reading: Reading,
}

/// The mods come first in every plan: each one is a contiguous part of the primary key.
const ROWS: &str = "FROM json_each(:uids) u CROSS JOIN mods m ON m.uid = u.value
     CROSS JOIN daily_stats s ON s.mod_uid = m.uid AND s.day BETWEEN :first AND :last
     WHERE (m.archived_on IS NULL OR m.archived_on > s.day)";

pub struct Downloads {
    births: Vec<Birth>,
}

impl Downloads {
    pub fn load(conn: &Connection, scope: &Scope) -> CoreResult<Self> {
        Ok(Self {
            births: births(conn, scope)?,
        })
    }

    /// Gains are added up when they cover the same days.
    pub fn by_day(
        &self,
        conn: &Connection,
        scope: &Scope,
        range: DayRange,
        horizon: Horizon,
    ) -> CoreResult<Readings> {
        let mut statement = conn.prepare_cached(&format!(
            "SELECT s.day AS day, s.baseline_day AS baseline, COUNT(*) AS mods,
                    SUM(s.downloads_close - s.downloads_open) AS gained
             {ROWS} GROUP BY s.day, s.baseline_day"
        ))?;
        let rows = statement.query_map(
            named_params! {
                ":uids": scope.uids,
                ":first": range.first.to_string(),
                ":last": range.last.to_string(),
            },
            |row| {
                let reading = Reading {
                    day: day_column(row, "day")?,
                    gained: row.get("gained")?,
                    baseline: optional_day(row, "baseline")?,
                    is_release: false,
                };
                Ok((reading, row.get::<_, i64>("mods")?))
            },
        )?;
        let mut readings: Vec<Reading> = Vec::new();
        for row in rows {
            let (reading, mods) = row?;
            readings.extend(self.without_births(reading, mods));
        }
        let births = self.births.iter().map(|birth| birth.reading);
        readings.extend(births.filter(|birth| range.contains(birth.day)));
        Ok(Readings::new(readings, horizon))
    }

    /// The first reading of a mod has no baseline, whether it was released or discovered.
    fn without_births(&self, reading: Reading, mods: i64) -> Option<Reading> {
        if reading.baseline.is_some() {
            return Some(reading);
        }
        let born = self.births.iter().map(|birth| birth.reading);
        let born = born.filter(|birth| birth.day == reading.day);
        let (count, gained) = born.fold((0, 0), |(count, gained), birth| {
            (count + 1, gained + birth.gained)
        });
        (mods > count).then_some(Reading {
            gained: reading.gained - gained,
            ..reading
        })
    }

    pub fn by_mod(
        &self,
        conn: &Connection,
        scope: &Scope,
        range: DayRange,
    ) -> CoreResult<HashMap<String, ModGain>> {
        let mut statement = conn.prepare_cached(&format!(
            "SELECT s.mod_uid AS uid,
                    CASE WHEN MAX(s.baseline_day IS NOT NULL
                                  OR s.downloads_close <> s.downloads_open)
                         THEN SUM(s.downloads_close - s.downloads_open) END AS gained,
                    MIN(CASE WHEN s.downloads_close <> s.downloads_open THEN s.baseline_day END)
                        AS baseline,
                    MIN(CASE WHEN s.baseline_day IS NULL THEN s.day END) AS known_from
             {ROWS} GROUP BY s.mod_uid"
        ))?;
        let rows = statement.query_map(
            named_params! {
                ":uids": scope.uids,
                ":first": range.first.to_string(),
                ":last": range.last.to_string(),
            },
            |row| Ok((row.get("uid")?, ModGain::from_row(row)?)),
        )?;
        let mut gains: HashMap<String, ModGain> = rows.collect::<rusqlite::Result<_>>()?;
        let born = self.births.iter();
        for birth in born.filter(|birth| range.contains(birth.reading.day)) {
            if let Some(gain) = gains.get_mut(&birth.uid) {
                gain.baseline = birth.reading.baseline;
                gain.known_from = None;
            }
        }
        Ok(gains)
    }
}

impl ModGain {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            gained: row.get("gained")?,
            baseline: optional_day(row, "baseline")?,
            known_from: optional_day(row, "known_from")?,
        })
    }
}

/// A mod at zero when it was discovered is only a birth when it was released after the day read
/// before: it may have waited for its first download for years.
fn births(conn: &Connection, scope: &Scope) -> CoreResult<Vec<Birth>> {
    let mut statement = conn.prepare_cached(
        "SELECT s.mod_uid AS uid, s.day AS day, s.downloads_close AS gained,
                (SELECT MAX(day) FROM daily_stats WHERE day < s.day) AS read_before
         FROM json_each(:uids) u
         CROSS JOIN daily_stats s ON s.mod_uid = u.value
             AND s.day = (SELECT MIN(day) FROM daily_stats WHERE mod_uid = u.value)
         WHERE s.baseline_day IS NULL AND s.downloads_open = 0 AND s.downloads_close > 0",
    )?;
    let mut rows = statement.query(named_params! { ":uids": scope.uids })?;
    let mut births = Vec::new();
    while let Some(row) = rows.next()? {
        let uid: String = row.get("uid")?;
        let day = day_column(row, "day")?;
        let read_before = optional_day(row, "read_before")?;
        let Some(item) = scope.index_of(&uid).map(|index| &scope.mods[index]) else {
            continue;
        };
        if item.counts_on(day) && item.created_on >= read_before.unwrap_or(day) {
            births.push(Birth {
                uid,
                reading: Reading {
                    day,
                    gained: row.get("gained")?,
                    baseline: Some(days::previous(item.created_on.min(day))),
                    is_release: true,
                },
            });
        }
    }
    Ok(births)
}

/// First day with a reading.
pub fn first_day(conn: &Connection, scope: &Scope) -> CoreResult<Option<Date>> {
    Ok(conn
        .prepare_cached(
            "SELECT MIN((SELECT MIN(day) FROM daily_stats WHERE mod_uid = u.value)) AS day
             FROM json_each(?1) u",
        )?
        .query_row([&scope.uids], |row| optional_day(row, "day"))?)
}
