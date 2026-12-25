//! Headline figures of a period, each next to the one of the period before.

use super::coverage::Coverage;
use super::endorsements::Endorsements;
use super::figures::{Known, Sides, endorsement_rate, number};
use super::pace::Average;
use super::range::{Compared, Period};
use super::readings::Readings;
use crate::domain::{AnalyticsSummary, DayRange, Figure, UnknownReason};

pub struct Summary<'a> {
    pub period: Period,
    pub downloads: &'a Readings,
    pub endorsements: &'a Endorsements,
    pub coverage: &'a Coverage,
    /// The same for the days that `period` is compared with.
    pub previous_coverage: Option<Coverage>,
}

impl Summary<'_> {
    pub fn build(&self) -> AnalyticsSummary {
        let Period { range, compared } = self.period;
        let average = self.downloads.average(range);
        let rate = self.rate_of(range, self.coverage);
        AnalyticsSummary {
            downloads: compared_gain(self.downloads, self.period),
            endorsements: self.endorsements_given(),
            endorsement_rate: self.rate(rate.map(|(rate, _)| rate)),
            endorsement_rate_range: rate.ok().map(|(_, days)| days),
            downloads_per_day: per_day(self.downloads, range, average, compared),
            measured_days: average.map_or(0, |average| average.days),
            measured_since: average.and_then(|average| average.since),
            best_day: best_day(self.downloads, range, compared),
            best_day_on: self.downloads.best_day(range).map(|best| best.day),
        }
    }

    /// Both sides, when their endorsements are all known.
    fn covered(&self) -> Result<(Compared, &Coverage), UnknownReason> {
        let compared = self.period.compared?;
        let before = self.previous_coverage.as_ref();
        before
            .filter(|before| {
                self.coverage.is_complete(compared.current) && before.is_complete(compared.previous)
            })
            .map(|before| (compared, before))
            .ok_or(UnknownReason::NotCovered)
    }

    fn endorsements_given(&self) -> Figure {
        let count = |range: DayRange| number(self.endorsements.count(range));
        let sides = self
            .covered()
            .map(|(compared, _)| (count(compared.current), count(compared.previous)));
        Figure::compared(
            self.coverage
                .known
                .map(count)
                .ok_or(UnknownReason::NotCovered),
            sides,
            previous_of(sides),
        )
    }

    fn rate(&self, value: Known) -> Figure {
        let sides = self.covered().and_then(|(compared, before)| {
            let compared = comparable(self.downloads, compared)?;
            let (current, _) = self.rate_of(compared.current, self.coverage)?;
            let (previous, _) = self.rate_of(compared.previous, before)?;
            Ok((current, previous))
        });
        let compared = self.period.compared.ok();
        let base = compared.map_or(0, |compared| self.endorsements.count(compared.previous));
        Figure::compared(value, sides, number(base))
    }

    /// Over the days for which both downloads and endorsements are known, which come with it.
    fn rate_of(
        &self,
        range: DayRange,
        coverage: &Coverage,
    ) -> Result<(f64, DayRange), UnknownReason> {
        let known = coverage
            .known
            .and_then(|known| known.overlap(range))
            .filter(|_| coverage.unread_mods == 0)
            .ok_or(UnknownReason::NotCovered)?;
        // The first day of tracking was not followed from its start.
        let followed_from = self
            .downloads
            .starts_on(range)
            .map_or(range.first, |day| day.tomorrow().unwrap_or(day));
        let shared = DayRange {
            first: known.first.max(followed_from),
            last: known.last,
        };
        let gained = self
            .downloads
            .total(shared)
            .ok_or_else(|| self.downloads.absence(range))?;
        if !self.downloads.is_complete(shared) {
            return Err(UnknownReason::Incomplete);
        }
        endorsement_rate(self.endorsements.count(shared), gained)
            .map(|rate| (rate, shared))
            .ok_or(UnknownReason::TooFew)
    }
}

/// Gain of a counter. Two periods are only compared when both are fully known.
pub fn compared_gain(readings: &Readings, period: Period) -> Figure {
    let total = |range: DayRange| -> Known {
        let total = readings.total(range).map(number);
        total.ok_or_else(|| readings.absence(range))
    };
    let sides = period
        .compared
        .and_then(|compared| comparable(readings, compared))
        .and_then(|compared| Ok((total(compared.current)?, total(compared.previous)?)));
    Figure::compared(total(period.range), sides, previous_of(sides))
}

fn comparable(readings: &Readings, compared: Compared) -> Result<Compared, UnknownReason> {
    if readings.total(compared.previous).is_none() {
        Err(readings.absence(compared.previous))
    } else if readings.is_complete(compared.current) && readings.is_complete(compared.previous) {
        Ok(compared)
    } else {
        Err(UnknownReason::Incomplete)
    }
}

fn previous_of(sides: Sides) -> f64 {
    sides.map_or(0.0, |(_, previous)| previous)
}

fn per_day(
    readings: &Readings,
    range: DayRange,
    average: Option<Average>,
    compared: Result<Compared, UnknownReason>,
) -> Figure {
    let average_of = |range: DayRange| readings.average(range).ok_or(UnknownReason::NoCompleteDay);
    let sides = compared
        .and_then(|compared| comparable(readings, compared))
        .and_then(|compared| {
            Ok((
                average_of(compared.current)?,
                average_of(compared.previous)?,
            ))
        });
    let value = match average {
        _ if readings.total(range).is_none() => Err(readings.absence(range)),
        Some(average) => Ok(average.per_day()),
        None => Err(UnknownReason::NoCompleteDay),
    };
    Figure::compared(
        value,
        sides.map(|(current, previous)| (current.per_day(), previous.per_day())),
        sides.map_or(0.0, |(_, previous)| previous.gained),
    )
}

fn best_day(
    readings: &Readings,
    range: DayRange,
    compared: Result<Compared, UnknownReason>,
) -> Figure {
    let best = |range: DayRange| readings.best_day(range).map(|best| number(best.gained));
    let value = best(range).ok_or_else(|| {
        let rows = readings.within(range);
        if readings.total(range).is_none() {
            readings.absence(range)
        } else if rows.iter().any(|row| row.gained > 0) {
            UnknownReason::Incomplete
        } else {
            UnknownReason::NoGain
        }
    });
    // One day more or less changes everything when some of them are not known.
    let sides = compared
        .and_then(|compared| comparable(readings, compared))
        .and_then(|Compared { current, previous }| {
            if readings.is_daily(current) && readings.is_daily(previous) {
                let best = |range| best(range).unwrap_or(0.0);
                Ok((best(current), best(previous)))
            } else {
                Err(UnknownReason::Incomplete)
            }
        });
    Figure::compared(value, sides, previous_of(sides))
}
