//! Decides which channel is read, and when. Apart from the synchronisations: a platform that fails
//! neither delays them nor shows in their status, and the other way round.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::Timestamp;
use tokio::sync::Mutex as AsyncMutex;

use super::SyncObserver;
use super::schedule::Schedule;
use crate::clock::Clock;
use crate::domain::{Channel, Platform};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteChannel};
use crate::profiles::Profiles;
use crate::secrets::Secret;
use crate::videos::ReadingOutcome;

/// Reads the videos of the profiles, one channel at a time.
pub struct VideoCoordinator {
    profiles: Arc<Profiles>,
    connections: Arc<dyn Connections>,
    clock: Arc<dyn Clock>,
    observer: Arc<dyn SyncObserver>,
    /// Held for the whole duration of a reading.
    running: AsyncMutex<()>,
    /// By channel: one that is told to wait for hours does not hold the others back.
    channels: Mutex<HashMap<(u32, Platform), Progress>>,
}

#[derive(Default)]
struct Progress {
    schedule: Schedule,
    last_success_at: Option<Timestamp>,
}

impl VideoCoordinator {
    pub fn new(
        profiles: Arc<Profiles>,
        connections: Arc<dyn Connections>,
        clock: Arc<dyn Clock>,
        observer: Arc<dyn SyncObserver>,
    ) -> Self {
        Self {
            profiles,
            connections,
            clock,
            observer,
            running: AsyncMutex::default(),
            channels: Mutex::default(),
        }
    }

    /// Reads every channel that is due, once each. Stops as soon as the user asks for a reading:
    /// what remains is due at the next call.
    pub async fn read_due(&self) {
        for member_id in self.profiles.members() {
            // Out of reach, or removed meanwhile: the synchronisation of the profile already says so.
            let platforms = self.platforms_of(member_id).await.unwrap_or_default();
            for platform in platforms {
                let Ok(_running) = self.running.try_lock() else {
                    return;
                };
                if self.is_due(member_id, platform) {
                    // A failure is already logged, and kept on the channel.
                    drop(self.run(member_id, platform).await);
                }
            }
        }
    }

    /// Reads every channel of a profile at the request of the user. Fails with the first failure,
    /// once all of them were tried.
    pub async fn read(&self, member_id: u32) -> CoreResult<()> {
        let mut outcome = Ok(());
        for platform in self.platforms_of(member_id).await? {
            outcome = outcome.and(self.read_channel(member_id, platform).await);
        }
        outcome
    }

    /// Reads the videos that another program just followed. A channel that keeps failing is left
    /// alone until its next reading: each change would ask it again.
    pub async fn read_followed(&self, member_id: u32) {
        // Then looked at: the reading that ends may have brought what was missing.
        let _running = self.running.lock().await;
        if !self.awaits_figures(member_id).await.unwrap_or_default() {
            return;
        }
        for platform in self.platforms_of(member_id).await.unwrap_or_default() {
            if !self.is_backing_off(member_id, platform) {
                // A failure is already logged, and kept on the channel.
                drop(self.run(member_id, platform).await);
            }
        }
    }

    /// Reads one channel now, whenever it is due.
    pub async fn read_channel(&self, member_id: u32, platform: Platform) -> CoreResult<()> {
        let _running = self.running.lock().await;
        self.run(member_id, platform).await
    }

    /// Reads the channel of an access that was just kept. The access stays when that reading fails:
    /// the channel says why.
    pub async fn connect(
        &self,
        member_id: u32,
        platform: Platform,
        remote: &RemoteChannel,
    ) -> CoreResult<Channel> {
        if let Err(error) = self.record(member_id, platform, remote).await {
            // The profile may have been removed meanwhile: nothing else would forget its access.
            self.forget_access(member_id, platform).await;
            self.forget_unused_client(platform).await;
            return Err(error);
        }
        // A failure is already logged, and kept on the channel.
        drop(self.read_channel(member_id, platform).await);
        let service = self.profiles.service(member_id).await?;
        service.channel(platform).await
    }

    /// Erases nothing when the access cannot be forgotten: the user has to be able to try again.
    pub async fn disconnect(&self, member_id: u32, platform: Platform) -> CoreResult<()> {
        let service = self.profiles.service(member_id).await?;
        let access = self.connections.forget(member_id, platform).await?;
        let erased = service.forget_channel(platform).await;
        self.channels().remove(&(member_id, platform));
        self.forget_unused_client(platform).await;
        self.observer.data_changed(member_id);
        self.withdraw(access.map(|access| (platform, access))).await;
        erased
    }

    async fn record(
        &self,
        member_id: u32,
        platform: Platform,
        remote: &RemoteChannel,
    ) -> CoreResult<()> {
        let service = self.profiles.service(member_id).await?;
        service.replace_channel(platform, remote).await
    }

    /// Applies a new interval without waiting for the next reading.
    pub fn reschedule(&self) {
        let (now, interval) = (self.clock.now(), self.interval());
        for progress in self.channels().values_mut() {
            let last = progress.last_success_at;
            progress.schedule.set_interval(now, last, interval);
        }
    }

