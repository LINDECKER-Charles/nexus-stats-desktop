//! Decides which profile is synchronised, and when. The application crate only provides the timer,
//! and shows what `SyncObserver` is told.

mod agenda;
mod allowance;
mod schedule;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::Mutex as AsyncMutex;

use crate::clock::Clock;
use crate::domain::{Account, SyncReport, SyncStatus, VideoPreview};
use crate::error::{CoreError, CoreResult};
use crate::profiles::Profiles;
use crate::sync::{Notice, SyncOutcome};
use agenda::Agenda;
use allowance::Allowance;

/// Told about every profile, whichever is on screen.
pub trait SyncObserver: Send + Sync {
    fn status_changed(&self, member_id: u32, status: SyncStatus);

    /// Statistics, activity or alerts of a profile are no longer the same.
    fn data_changed(&self, member_id: u32);

    /// What a synchronisation found, worth a notification. Never empty.
    fn found(&self, member_id: u32, notices: &[Notice]);
}

/// Runs synchronisations, one at a time whatever the number of profiles.
pub struct SyncCoordinator {
    profiles: Arc<Profiles>,
    clock: Arc<dyn Clock>,
    observer: Arc<dyn SyncObserver>,
    /// Held for the whole duration of a synchronisation.
    running: AsyncMutex<()>,
    /// Held while every profile is synchronised at the request of the user.
    refreshing: AsyncMutex<()>,
    /// Held while older statistics are read: a synchronisation does not wait for them.
    completing: AsyncMutex<()>,
    agenda: Mutex<Agenda>,
    allowance: Mutex<Allowance>,
}

impl SyncCoordinator {
    pub async fn new(
        profiles: Arc<Profiles>,
        clock: Arc<dyn Clock>,
        observer: Arc<dyn SyncObserver>,
    ) -> Self {
        let mut agenda = Agenda::default();
        for member_id in profiles.members() {
            let last_sync_at = match profiles.service(member_id).await {
                Ok(service) => service.last_sync_at().await,
                Err(error) => Err(error),
            };
            if let Err(error) = &last_sync_at {
                log::error!("the database of a profile could not be opened: {error}");
            }
            agenda.add(member_id, last_sync_at.unwrap_or(None));
        }
        Self {
            profiles,
            clock,
            observer,
            running: AsyncMutex::default(),
            refreshing: AsyncMutex::default(),
            completing: AsyncMutex::default(),
            agenda: Mutex::new(agenda),
            allowance: Mutex::default(),
        }
    }

    pub fn status(&self, member_id: u32) -> SyncStatus {
        self.agenda().status(member_id)
    }

    /// Looks up an account. A limit met here counts for every synchronisation.
    pub async fn find_account(&self, query: &str) -> CoreResult<Account> {
        self.heed(self.profiles.find_account(query).await)
    }

    /// Follows an account, see `Profiles::add`. A limit met here counts for every synchronisation.
    pub async fn add(&self, member_id: u32) -> CoreResult<()> {
        self.heed(self.profiles.add(member_id).await)
    }

    /// Tells what a link leads to. The title is only a help: without an answer, the user types it.
    /// A limit met here counts for every synchronisation.
    pub async fn preview_video(&self, member_id: u32, link: &str) -> CoreResult<VideoPreview> {
        let service = self.profiles.service(member_id).await?;
        let preview = service.recognise_video(link).await?;
        match self.heed(service.complete_preview(preview.clone()).await) {
            Ok(complete) => Ok(complete),
            Err(error) => {
                log::info!("the title of a video was not found: {error}");
                Ok(preview)
            }
        }
    }

    /// Synchronises a profile at the request of the user. Waits for the one of another profile, that
    /// the user knows nothing about; fails with `SyncInProgress` when it is already its turn.
    pub async fn sync(&self, member_id: u32) -> CoreResult<SyncReport> {
        if self.status(member_id).running {
            return Err(CoreError::SyncInProgress);
        }
        let _running = self.running.lock().await;
        let outcome = self.run(member_id).await?;
        self.allowance().renew(self.clock.now());
        Ok(outcome.report)
    }

    /// Synchronises every profile that is due, once each. Tells whether one succeeded.
    pub async fn sync_due(&self) -> bool {
        let rank = self.agenda().latest_attempt();
        let mut succeeded = false;
        // The user goes first: what remains is due at the next call.
        while let Ok(_running) = self.running.try_lock() {
            let due = self.agenda().next_due(self.clock.now(), rank);
            let Some(member_id) = due else {
                break;
            };
            // A failure is already logged and published.
            if self.run(member_id).await.is_ok() {
                succeeded = true;
                let interval = self.profiles.settings().sync_interval_minutes;
                self.allowance().renew_if_due(self.clock.now(), interval);
            }
        }
        succeeded
    }

