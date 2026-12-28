//! Puts `VideoCoordinator` to work: a timer of its own, and commands of the UI.

use std::sync::Arc;

use nexus_stats_core::VideoCoordinator;
use nexus_stats_core::domain::{Channel, Platform};
use nexus_stats_core::error::CoreResult;
use nexus_stats_core::platforms::RemoteChannel;
use nexus_stats_core::secrets::Secret;

use crate::sync::ticks;

#[derive(Clone)]
pub struct VideoRunner(Arc<VideoCoordinator>);

impl VideoRunner {
    pub fn new(coordinator: VideoCoordinator) -> Self {
        Self(Arc::new(coordinator))
    }

    pub async fn run(&self, member_id: u32) -> CoreResult<()> {
        self.0.read(member_id).await
    }

    /// Reads without waiting for the outcome, which is published.
    pub fn start(&self, member_id: u32) {
        let runner = self.clone();
        tauri::async_runtime::spawn(async move { runner.run(member_id).await });
    }

    /// The same, for what another program just followed.
    pub fn start_followed(&self, member_id: u32) {
        let coordinator = Arc::clone(&self.0);
        tauri::async_runtime::spawn(async move { coordinator.read_followed(member_id).await });
    }

    pub async fn connect(
        &self,
        member_id: u32,
        platform: Platform,
        remote: &RemoteChannel,
    ) -> CoreResult<Channel> {
        self.0.connect(member_id, platform, remote).await
    }

    pub async fn disconnect(&self, member_id: u32, platform: Platform) -> CoreResult<()> {
        self.0.disconnect(member_id, platform).await
    }

    pub async fn forget(&self, member_id: u32) -> CoreResult<Vec<(Platform, Secret)>> {
        self.0.forget(member_id).await
    }

    pub async fn withdraw(&self, accesses: Vec<(Platform, Secret)>) {
        self.0.withdraw(accesses).await;
    }

    pub async fn removed(&self, member_id: u32) {
        self.0.removed(member_id).await;
    }

    pub fn reschedule(&self) {
        self.0.reschedule();
    }

    pub fn start_scheduler(&self, cloud: Arc<crate::cloud::Cloud>) {
        let coordinator = Arc::clone(&self.0);
        tauri::async_runtime::spawn(async move {
            let mut ticks = ticks();
            loop {
                ticks.tick().await;
                if cloud.videos_ready() {
                    coordinator.read_due().await;
                }
            }
        });
    }
}
