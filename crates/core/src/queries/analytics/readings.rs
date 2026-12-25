//! Gains of a counter that is only known when it is read. A reading covers every day since the
//! previous one, so what happened on which day is only known when they follow each other.
//!
//! The mods of a scope are not always read at the same time: one was released in the evening,
//! another one was hidden for a week. Their gains stay apart, each with the days it covers.

use jiff::civil::Date;

use super::figures::{number, ratio};
use super::horizon::Horizon;
use crate::days;
use crate::domain::{DayRange, PointGain, UnknownReason};

/// Part of a total under which gains whose days are not known do not matter: a mod released after
/// the last reading of a day must not cast doubt on an account that gains hundreds of times more.
const NEGLIGIBLE: f64 = 0.01;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    pub day: Date,
    pub gained: i64,
    /// Last day read before this one. `None` when the counter was discovered that day, whose gain
    /// is then partial.
    pub baseline: Option<Date>,
    /// First reading of a mod released meanwhile, whose baseline is the eve of its release: it
    /// does not tell that the other counters were already followed.
    pub is_release: bool,
}

impl Reading {
    /// Set when part of the gain comes from earlier days, back to the end of that one.
    pub fn carried_from(self) -> Option<Date> {
        days::gap_before(self.day, self.baseline).filter(|_| self.gained != 0)
    }

    /// Days followed from their start to their end.
    pub fn followed(self) -> Option<DayRange> {
        let first = self.baseline?.tomorrow().ok()?;
        (first <= self.day).then_some(DayRange {
            first,
            last: self.day,
        })
    }

    fn covered(self) -> DayRange {
        self.followed().unwrap_or(DayRange {
            first: self.day,
            last: self.day,
        })
    }

    /// What falls within the range when the gain is split evenly between the days it covers.
    pub fn share(self, range: DayRange) -> f64 {
        let covered = self.covered();
        let shared = covered.overlap(range).map_or(0, DayRange::length);
        number(self.gained) * ratio(shared.into(), covered.length().into())
    }

    fn goes_beyond(self, range: DayRange) -> bool {
        let covered = self.covered();
        self.gained != 0 && covered.overlap(range) != Some(covered)
    }
}

/// Sorted by day. Several on the same day when they do not start on the same one.
#[derive(Debug, Clone)]
pub struct Readings {
    rows: Vec<Reading>,
    pub horizon: Horizon,
}

impl Readings {
    pub fn new(mut rows: Vec<Reading>, horizon: Horizon) -> Self {
        rows.sort_unstable_by_key(|row| (row.day, row.baseline));
        Self { rows, horizon }
    }

    /// From successive values of a counter, oldest first.
    pub fn of_values(values: impl Iterator<Item = (Date, i64)>, horizon: Horizon) -> Self {
        let mut previous: Option<(Date, i64)> = None;
        let rows = values
            .map(|(day, value)| {
                let before = previous.replace((day, value));
                Reading {
                    day,
                    gained: before.map_or(0, |(_, before)| value - before),
                    baseline: before.map(|(day, _)| day),
                    is_release: false,
                }
            })
            .collect();
        Self::new(rows, horizon)
    }

    pub fn within(&self, range: DayRange) -> &[Reading] {
        let rows = self.since(range.first);
        &rows[..rows.partition_point(|row| row.day <= range.last)]
    }

    /// Readings made from that day on.
    pub fn since(&self, first: Date) -> &[Reading] {
        &self.rows[self.rows.partition_point(|row| row.day < first)..]
    }

    /// `None` when nothing was read, or nothing more than the starting point of the counter.
    pub fn total(&self, range: DayRange) -> Option<i64> {
        let rows = self.within(range);
        rows.iter()
            .any(|row| row.baseline.is_some() || row.gained != 0)
            .then(|| rows.iter().map(|row| row.gained).sum())
    }

    /// Why there is no total.
    pub fn absence(&self, range: DayRange) -> UnknownReason {
        let life = self.horizon.life;
        life.absence(range)
            .unwrap_or(if self.within(range).is_empty() {
                UnknownReason::NotObserved
            } else {
                UnknownReason::FirstReading
            })
    }

