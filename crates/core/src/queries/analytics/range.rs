//! Local calendar periods.

use jiff::ToSpan;
use jiff::civil::Date;

use super::horizon::Life;
use crate::days;
use crate::domain::{AnalyticsPeriod, DayRange, UnknownReason};
use crate::error::{CoreError, CoreResult};

/// Nexus Mods opened in 2001: nothing can be asked before, and series stay bounded.
const FIRST_YEAR: i16 = 2001;
const MAX_DAYS: u32 = 3_660;

impl DayRange {
    pub fn length(self) -> u32 {
        u32::try_from(days_between(self.first, self.last) + 1).unwrap_or(0)
    }

    pub fn contains(self, day: Date) -> bool {
        self.first <= day && day <= self.last
    }

    pub fn overlap(self, other: Self) -> Option<Self> {
        let first = self.first.max(other.first);
        let last = self.last.min(other.last);
        (first <= last).then_some(Self { first, last })
    }

    /// The period of the same length that ends the day before.
    #[must_use]
    pub fn preceding(self) -> Self {
        let last = days::previous(self.first);
        Self {
            first: last.saturating_sub((i64::from(self.length()) - 1).days()),
            last,
        }
    }
}

/// Whole days from one day to another, negative when it goes back.
pub fn days_between(from: Date, to: Date) -> i64 {
    from.until(to).map_or(0, |span| i64::from(span.get_days()))
}

/// Two ranges of the same length, one right after the other. Neither holds the day in progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Compared {
    pub current: DayRange,
    pub previous: DayRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    pub range: DayRange,
    pub compared: Result<Compared, UnknownReason>,
}

impl Period {
    /// The same days, compared only when mods were public on both sides.
    pub fn during(self, life: Life) -> Self {
        Self {
            compared: self.compared.and_then(|days| life.compare(days)),
            ..self
        }
    }

    /// Every day to read, those of the comparison included.
    pub fn whole(self) -> DayRange {
        DayRange {
            first: self
                .compared
                .map_or(self.range.first, |days| days.previous.first),
            last: self.range.last,
        }
    }
}

/// `first_known` is the beginning of the history, when there is any.
pub fn resolve(
    period: AnalyticsPeriod,
    today: Date,
    first_known: Option<Date>,
) -> CoreResult<Period> {
    let ending_today = |first: Date| DayRange {
        first: first.min(today),
        last: today,
    };
    let range = match period {
        AnalyticsPeriod::Days { count } if (1..=MAX_DAYS).contains(&count) => {
            ending_today(today.saturating_sub((i64::from(count) - 1).days()))
        }
        AnalyticsPeriod::Days { count } => {
            return Err(CoreError::InvalidInput(format!("a period of {count} days")));
        }
        AnalyticsPeriod::Year => {
            let first = today.saturating_sub(1.year());
            ending_today(first.tomorrow().unwrap_or(first))
        }
        AnalyticsPeriod::All => {
            return Ok(Period {
                range: ending_today(first_known.unwrap_or(today)),
                compared: Err(UnknownReason::NoPreviousPeriod),
            });
        }
        AnalyticsPeriod::Custom { first, last } => custom(first, last, today)?,
    };
    Ok(Period {
        range,
        compared: compare(range, today),
    })
}

fn compare(range: DayRange, today: Date) -> Result<Compared, UnknownReason> {
    let current = DayRange {
        first: range.first,
        last: range.last.min(days::previous(today)),
    };
    if current.last < current.first {
        return Err(UnknownReason::NoCompleteDay);
    }
    Ok(Compared {
        current,
        previous: current.preceding(),
    })
}

fn custom(first: Date, last: Date, today: Date) -> CoreResult<DayRange> {
    if first > last || first > today || first.year() < FIRST_YEAR {
        return Err(CoreError::InvalidInput(format!(
            "a period from {first} to {last}"
        )));
    }
    Ok(DayRange {
        first,
        last: last.min(today),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    fn range(first: &str, last: &str) -> DayRange {
        DayRange {
            first: day(first),
            last: day(last),
        }
    }

    #[test]
    fn periods_end_today_and_compare_the_days_that_are_over() {
        let today = day("2026-03-30");
        let custom = |first, last| AnalyticsPeriod::Custom {
            first: day(first),
            last: day(last),
        };
        let cases = [
            (
                AnalyticsPeriod::Days { count: 7 },
                range("2026-03-24", "2026-03-30"),
                range("2026-03-24", "2026-03-29"),
                range("2026-03-18", "2026-03-23"),
            ),
            (
                AnalyticsPeriod::Year,
                range("2025-03-31", "2026-03-30"),
                range("2025-03-31", "2026-03-29"),
                range("2024-04-01", "2025-03-30"),
            ),
            (
                custom("2026-03-01", "2026-04-30"),
                range("2026-03-01", "2026-03-30"),
                range("2026-03-01", "2026-03-29"),
                range("2026-01-31", "2026-02-28"),
            ),
            (
                custom("2026-03-01", "2026-03-10"),
                range("2026-03-01", "2026-03-10"),
                range("2026-03-01", "2026-03-10"),
                range("2026-02-19", "2026-02-28"),
            ),
        ];
        for (period, expected, current, previous) in cases {
            let resolved = resolve(period, today, None).unwrap();
            assert_eq!(resolved.range, expected);
            assert_eq!(resolved.compared, Ok(Compared { current, previous }));
            assert_eq!(current.length(), previous.length());
        }
    }

    #[test]
    fn today_alone_is_not_compared() {
        let today = day("2026-03-30");
        let resolved = resolve(AnalyticsPeriod::Days { count: 1 }, today, None).unwrap();
        assert_eq!(resolved.range, range("2026-03-30", "2026-03-30"));
        assert_eq!(resolved.compared, Err(UnknownReason::NoCompleteDay));
    }

    #[test]
    fn the_whole_history_has_nothing_before_it() {
        let today = day("2026-03-30");
        let known = Some(day("2025-11-02"));
        let resolved = resolve(AnalyticsPeriod::All, today, known).unwrap();
        assert_eq!(resolved.range, range("2025-11-02", "2026-03-30"));
        assert_eq!(resolved.compared, Err(UnknownReason::NoPreviousPeriod));
        let empty = resolve(AnalyticsPeriod::All, today, None).unwrap();
        assert_eq!(empty.range, range("2026-03-30", "2026-03-30"));
    }

    #[test]
    fn refuses_periods_that_make_no_sense() {
        let today = day("2026-03-30");
        let custom = |first, last| AnalyticsPeriod::Custom {
            first: day(first),
            last: day(last),
        };
        for period in [
            AnalyticsPeriod::Days { count: 0 },
            AnalyticsPeriod::Days { count: 100_000 },
            custom("2026-03-02", "2026-03-01"),
            custom("2026-04-01", "2026-04-02"),
            custom("0001-01-01", "2026-03-01"),
        ] {
            let result = resolve(period, today, None);
            assert!(matches!(result, Err(CoreError::InvalidInput(_))));
        }
    }
}
