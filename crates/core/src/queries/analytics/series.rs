//! The same figures cut into days, weeks or months.

use jiff::civil::Date;

use super::account::AccountReadings;
use super::coverage::Coverage;
use super::endorsements::Endorsements;
use super::readings::Readings;
use crate::domain::{AnalyticsSeries, DayRange, Granularity, SeriesPoint};

/// More bars than that cannot be told apart. Months are always offered.
const MAX_POINTS: u32 = 124;
const DAYS_PER_WEEK: u32 = 7;
/// Below, a coarser granularity would leave a couple of bars.
const MIN_DAYS_FOR_WEEKS: u32 = 14;
const MIN_DAYS_FOR_MONTHS: u32 = 60;

pub struct Sources<'a> {
    pub downloads: &'a Readings,
    pub endorsements: &'a Endorsements,
    pub coverage: &'a Coverage,
    pub account: &'a AccountReadings,
}

pub fn build(range: DayRange, sources: &Sources<'_>) -> Vec<AnalyticsSeries> {
    offered(range.length())
        .into_iter()
        .map(|granularity| AnalyticsSeries {
            granularity,
            points: points(range, granularity, sources),
        })
        .collect()
}

pub(super) fn offered(days: u32) -> Vec<Granularity> {
    let mut offered = Vec::new();
    if days <= MAX_POINTS {
        offered.push(Granularity::Day);
    }
    if (MIN_DAYS_FOR_WEEKS..=MAX_POINTS * DAYS_PER_WEEK).contains(&days) {
        offered.push(Granularity::Week);
    }
    if days >= MIN_DAYS_FOR_MONTHS {
        offered.push(Granularity::Month);
    }
    offered
}

fn points(range: DayRange, granularity: Granularity, sources: &Sources<'_>) -> Vec<SeriesPoint> {
    let horizon = sources.downloads.horizon;
    let mut running = [0; 5];
    steps(range, granularity)
        .map(|step| SeriesPoint {
            range: step,
            in_progress: step.contains(horizon.today),
            downloads: sources.downloads.step(step, &mut running[0]),
            endorsements: sources.endorsements.step(
                step,
                sources.coverage,
                horizon.life,
                &mut running[1],
            ),
            unique_downloads: sources.account.unique_downloads.step(step, &mut running[2]),
            kudos: sources.account.kudos.step(step, &mut running[3]),
            profile_views: sources.account.profile_views.step(step, &mut running[4]),
        })
        .collect()
}

/// Consecutive steps that cover the range exactly.
pub(super) fn steps(range: DayRange, granularity: Granularity) -> impl Iterator<Item = DayRange> {
    let step_from = move |first: Date| {
        (first <= range.last).then(|| DayRange {
            first,
            last: last_day(first, granularity).min(range.last),
        })
    };
    std::iter::successors(step_from(range.first), move |step| {
        step.last.tomorrow().ok().and_then(step_from)
    })
}

/// Last day of the calendar step a day belongs to.
fn last_day(day: Date, granularity: Granularity) -> Date {
    match granularity {
        Granularity::Day => day,
        Granularity::Week => {
            let left = 6 - i64::from(day.weekday().to_monday_zero_offset());
            day.saturating_add(jiff::Span::new().days(left))
        }
        Granularity::Month => day.last_of_month(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(first: &str, last: &str, granularity: Granularity) -> Vec<(String, String)> {
        let range = DayRange {
            first: first.parse().unwrap(),
            last: last.parse().unwrap(),
        };
        steps(range, granularity)
            .map(|step| (step.first.to_string(), step.last.to_string()))
            .collect()
    }

    fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
        expected
            .iter()
            .map(|(first, last)| ((*first).to_owned(), (*last).to_owned()))
            .collect()
    }

    #[test]
    fn steps_follow_the_calendar_and_stay_within_the_range() {
        assert_eq!(
            // From a Wednesday to a Tuesday.
            cut("2025-12-24", "2026-01-06", Granularity::Week),
            pairs(&[
                ("2025-12-24", "2025-12-28"),
                ("2025-12-29", "2026-01-04"),
                ("2026-01-05", "2026-01-06"),
            ])
        );
        assert_eq!(
            cut("2026-01-31", "2026-03-01", Granularity::Month),
            pairs(&[
                ("2026-01-31", "2026-01-31"),
                ("2026-02-01", "2026-02-28"),
                ("2026-03-01", "2026-03-01"),
            ])
        );
        assert_eq!(cut("2026-01-31", "2026-02-02", Granularity::Day).len(), 3);
    }

    #[test]
    fn a_granularity_is_offered_when_it_can_be_read() {
        use Granularity::{Day, Month, Week};
        let cases = [
            (1, vec![Day]),
            (7, vec![Day]),
            (30, vec![Day, Week]),
            (90, vec![Day, Week, Month]),
            (365, vec![Week, Month]),
            (5_000, vec![Month]),
        ];
        for (days, expected) in cases {
            assert_eq!(offered(days), expected, "{days}");
        }
    }
}
