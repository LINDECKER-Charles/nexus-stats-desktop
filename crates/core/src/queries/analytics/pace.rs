//! What a day is worth: the average one and the best one.

use jiff::civil::Date;

use super::readings::{Reading, Readings};
use crate::days;
use crate::domain::DayRange;

/// Average gain per day, and what it rests on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Average {
    pub gained: f64,
    pub days: u32,
    /// Set when it rests on a reading that also covers days before the range.
    pub since: Option<Date>,
}

impl Average {
    pub fn per_day(self) -> f64 {
        self.gained / f64::from(self.days)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BestDay {
    pub day: Date,
    pub gained: i64,
}

impl Readings {
    /// Over the days fully covered: today is not over, and the day of the discovery was not
    /// followed from its start.
    pub fn average(&self, range: DayRange) -> Option<Average> {
        let today = self.horizon.today;
        let first = self
            .starts_on(range)
            .map_or(Some(range.first), |day| day.tomorrow().ok())?;
        let over = DayRange {
            first,
            last: range.last.min(days::previous(today)),
        };
        if over.first > over.last {
            return None;
        }
        let followed: Vec<(Reading, DayRange)> = self
            .since(over.first)
            .iter()
            .filter(|row| row.day < today)
            .filter_map(|row| Some((*row, row.followed()?.overlap(over)?)))
            .collect();
        let days = distinct_days(followed.iter().rev().map(|(_, days)| *days));
        (days > 0).then(|| Average {
            gained: followed.iter().map(|(row, _)| row.share(over)).sum(),
            days,
            since: self.carried_into(over),
        })
    }

    /// The first of the days that gained the most, among those that were read on their own for the
    /// most part.
    pub fn best_day(&self, range: DayRange) -> Option<BestDay> {
        self.within(range)
            .chunk_by(|row, next| row.day == next.day)
            .filter_map(own_gain)
            .reduce(|best, day| if day.gained > best.gained { day } else { best })
    }
}

fn own_gain(rows: &[Reading]) -> Option<BestDay> {
    let is_carried = |row: &&Reading| row.carried_from().is_some();
    let carried: i64 = rows.iter().filter(is_carried).map(|row| row.gained).sum();
    let own: i64 = rows.iter().map(|row| row.gained).sum::<i64>() - carried;
    let day = rows.first()?.day;
    (own > 0 && carried.abs() <= own).then_some(BestDay { day, gained: own })
}

/// Expects the ranges from the one that ends last to the one that ends first.
fn distinct_days(ranges: impl Iterator<Item = DayRange>) -> u32 {
    let mut counted_from: Option<Date> = None;
    let mut days = 0;
    for range in ranges {
        let last = counted_from.map_or(range.last, |first| range.last.min(days::previous(first)));
        if range.first <= last {
            days += DayRange { last, ..range }.length();
            counted_from = Some(range.first);
        }
    }
    days
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn a_day_covered_twice_counts_once() {
        let range = |first, last| DayRange {
            first: date(2026, 3, first),
            last: date(2026, 3, last),
        };
        let ranges = [range(9, 9), range(3, 9), range(8, 8), range(2, 2)];
        assert_eq!(distinct_days(ranges.into_iter()), 8);
        assert_eq!(distinct_days([range(5, 6), range(1, 2)].into_iter()), 4);
        assert_eq!(distinct_days(std::iter::empty()), 0);
    }
}
