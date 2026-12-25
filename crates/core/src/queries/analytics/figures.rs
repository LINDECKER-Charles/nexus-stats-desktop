//! Figures and what can honestly be said about their evolution.

use crate::domain::{Figure, UnknownReason};

/// Below, one more or one less moves a percentage by 5 points: it is no trend.
const MIN_TREND_BASE: f64 = 20.0;
/// Below, one endorsement moves a rate by 2 points.
const MIN_RATE_BASE: i64 = 50;

pub type Known = Result<f64, UnknownReason>;
/// The two figures compared, the most recent one first.
pub type Sides = Result<(f64, f64), UnknownReason>;

impl Figure {
    pub const fn unknown(reason: UnknownReason) -> Self {
        Self {
            value: None,
            unknown: Some(reason),
            compared: None,
            previous: None,
            change: None,
            change_ratio: None,
            incomparable: None,
        }
    }

    /// `previous_base` is the count that the previous value rests on.
    pub fn compared(value: Known, sides: Sides, previous_base: f64) -> Self {
        let value = match value {
            Ok(value) => value,
            Err(reason) => return Self::unknown(reason),
        };
        let known = Self {
            value: Some(value),
            unknown: None,
            ..Self::unknown(UnknownReason::NotObserved)
        };
        match sides {
            Ok((current, previous)) => Self {
                compared: Some(current),
                previous: Some(previous),
                change: Some(current - previous),
                change_ratio: (previous_base >= MIN_TREND_BASE && previous > 0.0)
                    .then(|| (current - previous) / previous),
                ..known
            },
            Err(reason) => Self {
                incomparable: Some(reason),
                ..known
            },
        }
    }
}

/// Endorsements per download.
pub fn endorsement_rate(endorsements: i64, downloads: i64) -> Option<f64> {
    (downloads >= MIN_RATE_BASE).then(|| ratio(endorsements, downloads))
}

pub fn unique_share(unique: u64, downloads: u64) -> Option<f64> {
    let (unique, downloads) = (signed(unique), signed(downloads));
    (downloads >= MIN_RATE_BASE).then(|| ratio(unique, downloads))
}

/// Zero when there is nothing to divide by.
pub fn ratio(part: i64, whole: i64) -> f64 {
    if whole == 0 {
        0.0
    } else {
        number(part) / number(whole)
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "exact up to 2^53, far above any counter"
)]
pub const fn number(count: i64) -> f64 {
    count as f64
}

pub fn signed(count: u64) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_needs_both_sides() {
        let figure = Figure::compared(Ok(33.0), Ok((30.0, 24.0)), 24.0);
        assert_eq!(figure.value, Some(33.0));
        assert_eq!(figure.compared, Some(30.0));
        assert_eq!(figure.change, Some(6.0));
        assert_eq!(figure.change_ratio, Some(0.25));
        assert_eq!(figure.incomparable, None);

        let figure = Figure::compared(Ok(30.0), Err(UnknownReason::Incomplete), 0.0);
        assert_eq!(
            (figure.value, figure.previous, figure.change),
            (Some(30.0), None, None)
        );
        assert_eq!(figure.incomparable, Some(UnknownReason::Incomplete));
        assert_eq!(figure.unknown, None);

        let figure = Figure::compared(Err(UnknownReason::NotObserved), Ok((3.0, 3.0)), 3.0);
        assert_eq!(figure, Figure::unknown(UnknownReason::NotObserved));
    }

    #[test]
    fn a_tiny_base_gives_a_difference_but_no_percentage() {
        for previous in [0.0, 2.0, 19.0] {
            let figure = Figure::compared(Ok(20.0), Ok((20.0, previous)), previous);
            assert_eq!(figure.change, Some(20.0 - previous));
            assert_eq!(figure.change_ratio, None, "{previous}");
        }
    }

    #[test]
    fn a_rate_needs_enough_downloads() {
        assert_eq!(endorsement_rate(1, 3), None);
        assert_eq!(endorsement_rate(1, 50), Some(0.02));
        assert_eq!(unique_share(30, 60), Some(0.5));
    }
}
