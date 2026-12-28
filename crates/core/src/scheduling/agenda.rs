use std::collections::BTreeMap;

use jiff::Timestamp;

use super::schedule::Schedule;
use crate::domain::SyncStatus;
use crate::error::CoreError;

/// When each profile is due, and when Nexus Mods accepts requests again. The latter is shared:
/// a rate limit counts for the computer, not for one account.
#[derive(Default)]
pub struct Agenda {
    server: Schedule,
    profiles: BTreeMap<u32, Progress>,
    attempts: u64,
}

#[derive(Default)]
struct Progress {
    status: SyncStatus,
    schedule: Schedule,
    /// Rank of the latest attempt, all profiles included. Zero until the first one.
    last_attempt: u64,
}

impl Agenda {
    pub fn add(&mut self, member_id: u32, last_success_at: Option<Timestamp>) {
        self.profiles.entry(member_id).or_insert_with(|| Progress {
            status: SyncStatus {
                last_success_at,
                ..SyncStatus::default()
            },
            ..Progress::default()
        });
    }

    pub fn refresh(
        &mut self,
        member_id: u32,
        last: Option<Timestamp>,
        now: Timestamp,
        interval: u32,
    ) {
        let progress = self.profiles.entry(member_id).or_default();
        progress.status.last_success_at = last;
        progress.schedule.set_interval(now, last, interval);
    }

    pub fn member_due(&self, member_id: u32, now: Timestamp) -> bool {
        self.accepts_requests(now)
            && self
                .profiles
                .get(&member_id)
                .is_none_or(|progress| progress.schedule.is_due(now))
    }

    pub fn remove(&mut self, member_id: u32) {
        self.profiles.remove(&member_id);
    }

    pub fn members(&self) -> Vec<u32> {
        self.profiles.keys().copied().collect()
    }

    pub fn status(&self, member_id: u32) -> SyncStatus {
        let Some(progress) = self.profiles.get(&member_id) else {
            return SyncStatus::default();
        };
        SyncStatus {
            next_sync_at: progress.schedule.next_at().map(|next| {
                self.server
                    .next_at()
                    .map_or(next, |server| next.max(server))
            }),
            ..progress.status.clone()
        }
    }

    pub fn accepts_requests(&self, now: Timestamp) -> bool {
        self.server.is_due(now)
    }

    /// Rank to give to `was_attempted_since` later. A synchronisation that is running counts as one
    /// to come: its answer will be as fresh.
    pub fn latest_attempt(&self) -> u64 {
        let is_running = self.profiles.values().any(|it| it.status.running);
        self.attempts - u64::from(is_running)
    }

    pub fn was_attempted_since(&self, member_id: u32, rank: u64) -> bool {
        self.profiles
            .get(&member_id)
            .is_some_and(|progress| progress.last_attempt > rank)
    }

    /// The due profile that has waited the longest since its last attempt, so that one that keeps
    /// failing, or the first of the list, never goes before the others twice. Leaves out those that
    /// were attempted since `rank`.
    pub fn next_due(&self, now: Timestamp, rank: u64) -> Option<u32> {
        if !self.accepts_requests(now) {
            return None;
        }
        self.profiles
            .iter()
            .filter(|(_, progress)| progress.schedule.is_due(now) && progress.last_attempt <= rank)
            .min_by_key(|(_, progress)| progress.last_attempt)
            .map(|(member_id, _)| *member_id)
    }

    pub fn started(&mut self, member_id: u32) {
        self.attempts += 1;
        if let Some(progress) = self.profiles.get_mut(&member_id) {
            progress.last_attempt = self.attempts;
            progress.status.running = true;
        }
    }

    pub fn succeeded(
        &mut self,
        member_id: u32,
        now: Timestamp,
        interval_minutes: u32,
        retry_after: Option<u64>,
    ) {
        if let Some(progress) = self.profiles.get_mut(&member_id) {
            progress.status.running = false;
            progress.status.last_success_at = Some(now);
            progress.status.last_error = None;
            progress
                .schedule
                .succeeded(now, interval_minutes, retry_after);
        }
    }

    pub fn failed(
        &mut self,
        member_id: u32,
        now: Timestamp,
        interval_minutes: u32,
        error: &CoreError,
    ) {
        let retry_after = match error {
            CoreError::RateLimited { retry_after_secs } => {
                self.refused(now, interval_minutes, *retry_after_secs);
                *retry_after_secs
            }
            _ => None,
        };
        if let Some(progress) = self.profiles.get_mut(&member_id) {
            progress.status.running = false;
            progress.status.last_error = Some(error.to_ipc());
            progress.schedule.failed(now, interval_minutes, retry_after);
        }
    }

    /// Nexus Mods asked to be slowed down: nobody asks anything before the delay is over.
    pub fn refused(&mut self, now: Timestamp, interval_minutes: u32, retry_after: Option<u64>) {
        self.server.refused(now, interval_minutes, retry_after);
    }

    /// Nexus Mods answered everything it was asked. A wait it asked for still runs to its end: the
    /// request may have left before, or have been insisted on by the user.
    pub fn accepted(&mut self, now: Timestamp) {
        if self.server.is_due(now) {
            self.server = Schedule::default();
        }
    }

    pub fn set_interval(&mut self, now: Timestamp, interval_minutes: u32) {
        for progress in self.profiles.values_mut() {
            progress
                .schedule
                .set_interval(now, progress.status.last_success_at, interval_minutes);
        }
    }
}
