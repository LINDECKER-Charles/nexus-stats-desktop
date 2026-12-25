//! Endorsements given during a period.

use std::collections::HashMap;

use jiff::Timestamp;
use jiff::civil::{Date, Weekday};
use rusqlite::{Connection, Row, named_params};

use super::coverage::Coverage;
use super::horizon::Life;
use super::scope::Scope;
use crate::clock::Clock;
use crate::domain::{DayRange, EndorsementTiming, PointGain, UnknownReason};
use crate::error::CoreResult;
use crate::storage::convert::instant;

/// Below, the busiest day or hour is a matter of chance.
const MIN_FOR_HABITS: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Given {
    /// Position of the mod in the scope.
    pub mod_index: usize,
    pub member_id: u32,
    pub at: Timestamp,
    pub day: Date,
    hour: usize,
}

impl Given {
    fn from_row(row: &Row<'_>, clock: &dyn Clock, mod_index: usize) -> rusqlite::Result<Self> {
        let at = instant(row, "endorsed_at")?;
        Ok(Self {
            mod_index,
            member_id: row.get("member_id")?,
            at,
            day: clock.day_of(at),
            hour: usize::try_from(clock.time_of(at).hour()).unwrap_or(0),
        })
    }
}

/// Oldest first.
pub struct Endorsements {
    given: Vec<Given>,
}

impl Endorsements {
    /// Leaves out the mods that `coverage` does: a part of theirs would pass for all of them.
    pub fn load(
        conn: &Connection,
        clock: &dyn Clock,
        scope: &Scope,
        range: DayRange,
        coverage: &Coverage,
    ) -> CoreResult<Self> {
        let positions: HashMap<&str, usize> = scope
            .mods
            .iter()
            .enumerate()
            .filter(|(index, _)| coverage.includes(*index))
            .map(|(index, item)| (item.uid(), index))
            .collect();
        let mut statement = conn.prepare_cached(
            "SELECT e.mod_uid AS mod_uid, e.member_id AS member_id, e.endorsed_at AS endorsed_at
             FROM json_each(:uids) u
             CROSS JOIN endorsements e ON e.mod_uid = u.value
                 AND e.endorsed_at >= :start AND e.endorsed_at < :end",
        )?;
        let mut rows = statement.query(named_params! {
            ":uids": scope.uids,
            ":start": clock.start_of(range.first).as_second(),
            ":end": clock.bounds_of(range.last).end.as_second(),
        })?;
        let mut given = Vec::new();
        while let Some(row) = rows.next()? {
            let uid = row.get_ref("mod_uid")?.as_str().unwrap_or_default();
            let Some(&mod_index) = positions.get(uid) else {
                continue;
            };
            let item = Given::from_row(row, clock, mod_index)?;
            // A mod stops counting the day it leaves the public list, as for downloads.
            if scope.mods[mod_index].counts_on(item.day) {
                given.push(item);
            }
        }
        given.sort_unstable_by_key(|item| (item.at, item.mod_index, item.member_id));
        Ok(Self { given })
    }

    pub fn within(&self, range: DayRange) -> &[Given] {
        let start = self.given.partition_point(|item| item.day < range.first);
        let end = self.given.partition_point(|item| item.day <= range.last);
        &self.given[start..end.max(start)]
    }

    pub fn count(&self, range: DayRange) -> i64 {
        i64::try_from(self.within(range).len()).unwrap_or(i64::MAX)
    }

    /// One step of a series. `running` is what the previous steps counted.
    pub fn step(
        &self,
        range: DayRange,
        coverage: &Coverage,
        life: Life,
        running: &mut i64,
    ) -> PointGain {
        let unknown = |reason| PointGain {
            unknown: Some(reason),
            ..PointGain::default()
        };
        let Some(alive) = life.within(range) else {
            return unknown(life.absence(range).unwrap_or(UnknownReason::NotCovered));
        };
        let Some(known) = coverage.known.and_then(|known| known.overlap(alive)) else {
            return unknown(UnknownReason::NotCovered);
        };
        let gained = self.count(known);
        *running += gained;
        PointGain {
            gained: Some(gained),
            cumulative: Some(*running),
            incomplete: !coverage.is_whole(alive),
            ..PointGain::default()
        }
    }

    pub fn timing(&self, known: Option<DayRange>) -> EndorsementTiming {
        let Some(range) = known else {
            return EndorsementTiming {
                weekdays: None,
                hours: None,
                significant: false,
            };
        };
        let given = self.within(range);
        let mut weekdays = vec![0; 7];
        let mut hours = vec![0; 24];
        for item in given {
            weekdays[position_of(item.day.weekday())] += 1;
            hours[item.hour] += 1;
        }
        EndorsementTiming {
            weekdays: Some(weekdays),
            hours: Some(hours),
            significant: given.len() >= MIN_FOR_HABITS,
        }
    }
}

fn position_of(weekday: Weekday) -> usize {
    usize::try_from(weekday.to_monday_zero_offset()).unwrap_or(0)
}