    /// Synchronises every profile without waiting for its time, but for those that were meanwhile.
    /// Asked again while it runs, it does nothing more. Stops at the first rate limit.
    pub async fn sync_all(&self) -> bool {
        let Ok(_refreshing) = self.refreshing.try_lock() else {
            return false;
        };
        let rank = self.agenda().latest_attempt();
        let mut succeeded = false;
        for member_id in self.profiles.members() {
            let _running = self.running.lock().await;
            if self.agenda().was_attempted_since(member_id, rank) {
                continue;
            }
            if self.run(member_id).await.is_ok() && !succeeded {
                succeeded = true;
                // Once for the whole request, however many profiles there are.
                self.allowance().renew(self.clock.now());
            }
            if !self.agenda().accepts_requests(self.clock.now()) {
                break;
            }
        }
        succeeded
    }

    /// Reads a little more of the past, after a synchronisation. What the interval allows is split
    /// between all the profiles, and goes to the others once one of them is complete.
    pub async fn complete_history(&self) {
        let Ok(_completing) = self.completing.try_lock() else {
            return;
        };
        let mut waiting = self.profiles.members();
        while !waiting.is_empty() {
            let mut unfinished = Vec::new();
            for (served, member_id) in waiting.iter().enumerate() {
                let share = self.allowance().share(waiting.len() - served);
                if share == 0 || !self.agenda().accepts_requests(self.clock.now()) {
                    return;
                }
                if self.backfill(*member_id, share).await == share {
                    unfinished.push(*member_id);
                }
            }
            waiting = unfinished;
        }
    }

    /// To be called once a profile was removed.
    pub fn forget(&self, member_id: u32) {
        self.agenda().remove(member_id);
    }

    /// Applies a new interval without waiting for the next synchronisation.
    pub fn reschedule(&self) {
        let interval = self.profiles.settings().sync_interval_minutes;
        self.agenda().set_interval(self.clock.now(), interval);
        self.publish_all();
    }

    /// Requests made for the older statistics of a profile.
    async fn backfill(&self, member_id: u32, budget: u32) -> u32 {
        let outcome = match self.profiles.service(member_id).await {
            Ok(service) => service.backfill(budget).await,
            Err(error) => Err(error),
        };
        match outcome {
            Ok(outcome) => {
                self.allowance().spend(outcome.requests);
                if outcome.rate_limited {
                    self.refused(outcome.retry_after_secs);
                }
                if outcome.recorded > 0 {
                    self.observer.data_changed(member_id);
                }
                outcome.requests
            }
            Err(CoreError::NotTracking) => 0,
            Err(error) => {
                log::warn!("could not complete the history: {error}");
                0
            }
        }
    }

    /// `running` is held by the caller.
    async fn run(&self, member_id: u32) -> CoreResult<SyncOutcome> {
        // New to the agenda when it was just added.
        self.agenda().add(member_id, None);
        self.agenda().started(member_id);
        self.publish(member_id);
        let outcome = self.profiles.sync(member_id).await;
        match &outcome {
            Ok(outcome) => self.succeeded(member_id, outcome),
            // Removed meanwhile.
            Err(CoreError::NotTracking) => {
                self.agenda().remove(member_id);
                self.publish(member_id);
            }
            Err(error) => {
                log::warn!("synchronisation failed: {error}");
                let interval = self.profiles.settings().sync_interval_minutes;
                self.agenda()
                    .failed(member_id, self.clock.now(), interval, error);
                self.publish_all();
            }
        }
        outcome
    }

    fn succeeded(&self, member_id: u32, outcome: &SyncOutcome) {
        let now = self.clock.now();
        let interval = self.profiles.settings().sync_interval_minutes;
        self.agenda()
            .succeeded(member_id, now, interval, outcome.retry_after_secs);
        if outcome.rate_limited {
            self.agenda()
                .refused(now, interval, outcome.retry_after_secs);
        } else {
            self.agenda().accepted(now);
        }
        self.publish_all();
        self.observer.data_changed(member_id);
        if !outcome.notices.is_empty() {
            self.observer.found(member_id, &outcome.notices);
        }
    }

    fn heed<T>(&self, answer: CoreResult<T>) -> CoreResult<T> {
        if let Err(CoreError::RateLimited { retry_after_secs }) = &answer {
            self.refused(*retry_after_secs);
        }
        answer
    }

    fn refused(&self, retry_after_secs: Option<u64>) {
        let interval = self.profiles.settings().sync_interval_minutes;
        self.agenda()
            .refused(self.clock.now(), interval, retry_after_secs);
        self.publish_all();
    }

    fn publish(&self, member_id: u32) {
        self.observer
            .status_changed(member_id, self.status(member_id));
    }

    /// The next synchronisation of every profile depends on the server.
    fn publish_all(&self) {
        let members = self.agenda().members();
        for member_id in members {
            self.publish(member_id);
        }
    }

    fn agenda(&self) -> MutexGuard<'_, Agenda> {
        self.agenda.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn allowance(&self) -> MutexGuard<'_, Allowance> {
        self.allowance
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
