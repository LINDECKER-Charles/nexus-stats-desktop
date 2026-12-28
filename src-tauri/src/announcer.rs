//! Tells the UI and the user which profile something happened to: events and notifications.

use std::sync::Arc;

use nexus_stats_core::domain::{DataChanged, SyncStatus, SyncStatusChanged};
use nexus_stats_core::{Notice, Profiles, SyncObserver};
use tauri::{AppHandle, Emitter};

use crate::notifications;

const STATUS_CHANGED: &str = "sync-status-changed";
const DATA_CHANGED: &str = "data-changed";

pub struct Announcer {
    app: AppHandle,
    profiles: Arc<Profiles>,
}

impl Announcer {
    pub const fn new(app: AppHandle, profiles: Arc<Profiles>) -> Self {
        Self { app, profiles }
    }

    pub async fn show_digests(&self) {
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
        notifications::show_notices(&self.app, &settings, member_id, profile.as_deref(), notices);
    }
}
