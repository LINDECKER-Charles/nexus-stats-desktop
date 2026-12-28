//! The launcher shows unread activity across all profiles, including inactive ones.
//! Notification handles must be closed independently on desktops without launcher badges.

mod counts;

use counts::{Batch, Counts};
use std::sync::Arc;
use std::time::Duration;

use nexus_stats_core::{MAX_PROFILES, Profiles};
use tauri::{AppHandle, Listener, Manager};
use tokio::sync::broadcast::{self, Receiver, error::TryRecvError};

/// A profile for a local change, or all profiles on startup and after replication.
struct Updates(broadcast::Sender<Option<u32>>);

pub fn setup(app: &AppHandle, profiles: Arc<Profiles>) {
    let (updates, receiver) = broadcast::channel(MAX_PROFILES + 1);
    let local = updates.clone();
    app.listen("data-changed", move |event| {
        if let Ok(change) = serde_json::from_str::<Change>(event.payload()) {
            let _ = local.send(Some(change.member_id));
        }
    });
    let remote = updates.clone();
    app.listen("cloud-changed", move |_| {
        let _ = remote.send(None);
    });
    let _ = updates.send(None);
    app.manage(Updates(updates));
    tauri::async_runtime::spawn(run(app.clone(), profiles, receiver));
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Change {
    member_id: u32,
}

pub fn removed(app: &AppHandle, member: u32) {
    #[cfg(target_os = "linux")]
    crate::notifications::dismiss_read(app, member);
    let _ = app.state::<Updates>().inner().0.send(Some(member));
}

/// Collapse bursts of changes. If the bounded queue overflowed, reread all counts once.
fn drain(first: Option<u32>, pending: &mut Receiver<Option<u32>>) -> Batch {
    let mut batch = Batch::default();
    batch.add(first);
    loop {
        match pending.try_recv() {
            Ok(id) => batch.add(id),
            Err(TryRecvError::Lagged(_)) => batch.add(None),
            Err(TryRecvError::Empty | TryRecvError::Closed) => return batch,
        }
    }
}

async fn run(app: AppHandle, profiles: Arc<Profiles>, mut pending: Receiver<Option<u32>>) {
    let mut counts = Counts::default();
    #[cfg(target_os = "linux")]
    let dismiss = |member| crate::notifications::dismiss_read(&app, member);
    #[cfg(not(target_os = "linux"))]
    let dismiss = |_| {};
    loop {
        let first = match pending.recv().await {
            Ok(id) => id,
            Err(broadcast::error::RecvError::Lagged(_)) => None,
            Err(broadcast::error::RecvError::Closed) => break,
        };
        tokio::time::sleep(Duration::from_millis(75)).await;
        let changes = drain(first, &mut pending);
        for id in counts.targets(&profiles.members(), &changes) {
            // A temporarily unavailable database is not an acknowledgement.
            if let Ok(service) = profiles.service(id).await
                && let Ok(unread) = service.unread_activity().await
            {
                counts.record(id, unread, dismiss);
            }
        }
        if let Some(window) = app.get_webview_window("main")
            && window.set_badge_count(counts.badge()).is_err()
        {
            log::debug!("could not update the launcher badge");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_cannot_lose_a_read_event() -> serde_json::Result<()> {
        let (sender, mut pending) = broadcast::channel(1);
        let event: Change = serde_json::from_str(r#"{"memberId":2}"#)?;
        assert!(sender.send(Some(1)).is_ok());
        assert!(sender.send(Some(event.member_id)).is_ok());
        let mut counts = Counts::default();
        counts.record(1, 4, |_| {});
        counts.record(2, 3, |_| {});
        let changes = drain(Some(2), &mut pending);
        assert_eq!(counts.targets(&[1, 2], &changes), [1, 2]);
        Ok(())
    }
}