    /// Set when the total also holds gains from before the range, enough of them to matter.
    pub fn carried_into(&self, range: DayRange) -> Option<Date> {
        let eve = days::previous(range.first);
        let is_older = |row: &&Reading| row.carried_from().is_some_and(|day| day < eve);
        let carried = || self.within(range).iter().filter(is_older);
        let outside = carried().map(|row| (number(row.gained) - row.share(range)).abs());
        self.matters(outside.sum(), range)
            .then(|| carried().filter_map(|row| row.carried_from()).min())
            .flatten()
    }

    /// Set when the counter was discovered during the range.
    pub fn starts_on(&self, range: DayRange) -> Option<Date> {
        let rows = self.within(range);
        let first = rows.first()?.day;
        let mut others = rows
            .iter()
            .take_while(|row| row.day == first && !row.is_release)
            .peekable();
        others.peek()?;
        others.all(|row| row.baseline.is_none()).then_some(first)
    }

    /// Whether the total is what was gained during the range, no more and no less. A day in
    /// progress is not held against it.
    pub fn is_complete(&self, range: DayRange) -> bool {
        !self.within(range).is_empty()
            && self.starts_on(range).is_none()
            && self.carried_into(range).is_none()
            && !self.leaks_out(range)
            && !self.stops_early(range)
    }

    /// Every day was read on its own, so that days can be compared with each other.
    pub fn is_daily(&self, range: DayRange) -> bool {
        let carried = self
            .within(range)
            .iter()
            .filter(|row| row.carried_from().is_some())
            .map(|row| number(row.gained).abs());
        self.is_complete(range)
            && self.unobserved_days(range) == 0
            && !self.matters(carried.sum(), range)
    }

    /// Days without a reading since the counter exists and is known. What follows the last
    /// synchronisation is not missing: it is still to be read.
    pub fn unobserved_days(&self, range: DayRange) -> u32 {
        let rows = self.within(range);
        let reached = self.horizon.reached(range).filter(|_| !rows.is_empty());
        let alive = reached.and_then(|reached| self.horizon.life.within(reached));
        let Some(alive) = alive else {
            return 0;
        };
        let known = DayRange {
            first: self.starts_on(range).unwrap_or(alive.first),
            ..alive
        };
        let read = rows.chunk_by(|row, next| row.day == next.day).count();
        known
            .length()
            .saturating_sub(u32::try_from(read).unwrap_or(u32::MAX))
    }

    /// One step of a series. `running` is what was gained by the previous steps.
    pub fn step(&self, range: DayRange, running: &mut i64) -> PointGain {
        let estimated = self.estimate(range);
        let Some(gained) = self.total(range) else {
            return PointGain {
                estimated,
                unknown: Some(self.absence(range)),
                ..PointGain::default()
            };
        };
        *running += gained;
        PointGain {
            gained: Some(gained),
            unknown: None,
            cumulative: Some(*running),
            estimated,
            since: self.carried_into(range),
            incomplete: self.starts_on(range).is_some() || self.stops_early(range),
        }
    }

    /// Splits the readings that cover several days evenly between these days. `None` when no
    /// reading goes beyond the range.
    fn estimate(&self, range: DayRange) -> Option<f64> {
        let rows = self.since(range.first).iter();
        let concerned = rows.filter(|row| row.covered().overlap(range).is_some());
        let mut goes_beyond = false;
        let mut estimate = 0.0;
        for row in concerned {
            goes_beyond |= row.goes_beyond(range);
            estimate += row.share(range);
        }
        goes_beyond.then_some(estimate)
    }

    /// Later readings hold gains of the range, enough of them to matter.
    fn leaks_out(&self, range: DayRange) -> bool {
        let later = self.since(range.first).iter();
        let later = later.filter(|row| row.day > range.last);
        self.matters(later.map(|row| row.share(range).abs()).sum(), range)
    }

    fn matters(&self, gained: f64, range: DayRange) -> bool {
        gained > number(self.total(range).unwrap_or(0).abs()) * NEGLIGIBLE
    }

    fn stops_early(&self, range: DayRange) -> bool {
        let Some(alive) = self.horizon.life.within(range) else {
            return true;
        };
        let today = self.horizon.today;
        self.within(range).last().is_none_or(|last| {
            let not_read_yet = alive.last == today && last.day == days::previous(today);
            last.day < alive.last && !not_read_yet
        })
    }
}
