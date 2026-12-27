use std::time::Duration;

use jiff::Timestamp;

const FIRST_RETRY_MINUTES: u32 = 2;
const MAX_RETRY_AFTER: Duration = Duration::from_hours(24);
/// Clock corrections smaller than this are ignored.
const CLOCK_TOLERANCE: Duration = Duration::from_mins(1);
/// Caps the exponent so that the shift below cannot overflow.
const MAX_BACKOFF_STEPS: u32 = 10;

/// Decides when the next automatic synchronisation of a profile is due, or when Nexus Mods may be
/// asked again. Due at once until the first attempt.
#[derive(Debug, Clone, Default)]
pub struct Schedule {
    next_at: Option<Timestamp>,
    /// When `next_at` was decided.
    decided_at: Option<Timestamp>,
    failures: u32,
}

impl Schedule {
    pub const fn next_at(&self) -> Option<Timestamp> {
        self.next_at
    }

    /// Also due when the clock went back: what was decided with a clock that was ahead could be
    /// hours away, or years.
    pub fn is_due(&self, now: Timestamp) -> bool {
        let clock_went_back = self
            .decided_at
            .is_some_and(|decided| now + CLOCK_TOLERANCE < decided);
        clock_went_back || self.next_at.is_none_or(|next| next <= now)
    }

    /// Whether the last attempt failed, and the next one has to wait.
    pub fn is_backing_off(&self, now: Timestamp) -> bool {
        self.failures > 0 && !self.is_due(now)
    }

    /// `retry_after` comes from the server, in seconds.
    pub fn succeeded(&mut self, now: Timestamp, interval_minutes: u32, retry_after: Option<u64>) {
        self.failures = 0;
        self.wait(now, minutes(interval_minutes), retry_after);
    }

    /// Retries sooner than the regular interval, doubling the wait each time.
    pub fn failed(&mut self, now: Timestamp, interval_minutes: u32, retry_after: Option<u64>) {
        let steps = self.failures.min(MAX_BACKOFF_STEPS);
        self.failures = self.failures.saturating_add(1);

        let backoff = minutes((FIRST_RETRY_MINUTES << steps).min(interval_minutes));
        self.wait(now, backoff, retry_after);
    }

    pub fn set_interval(
        &mut self,
        now: Timestamp,
        last_success_at: Option<Timestamp>,
        interval_minutes: u32,
    ) {
        // While attempts are failing, the back-off decides.
        if self.failures > 0 {
            return;
        }
        if let Some(last) = last_success_at {
            self.next_at = Some((last + minutes(interval_minutes)).max(now));
            self.decided_at = Some(now);
        }
    }

    /// Same as `failed`, for the server as a whole: an answer given meanwhile to another profile
    /// never shortens the wait already asked for.
    pub fn refused(&mut self, now: Timestamp, interval_minutes: u32, retry_after: Option<u64>) {
        let planned = self.next_at.filter(|_| !self.is_due(now));
        self.failed(now, interval_minutes, retry_after);
        self.next_at = self.next_at.max(planned);
    }

    fn wait(&mut self, now: Timestamp, delay: Duration, retry_after: Option<u64>) {
        // Obeyed up to a day, so that a bogus value cannot stop the app.
        let requested = Duration::from_secs(retry_after.unwrap_or(0)).min(MAX_RETRY_AFTER);
        self.next_at = Some(now + delay.max(requested));
        self.decided_at = Some(now);
    }
}

const fn minutes(count: u32) -> Duration {
    Duration::from_mins(count as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(count: u32) -> Timestamp {
        Timestamp::UNIX_EPOCH + minutes(count)
    }

    #[test]
    fn is_due_at_once_then_after_each_interval() {
        let mut schedule = Schedule::default();
        assert!(schedule.is_due(at(0)));

        schedule.succeeded(at(0), 30, None);
        assert!(!schedule.is_due(at(29)));
        assert!(schedule.is_due(at(30)));
    }

    #[test]
    fn a_clock_that_goes_back_does_not_freeze_it() {
        let mut schedule = Schedule::default();
        schedule.succeeded(at(600), 30, None);
        assert!(!schedule.is_due(at(599)));
        assert!(schedule.is_due(at(120)));

        schedule.succeeded(at(120), 30, None);
        assert!(!schedule.is_due(at(121)));
    }

    #[test]
    fn a_refusal_only_ever_postpones() {
        let mut schedule = Schedule::default();
        schedule.refused(at(0), 30, Some(3_600));
        assert_eq!(schedule.next_at(), Some(at(60)));
        schedule.refused(at(1), 30, None);
        assert_eq!(schedule.next_at(), Some(at(60)));
        schedule.refused(at(50), 30, Some(1_200));
        assert_eq!(schedule.next_at(), Some(at(70)));
        // Decided with a clock that was ahead: not a wait the server asked for.
        schedule.refused(at(5), 30, Some(60));
        assert!(schedule.next_at() < Some(at(40)));
    }

    #[test]
    fn backs_off_up_to_the_interval() {
        let mut schedule = Schedule::default();
        let mut waits = Vec::new();
        for _ in 0..6 {
            schedule.failed(at(0), 30, None);
            waits.push(schedule.next_at());
        }
        let expected = [2, 4, 8, 16, 30, 30].map(|minutes| Some(at(minutes)));
        assert_eq!(waits, expected);
    }

    #[test]
    fn success_resets_the_back_off() {
        let mut schedule = Schedule::default();
        schedule.failed(at(0), 30, None);
        schedule.failed(at(0), 30, None);
        schedule.succeeded(at(0), 30, None);
        schedule.failed(at(0), 30, None);
        assert_eq!(schedule.next_at(), Some(at(2)));
    }

    #[test]
    fn waits_as_long_as_the_server_asks() {
        let mut schedule = Schedule::default();
        schedule.failed(at(0), 30, Some(3_600));
        assert_eq!(schedule.next_at(), Some(at(60)));

        schedule.failed(at(0), 30, Some(u64::MAX));
        assert_eq!(schedule.next_at(), Some(at(24 * 60)));

        schedule.succeeded(at(0), 30, Some(3_600));
        assert_eq!(schedule.next_at(), Some(at(60)));
    }

    #[test]
    fn a_new_interval_counts_from_the_last_success() {
        let mut schedule = Schedule::default();
        schedule.succeeded(at(0), 60, None);
        schedule.set_interval(at(10), Some(at(0)), 15);
        assert_eq!(schedule.next_at(), Some(at(15)));

        schedule.set_interval(at(40), Some(at(0)), 15);
        assert_eq!(schedule.next_at(), Some(at(40)));
    }

    #[test]
    fn a_new_interval_does_not_shorten_a_back_off() {
        let mut schedule = Schedule::default();
        schedule.failed(at(0), 60, Some(3_600));
        schedule.set_interval(at(1), Some(at(0)), 15);
        assert_eq!(schedule.next_at(), Some(at(60)));
    }
}
