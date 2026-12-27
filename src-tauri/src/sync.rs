//! Puts `SyncCoordinator` to work: a timer, events for the UI and notifications for the user.

use std::sync::Arc;
use std::time::Duration;

use nexus_stats_core::clock::Clock;
use nexus_stats_core::domain::{
    Account, DataChanged, SyncReport, SyncStatus, SyncStatusChanged, VideoPreview,
};
use nexus_stats_core::error::CoreResult;
use nexus_stats_core::{Notice, Profiles, SyncCoordinator, SyncObserver};
use tauri::{AppHandle, Emitter};
use tokio::time::{Interval, MissedTickBehavior};

use crate::notifications;

const STATUS_CHANGED: &str = "sync-status-changed";
const DATA_CHANGED: &str = "data-changed";

/// The scheduler compares wall-clock times at this pace rather than sleeping until the next
/// synchronisation: a long sleep drifts when the computer is suspended.
const TICK: Duration = Duration::from_secs(20);

#[derive(Clone)]
pub struct SyncRunner {
    announcer: Arc<Announcer>,
    coordinator: Arc<SyncCoordinator>,
}

/// Tells the UI and the user which profile something happened to.
struct Announcer {
    app: AppHandle,
    profiles: Arc<Profiles>,
}

impl SyncRunner {
    pub async fn new(app: AppHandle, profiles: Arc<Profiles>, clock: Arc<dyn Clock>) -> Self {
        let announcer = Arc::new(Announcer {
            app,
            profiles: Arc::clone(&profiles),
        });
        let coordinator = SyncCoordinator::new(profiles, clock, announcer.clone()).await;
        Self {
            announcer,
            coordinator: Arc::new(coordinator),
        }
    }

    pub fn status(&self, member_id: u32) -> SyncStatus {
        self.coordinator.status(member_id)
    }

    pub async fn find_account(&self, query: &str) -> CoreResult<Account> {
        self.coordinator.find_account(query).await
    }

    pub async fn add(&self, member_id: u32) -> CoreResult<()> {
        self.coordinator.add(member_id).await
    }

    pub async fn preview_video(&self, member_id: u32, link: &str) -> CoreResult<VideoPreview> {
        self.coordinator.preview_video(member_id, link).await
    }

    pub async fn run(&self, member_id: u32) -> CoreResult<SyncReport> {
        let report = self.coordinator.sync(member_id).await?;
        self.complete_history();
        Ok(report)
    }

    /// Synchronises without waiting for the outcome, which is published.
    pub fn start(&self, member_id: u32) {
        let runner = self.clone();
        tauri::async_runtime::spawn(async move { runner.run(member_id).await });
    }

    pub async fn run_all(&self) {
        if self.coordinator.sync_all().await {
            self.complete_history();
        }
    }

    pub fn forget(&self, member_id: u32) {
        self.coordinator.forget(member_id);
    }

    pub fn reschedule(&self) {
        self.coordinator.reschedule();
    }

    pub fn notify_data_changed(&self, member_id: u32) {
        self.announcer.data_changed(member_id);
    }

    pub fn start_scheduler(&self) {
        let runner = self.clone();
        tauri::async_runtime::spawn(async move {
            let mut ticks = ticks();
            loop {
                ticks.tick().await;
                if runner.coordinator.sync_due().await {
                    runner.complete_history();
                }
            }
        });
        // Apart: when the network is down, a round of synchronisations lasts for minutes.
        let announcer = Arc::clone(&self.announcer);
        tauri::async_runtime::spawn(async move {
            let mut ticks = ticks();
            loop {
                ticks.tick().await;
                announcer.show_digests().await;
            }
        });
    }

    /// In its own task: the synchronisation is over for the user, and the next one does not wait
    /// for older statistics.
    fn complete_history(&self) {
        let coordinator = Arc::clone(&self.coordinator);
        tauri::async_runtime::spawn(async move { coordinator.complete_history().await });
    }
}

fn ticks() -> Interval {
    let mut ticks = tokio::time::interval(TICK);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    ticks
}

impl Announcer {
    async fn show_digests(&self) {
        let digests = self.profiles.take_due_digests().await;
        if !digests.is_empty() {
            let followed = self.profiles.list().len();
            notifications::show_digests(&self.app, &self.profiles.settings(), &digests, followed);
        }
    }

    fn emit<T: serde::Serialize + Clone>(&self, event: &str, payload: T) {
        if let Err(error) = self.app.emit(event, payload) {
            log::warn!("could not emit '{event}': {error}");
        }
    }
}

impl SyncObserver for Announcer {
    fn status_changed(&self, member_id: u32, status: SyncStatus) {
        self.emit(STATUS_CHANGED, SyncStatusChanged { member_id, status });
    }

    fn data_changed(&self, member_id: u32) {
        self.emit(DATA_CHANGED, DataChanged { member_id });
    }

    fn found(&self, member_id: u32, notices: &[Notice]) {
        let profile = self.profiles.distinctive_name(member_id);
        let settings = self.profiles.settings();
        notifications::show_notices(&self.app, &settings, profile.as_deref(), notices);
    }
}
