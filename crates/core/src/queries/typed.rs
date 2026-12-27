//! Counters that only move when the user types a number: a gain is the difference between two of
//! them, however far apart.

use jiff::civil::Date;

use crate::counters::difference;
use crate::domain::{CounterTotal, TypedCounter, TypedGain};

/// The latest number, compared with the one before. Readings go from the oldest to the latest.
pub fn latest<I>(readings: I) -> Option<TypedCounter>
where
    I: DoubleEndedIterator<Item = (Date, u64)>,
{
    let mut backwards = readings.rev();
    let (day, value) = backwards.next()?;
    let gain = backwards
        .next()
        .map(|before| gain_between(before, (day, value)));
    Some(TypedCounter { value, day, gain })
}

pub fn gain_between(before: (Date, u64), after: (Date, u64)) -> TypedGain {
    TypedGain {
        amount: difference(after.1, before.1),
        since: before.0,
    }
}

pub fn total<'a>(counters: impl Iterator<Item = Option<&'a TypedCounter>>) -> CounterTotal {
    counters.fold(CounterTotal::default(), plus)
}

pub fn plus(total: CounterTotal, counter: Option<&TypedCounter>) -> CounterTotal {
    match counter {
        Some(counter) => CounterTotal {
            value: Some(total.value.unwrap_or(0).saturating_add(counter.value)),
            ..total
        },
        None => CounterTotal {
            unknown: total.unknown.saturating_add(1),
            ..total
        },
    }
}
