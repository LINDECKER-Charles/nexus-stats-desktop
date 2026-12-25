use std::ops::Range;

use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;

/// Source of time and of the local calendar. Statistics are grouped by the user's days, not UTC's.
pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;

    /// Local calendar day an instant falls on.
    fn day_of(&self, instant: Timestamp) -> Date;

    /// Local wall-clock time of an instant.
    fn time_of(&self, instant: Timestamp) -> Time;

    /// Instant a local day starts at.
    fn start_of(&self, day: Date) -> Timestamp;

    fn today(&self) -> Date {
        self.day_of(self.now())
    }

    /// Instants covered by a local day. Lasts 23 or 25 hours across daylight saving changes.
    fn bounds_of(&self, day: Date) -> Range<Timestamp> {
        let next = day.tomorrow().unwrap_or(day);
        self.start_of(day)..self.start_of(next)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    /// To the second, which is what storage keeps: an instant reads back as it was written.
    fn now(&self) -> Timestamp {
        let now = Timestamp::now();
        Timestamp::from_second(now.as_second()).unwrap_or(now)
    }

    fn day_of(&self, instant: Timestamp) -> Date {
        instant.to_zoned_datetime(TimeZone::system()).date()
    }

    fn time_of(&self, instant: Timestamp) -> Time {
        instant.to_zoned_datetime(TimeZone::system()).time()
    }

    fn start_of(&self, day: Date) -> Timestamp {
        start_of_day(TimeZone::system(), day)
    }
}

/// Some time zones skip midnight when daylight saving starts: the day then begins at the first
/// instant that exists.
pub(crate) fn start_of_day(zone: TimeZone, day: Date) -> Timestamp {
    day.to_zoned_datetime(zone)
        .and_then(|midnight| midnight.start_of_day())
        // Only the very first and last days of the calendar have no instant to give.
        .map_or(Timestamp::UNIX_EPOCH, |start| start.timestamp())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_starts_at_its_first_instant() {
        let cases = [
            ("UTC0", "2026-03-10", "2026-03-10T00:00:00Z"),
            (
                "CET-1CEST,M3.5.0,M10.5.0/3",
                "2026-03-29",
                "2026-03-28T23:00:00Z",
            ),
            (
                "CET-1CEST,M3.5.0,M10.5.0/3",
                "2026-03-30",
                "2026-03-29T22:00:00Z",
            ),
            // Clocks jump from Saturday midnight to 01:00 on Sunday.
            (
                "<-04>4<-03>,M9.1.6/24,M4.1.6/24",
                "2026-09-06",
                "2026-09-06T04:00:00Z",
            ),
        ];
        for (zone, day, expected) in cases {
            let zone = TimeZone::posix(zone).unwrap();
            let start = start_of_day(zone.clone(), day.parse().unwrap());
            assert_eq!(start, expected.parse().unwrap(), "{day}");
            assert_eq!(start.to_zoned_datetime(zone).date(), day.parse().unwrap());
        }
    }

    #[test]
    fn the_system_calendar_is_consistent() {
        let clock = SystemClock;
        let today = clock.today();
        let bounds = clock.bounds_of(today);
        assert_eq!(clock.day_of(bounds.start), today);
        assert_eq!(clock.day_of(bounds.end), today.tomorrow().unwrap());
    }
}
