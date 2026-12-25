mod schedule;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use nexus_stats_core::StatsService;
use nexus_stats_core::domain::{SyncReport, SyncStatus};
use nexus_stats_core::error::{CoreError, CoreResult};
use tauri::{AppHandle, Emitter};
use tokio::time::MissedTickBehavior;

use crate::notifications;
use crate::state::SettingsCache;
use schedule::Schedule;

const STATUS_CHANGED: &str = "sync-status-changed";
const DATA_CHANGED: &str = "data-changed";

/// The scheduler compares wall-clock times at this pace rather than sleeping until the next
/// synchronisation: a long sleep drifts when the computer is suspended.
const TICK: Duration = Duration::from_secs(20);

/// Runs synchronisations, one at a time, and tells the UI and the user about them.
#[derive(Clone)]
pub struct SyncCoordinator {
    app: AppHandle,
    stats: Arc<StatsService>,
    settings: SettingsCache,
    /// Held for the whole duration of a synchronisation.
    running: Arc<tokio::sync::Mutex<()>>,
    progress: Arc<Mutex<Progress>>,
}

#[derive(Default)]
struct Progress {
    status: SyncStatus,
    schedule: Schedule,
}

impl SyncCoordinator {
    pub fn new(
        app: AppHandle,
        stats: Arc<StatsService>,
        settings: SettingsCache,
        last_success_at: Option<Timestamp>,
    ) -> Self {
        let progress = Progress {
            status: SyncStatus {
                last_success_at,
                ..SyncStatus::default()
            },
            schedule: Schedule::default(),
        };
        Self {
            app,
            stats,
            settings,
            running: Arc::default(),
            progress: Arc::new(Mutex::new(progress)),
        }
    }

    pub fn status(&self) -> SyncStatus {
        self.lock().status.clone()
    }

    /// Fails with `SyncInProgress` when a synchronisation is already running.
    pub async fn run(&self) -> CoreResult<SyncReport> {
        let Ok(running) = self.running.try_lock() else {
            return Err(CoreError::SyncInProgress);
        };
        self.run_exclusively(running).await
    }

    /// Runs the first synchronisation of a newly tracked account. The core has interrupted the one
    /// of the previous account, which may still be winding down.
    pub async fn run_first(&self) -> CoreResult<SyncReport> {
        let running = self.running.lock().await;
        self.run_exclusively(running).await
    }

    async fn run_exclusively(
        &self,
        _running: tokio::sync::MutexGuard<'_, ()>,
    ) -> CoreResult<SyncReport> {
        self.update(|progress| progress.status.running = true);

        let outcome = self.stats.sync().await;
        let settings = self.settings.get();
        let now = Timestamp::now();
        self.update(|progress| {
            progress.status.running = false;
            match &outcome {
                Ok(outcome) => {
                    progress.status.last_success_at = Some(now);
                    progress.status.last_error = None;
                    progress.schedule.succeeded(
                        now,
                        settings.sync_interval_minutes,
                        outcome.retry_after_secs,
                    );
                }
                Err(CoreError::NotTracking) => progress.forget(),
                Err(error) => {
                    log::warn!("synchronisation failed: {error}");
                    progress.status.last_error = Some(error.to_ipc());
                    progress.schedule.failed(
                        now,
                        settings.sync_interval_minutes,
                        retry_after(error),
                    );
                }
            }
            progress.status.next_sync_at = progress.schedule.next_at();
        });

        let outcome = outcome?;
        self.notify_data_changed();
        notifications::show_notices(&self.app, &settings, &outcome.notices);
        if !outcome.rate_limited {
            self.start_backfill();
        }
        Ok(outcome.report)
    }

    /// Reads a little more of the past in its own task: the synchronisation is over for the user,
    /// and the next one does not wait for it.
    fn start_backfill(&self) {
        let coordinator = self.clone();
        tauri::async_runtime::spawn(async move {
            match coordinator.stats.backfill().await {
                Ok(outcome) => {
                    if let Some(seconds) = outcome.retry_after_secs {
                        coordinator.hold_back(seconds);
                    }
                    if outcome.recorded > 0 {
                        coordinator.notify_data_changed();
                    }
                }
                Err(CoreError::NotTracking) => {}
                Err(error) => log::warn!("could not complete the history: {error}"),
            }
        });
    }

    fn hold_back(&self, retry_after_secs: u64) {
        self.update(|progress| {
            progress
                .schedule
                .hold_back(Timestamp::now(), retry_after_secs);
            progress.status.next_sync_at = progress.schedule.next_at();
        });
    }

    /// Applies a new interval without waiting for the next synchronisation.
    pub fn reschedule(&self) {
        let interval = self.settings.get().sync_interval_minutes;
        self.update(|progress| {
            progress.schedule.set_interval(
                Timestamp::now(),
                progress.status.last_success_at,
                interval,
            );
            progress.status.next_sync_at = progress.schedule.next_at();
        });
    }

    /// Clears what is known about past synchronisations once no account is tracked.
    pub async fn reset(&self) {
        let _running = self.running.lock().await;
        self.update(Progress::forget);
        self.notify_data_changed();
    }

    pub fn notify_data_changed(&self) {
        self.emit(DATA_CHANGED, ());
    }

    pub fn start_scheduler(&self) {
        let coordinator = self.clone();
        tauri::async_runtime::spawn(async move {
            let mut ticks = tokio::time::interval(TICK);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                ticks.tick().await;
                coordinator.tick().await;
            }
        });
    }

    async fn tick(&self) {
        match self.stats.account().await {
            Ok(Some(_)) => {}
            Ok(None) => return,
            Err(error) => {
                log::error!("could not read the tracked account: {error}");
                return;
            }
        }
        if self.lock().schedule.is_due(Timestamp::now()) {
            // The outcome is already logged and published by `run`.
            let _ = self.run().await;
        }
        match self.stats.take_due_digest().await {
            Ok(Some(summary)) => {
                notifications::show_digest(&self.app, &self.settings.get(), &summary);
            }
            Ok(None) => {}
            Err(error) => log::warn!("could not prepare the daily digest: {error}"),
        }
    }

    fn update(&self, change: impl FnOnce(&mut Progress)) {
        let status = {
            let mut progress = self.lock();
            change(&mut progress);
            progress.status.clone()
        };
        self.emit(STATUS_CHANGED, status);
    }

    fn emit<T: serde::Serialize + Clone>(&self, event: &str, payload: T) {
        if let Err(error) = self.app.emit(event, payload) {
            log::warn!("could not emit '{event}': {error}");
        }
    }

    fn lock(&self) -> MutexGuard<'_, Progress> {
        self.progress.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Progress {
    fn forget(&mut self) {
        *self = Self::default();
    }
}

fn retry_after(error: &CoreError) -> Option<u64> {
    match error {
        CoreError::RateLimited { retry_after_secs } => *retry_after_secs,
        _ => None,
    }
}
