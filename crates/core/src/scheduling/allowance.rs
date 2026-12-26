use jiff::{SignedDuration, Timestamp};

/// Requests that complete the history, for all the profiles together: up to 2,000 endorsements per
/// interval, without weighing on the rate limit.
const REQUESTS: u32 = 20;

/// Requests left for older statistics. Shared, so that following ten accounts does not cost ten
/// times as much.
#[derive(Debug, Default)]
pub struct Allowance {
    left: u32,
    renewed_at: Option<Timestamp>,
}

impl Allowance {
    /// Renewed once per interval, whatever the number of profiles synchronised meanwhile.
    pub fn renew_if_due(&mut self, now: Timestamp, interval_minutes: u32) {
        let interval = SignedDuration::from_mins(interval_minutes.into());
        let elapsed = self.renewed_at.map(|last| now.duration_since(last));
        // Also when the clock went back.
        if elapsed.is_none_or(|elapsed| elapsed.is_negative() || elapsed >= interval) {
            self.renew(now);
        }
    }

    /// The user asked for a synchronisation.
    pub fn renew(&mut self, now: Timestamp) {
        self.left = REQUESTS;
        self.renewed_at = Some(now);
    }

    /// Fair part of one profile when `waiting` of them, itself included, have not been served yet.
    /// What it does not use goes to the following ones.
    pub fn share(&self, waiting: usize) -> u32 {
        let waiting = u32::try_from(waiting).unwrap_or(u32::MAX).max(1);
        self.left.div_ceil(waiting)
    }

    pub fn spend(&mut self, requests: u32) {
        self.left = self.left.saturating_sub(requests);
    }
}
