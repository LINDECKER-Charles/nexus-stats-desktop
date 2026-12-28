//! Puts `SyncCoordinator` to work: timers, and commands of the UI.

use std::sync::Arc;
use std::time::Duration;

use nexus_stats_core::clock::Clock;
use nexus_stats_core::domain::{Account, SyncReport, SyncStatus};
use nexus_stats_core::error::CoreResult;
use nexus_stats_core::{Profiles, SyncCoordinator};
use tokio::time::{Interval, MissedTickBehavior};

use crate::announcer::Announcer;

/// The schedulers compare wall-clock times at this pace rather than sleeping until the next
/// reading: a long sleep drifts when the computer is suspended.
const TICK: Duration = Duration::from_secs(20);

#[derive(Clone)]
pub struct SyncRunner {
    announcer: Arc<Announcer>,
    coordinator: Arc<SyncCoordinator>,
    cloud: Arc<crate::cloud::Cloud>,
}

impl SyncRunner {
    pub async fn new(
        announcer: Arc<Announcer>,
        profiles: Arc<Profiles>,
        clock: Arc<dyn Clock>,
        cloud: Arc<crate::cloud::Cloud>,
    ) -> Self {
        let coordinator = SyncCoordinator::new(profiles, clock, announcer.clone()).await;
        Self {
            announcer,
            coordinator: Arc::new(coordinator),
            cloud,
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

    pub fn start_scheduler(&self) {
        let runner = self.clone();
        tauri::async_runtime::spawn(async move {
            let mut ticks = ticks();
            loop {
                tokio::select! {
                    _ = ticks.tick() => {},
                    () = runner.cloud.wake.notified() => {},
                }
                if !runner.cloud.standalone() {
                    runner.cloud.tick(&runner.coordinator).await;
                } else if runner.coordinator.sync_due().await {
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

pub fn ticks() -> Interval {
    let mut ticks = tokio::time::interval(TICK);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    ticks
}
