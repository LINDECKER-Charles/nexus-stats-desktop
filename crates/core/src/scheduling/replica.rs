use super::SyncCoordinator;
use crate::error::CoreResult;

impl SyncCoordinator {
    /// Publishes an imported profile without contacting Nexus or resetting any rate limit.
    pub async fn refresh_member(&self, member_id: u32) -> CoreResult<()> {
        let _running = self.running.lock().await;
        let last = self
            .profiles
            .service(member_id)
            .await?
            .last_sync_at()
            .await?;
        let interval = self.profiles.settings().sync_interval_minutes;
        self.agenda()
            .refresh(member_id, last, self.clock.now(), interval);
        self.publish(member_id);
        self.observer.data_changed(member_id);
        Ok(())
    }

    /// Runs one automatic collection, respecting both the member's delay and the shared limit.
    /// Returns false while another collection is running or when it is too early.
    pub async fn sync_member_due(&self, member_id: u32) -> CoreResult<bool> {
        let Ok(_running) = self.running.try_lock() else {
            return Ok(false);
        };
        if !self.agenda().member_due(member_id, self.clock.now()) {
            return Ok(false);
        }
        self.run(member_id).await?;
        let interval = self.profiles.settings().sync_interval_minutes;
        self.allowance().renew_if_due(self.clock.now(), interval);
        Ok(true)
    }
}