    /// Forgets the accesses of a profile that is about to be removed: once it is gone, nothing
    /// tells that they are still there. Fails when one that it uses cannot be forgotten. They are
    /// handed over for `withdraw`.
    pub async fn forget(&self, member_id: u32) -> CoreResult<Vec<(Platform, Secret)>> {
        // A profile that is out of reach has to be removable all the same.
        let used = self.platforms_of(member_id).await.unwrap_or_default();
        let mut accesses = Vec::new();
        for platform in used {
            let access = self.connections.forget(member_id, platform).await?;
            accesses.extend(access.map(|access| (platform, access)));
        }
        Ok(accesses)
    }

    /// To be called last: a platform may be slow to answer.
    pub async fn withdraw(&self, accesses: impl IntoIterator<Item = (Platform, Secret)>) {
        for (platform, access) in accesses {
            self.connections.withdraw(platform, access).await;
        }
    }

    /// To be called once a profile was removed: a connection may have ended since `forget`.
    pub async fn removed(&self, member_id: u32) {
        self.channels()
            .retain(|(member, _), _| *member != member_id);
        for platform in Platform::ALL {
            self.forget_access(member_id, platform).await;
            self.forget_unused_client(platform).await;
        }
    }

    /// The profiles share the client: it goes with the last channel that is read with it.
    async fn forget_unused_client(&self, platform: Platform) {
        for member_id in self.profiles.members() {
            let used = self.platforms_of(member_id).await;
            // A profile that is out of reach may need it.
            if used.is_ok_and(|used| !used.contains(&platform)) {
                continue;
            }
            return;
        }
        if let Err(error) = self.connections.forget_client(platform).await {
            log::warn!("a client that is no longer used could not be forgotten: {error}");
        }
    }

    async fn forget_access(&self, member_id: u32, platform: Platform) {
        match self.connections.forget(member_id, platform).await {
            Ok(access) => self.withdraw(access.map(|access| (platform, access))).await,
            Err(error) => log::warn!("an access could not be forgotten: {error}"),
        }
    }

    async fn awaits_figures(&self, member_id: u32) -> CoreResult<bool> {
        let service = self.profiles.service(member_id).await?;
        service.awaits_figures().await
    }

    async fn platforms_of(&self, member_id: u32) -> CoreResult<Vec<Platform>> {
        let service = self.profiles.service(member_id).await?;
        service.connected_platforms().await
    }

    fn is_due(&self, member_id: u32, platform: Platform) -> bool {
        self.channels()
            .get(&(member_id, platform))
            .is_none_or(|progress| progress.schedule.is_due(self.clock.now()))
    }

    fn is_backing_off(&self, member_id: u32, platform: Platform) -> bool {
        let now = self.clock.now();
        self.channels()
            .get(&(member_id, platform))
            .is_some_and(|progress| progress.schedule.is_backing_off(now))
    }

    /// `running` is held by the caller.
    async fn run(&self, member_id: u32, platform: Platform) -> CoreResult<()> {
        let outcome = match self.profiles.service(member_id).await {
            Ok(service) => {
                let connections = self.connections.as_ref();
                let unlisted = self.profiles.settings().follow_unlisted_videos;
                service.read_channel(platform, connections, unlisted).await
            }
            Err(error) => Err(error),
        };
        match outcome {
            Ok(outcome) => {
                self.succeeded(member_id, platform, &outcome);
                Ok(())
            }
            // Removed meanwhile.
            Err(CoreError::NotTracking) => Err(CoreError::NotTracking),
            Err(error) => {
                log::warn!("the videos of a channel could not be read: {error}");
                self.failed(member_id, platform, &error);
                // The channel may just have been erased, its access being lost for too long.
                self.forget_unused_client(platform).await;
                Err(error)
            }
        }
    }

    fn succeeded(&self, member_id: u32, platform: Platform, outcome: &ReadingOutcome) {
        let (now, interval) = (self.clock.now(), self.interval());
        let progress = Progress {
            last_success_at: Some(now),
            ..Progress::default()
        };
        self.channels()
            .entry((member_id, platform))
            .insert_entry(progress)
            .get_mut()
            .schedule
            .succeeded(now, interval, outcome.retry_after_secs);
        self.observer.data_changed(member_id);
        if !outcome.notices.is_empty() {
            self.observer.found(member_id, &outcome.notices);
        }
    }

    /// The channel tells the user why.
    fn failed(&self, member_id: u32, platform: Platform, error: &CoreError) {
        let retry_after = match error {
            CoreError::RateLimited { retry_after_secs } => *retry_after_secs,
            _ => None,
        };
        let (now, interval) = (self.clock.now(), self.interval());
        self.channels()
            .entry((member_id, platform))
            .or_default()
            .schedule
            .failed(now, interval, retry_after);
        self.observer.data_changed(member_id);
    }

    fn interval(&self) -> u32 {
        self.profiles.settings().sync_interval_minutes
    }

    fn channels(&self) -> MutexGuard<'_, HashMap<(u32, Platform), Progress>> {
        self.channels.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
