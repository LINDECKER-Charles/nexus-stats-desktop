//! Shows what an agent changes, as it does: it writes to the databases from another process.

use std::sync::Arc;
use std::time::Duration;

use nexus_stats_core::error::CoreResult;
use nexus_stats_core::{Profiles, SyncObserver};
use tokio::time::MissedTickBehavior;

use crate::announcer::Announcer;
use crate::videos::VideoRunner;

/// Asking `SQLite` whether its file changed reads no table.
const PACE: Duration = Duration::from_secs(2);

pub fn start(profiles: Arc<Profiles>, announcer: Arc<Announcer>, videos: VideoRunner) {
    tauri::async_runtime::spawn(async move {
        let mut ticks = tokio::time::interval(PACE);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            for member_id in profiles.members() {
                // A database that is out of reach is already told by the synchronisation.
                drop(show_changes(&profiles, &announcer, &videos, member_id).await);
            }
        }
    });
}

async fn show_changes(
    profiles: &Profiles,
    announcer: &Announcer,
    videos: &VideoRunner,
    member_id: u32,
) -> CoreResult<()> {
    let service = profiles.service(member_id).await?;
    if service.changed_elsewhere().await? {
        announcer.data_changed(member_id);
        if service.awaits_figures().await? {
            videos.start(member_id);
        }
    }
    Ok(())
}
