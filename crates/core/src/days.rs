//! Calendar arithmetic. It saturates: the bounds of the calendar are out of reach in practice.

use jiff::ToSpan;
use jiff::civil::Date;

/// First day of a window of `length` days that ends on `last`, both included.
pub fn window_start(last: Date, length: i32) -> Date {
    last.saturating_sub((length - 1).days())
}

pub fn previous(day: Date) -> Date {
    day.yesterday().unwrap_or(day)
}

/// The day gains are counted from, when it is worth telling: gains counted from the day before are
/// simply those of the day.
pub fn gap_before(day: Date, baseline: Option<Date>) -> Option<Date> {
    baseline.filter(|baseline| *baseline < previous(day))
}

/// Every day of a window, oldest first.
pub fn window(last: Date, length: i32) -> impl Iterator<Item = Date> {
    window_start(last, length)
        .series(1_i32.day())
        .take_while(move |day| *day <= last)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    #[test]
    fn a_window_includes_both_ends() {
        let days: Vec<_> = window(day("2026-03-01"), 3).collect();
        assert_eq!(
            days,
            [day("2026-02-27"), day("2026-02-28"), day("2026-03-01")]
        );
    }

    #[test]
    fn only_an_older_baseline_is_a_gap() {
        let today = day("2026-03-10");
        assert_eq!(gap_before(today, None), None);
        assert_eq!(gap_before(today, Some(day("2026-03-09"))), None);
        let older = Some(day("2026-03-08"));
        assert_eq!(gap_before(today, older), older);
    }
}
