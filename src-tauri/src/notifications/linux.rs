use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock, Mutex};

use notify_rust::{Notification, NotificationHandle};
use tauri::AppHandle;

type Bucket<T> = Arc<Mutex<Vec<T>>>;
type Registry<T> = BTreeMap<u32, Bucket<T>>;
pub(super) type Ticket = Bucket<NotificationHandle>;
static ALERTS: LazyLock<Mutex<Registry<NotificationHandle>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

pub(super) fn ticket(member: u32) -> Ticket {
    ALERTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .entry(member)
        .or_default()
        .clone()
}

// Removing a bucket invalidates pending requests even if the same profile gets another alert.
fn record<T>(registry: &Mutex<Registry<T>>, ticket: &Bucket<T>, item: T) -> Result<(), T> {
    let current = registry
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !current.values().any(|bucket| Arc::ptr_eq(bucket, ticket)) {
        return Err(item);
    }
    ticket
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(item);
    Ok(())
}

pub(super) fn publish(ticket: &Ticket, notification: &Notification) -> Result<(), ()> {
    if Arc::strong_count(ticket) == 1 {
        return Ok(());
    }
    let handle = notification.show().map_err(|_| ())?;
    if let Err(late) = record(&ALERTS, ticket, handle) {
        late.close();
    }
    Ok(())
}

pub fn dismiss_read(_app: &AppHandle, member: u32) {
    let removed = ALERTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .remove(&member);
    if let Some(bucket) = removed {
        let handles = std::mem::take(
            &mut *bucket
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        tauri::async_runtime::spawn_blocking(move || {
            for handle in handles {
                handle.close();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_late_images_and_preserves_other_members() {
        let first = Bucket::default();
        let second = Bucket::default();
        let registry = Mutex::new(BTreeMap::from([(1, first.clone()), (2, second.clone())]));
        assert!(record(&registry, &first, 1).is_ok());
        registry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(1, Bucket::default());
        assert_eq!(record(&registry, &first, 2), Err(2));
        assert!(record(&registry, &second, 3).is_ok());
    }
}
