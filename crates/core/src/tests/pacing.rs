//! How often Nexus Mods is asked, when several things want to at the same time.

use std::sync::Arc;

use super::profile_support::{Installation, NOW, Running, Told};
use super::support::{AUTHOR, Gate, OTHER_AUTHOR, at};
use crate::error::CoreError;

const LIMITED: fn() -> CoreError = || CoreError::RateLimited {
    retry_after_secs: Some(3_600),
};

async fn authors(count: u32) -> (Installation, Running) {
    let installation = Installation::new(NOW);
    let profiles = installation.with_authors(count).await;
    let running = Running::start(&installation, profiles).await;
    (installation, running)
}

fn gate() -> Arc<Gate> {
    Arc::new(Gate::default())
}

/// Fails rather than waits for ever when more is asked than expected.
async fn within<T>(work: impl Future<Output = T>) -> T {
    let patience = std::time::Duration::from_secs(10);
    tokio::time::timeout(patience, work).await.unwrap()
}

fn synchronised(installation: &Installation) -> Vec<u32> {
    std::mem::take(&mut installation.api.remote().mods_requests)
}

fn long_history(installation: &Installation, uid: &str) {
    for member in 1..=600 {
        let mut remote = installation.api.remote();
        remote.endorse(uid, member, "2024-01-01T00:00:00Z");
    }
}

#[tokio::test]
async fn a_success_does_not_shorten_the_wait_asked_by_the_server() {
    let (installation, running) = authors(3).await;
    installation.api.remote().mods_errors.insert(1, LIMITED);
    running.coordinator.sync_due().await;
    installation.clock.set("2026-03-10T12:01:00Z");
    running.coordinator.sync(3).await.unwrap();
    synchronised(&installation);

    for now in ["2026-03-10T12:01:20Z", "2026-03-10T12:59:59Z"] {
        installation.clock.set(now);
        running.coordinator.sync_due().await;
        assert!(synchronised(&installation).is_empty(), "{now}");
    }
    installation.api.remote().mods_errors.clear();
    installation.clock.set("2026-03-10T13:00:00Z");
    running.coordinator.sync_due().await;
    assert_eq!(synchronised(&installation), [2, 1, 3]);
}

#[tokio::test]
async fn a_success_in_flight_does_not_either() {
    let (installation, running) = authors(3).await;
    long_history(&installation, "m1");
    running.coordinator.sync(1).await.unwrap();
    synchronised(&installation);
    let gate = gate();
    *installation.api.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let coordinator = Arc::clone(&running.coordinator);
    let scheduler = tokio::spawn(async move { coordinator.sync_due().await });
    gate.entered.notified().await;
    installation.api.remote().history_error = Some(LIMITED);
    running.coordinator.complete_history().await;

    *installation.api.gate.lock().unwrap() = None;
    gate.leave.notify_one();
    scheduler.await.unwrap();
    assert_eq!(synchronised(&installation), [2], "the third one waits");
    let next = running.coordinator.status(1).next_sync_at;
    assert_eq!(next, Some(at("2026-03-10T13:00:00Z")));
}

#[tokio::test]
async fn refreshing_everything_again_while_it_runs_does_nothing_more() {
    let (installation, running) = authors(4).await;
    let gate = gate();
    *installation.api.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let coordinator = Arc::clone(&running.coordinator);
    let first = tokio::spawn(async move { coordinator.sync_all().await });
    gate.entered.notified().await;
    for _ in 0..4 {
        assert!(!within(running.coordinator.sync_all()).await);
    }
    *installation.api.gate.lock().unwrap() = None;
    gate.leave.notify_one();
    assert!(first.await.unwrap());
    assert_eq!(synchronised(&installation), [1, 2, 3, 4]);

    running.coordinator.sync_all().await;
    assert_eq!(
        synchronised(&installation),
        [1, 2, 3, 4],
        "asked afterwards"
    );
}

#[tokio::test]
async fn refreshing_everything_leaves_out_what_was_just_read() {
    let (installation, running) = authors(4).await;
    let gate = gate();
    *installation.api.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let coordinator = Arc::clone(&running.coordinator);
    let scheduler = tokio::spawn(async move { coordinator.sync_due().await });
    gate.entered.notified().await;
    let coordinator = Arc::clone(&running.coordinator);
    let refresh = tokio::spawn(async move { coordinator.sync_all().await });
    tokio::task::yield_now().await;
    *installation.api.gate.lock().unwrap() = None;
    gate.leave.notify_one();
    scheduler.await.unwrap();
    refresh.await.unwrap();
    let mut asked = synchronised(&installation);
    asked.sort_unstable();
    assert_eq!(asked, [1, 2, 3, 4]);
}

/// Older statistics are being read meanwhile: they take whatever the allowance gives.
#[tokio::test]
async fn refreshing_everything_renews_the_allowance_once() {
    let (installation, running) = authors(5).await;
    for id in 1..=5 {
        long_history(&installation, &format!("m{id}"));
    }
    running.coordinator.sync_due().await;
    let requests = || {
        let remote = installation.api.remote();
        remote.endorser_requests.len() + remote.monthly_requests.len()
    };
    installation.api.remote().endorser_requests.clear();
    installation.api.remote().monthly_requests.clear();
    let (history, mods) = (gate(), gate());
    *installation.api.history_gate.lock().unwrap() = Some(Arc::clone(&history));
    *installation.api.gate.lock().unwrap() = Some(Arc::clone(&mods));
    let coordinator = Arc::clone(&running.coordinator);
    let past = tokio::spawn(async move { coordinator.complete_history().await });
    let coordinator = Arc::clone(&running.coordinator);
    let click = tokio::spawn(async move { coordinator.sync_all().await });
    for _ in 0..5 {
        mods.entered.notified().await;
        for _ in 0..8 {
            let wait = std::time::Duration::from_millis(100);
            let entered = tokio::time::timeout(wait, history.entered.notified()).await;
            if entered.is_err() {
                break;
            }
            history.leave.notify_one();
        }
        mods.leave.notify_one();
    }
    click.await.unwrap();
    *installation.api.history_gate.lock().unwrap() = None;
    history.leave.notify_one();
    past.await.unwrap();
    running.coordinator.complete_history().await;
    assert!(requests() <= 40, "{} requests", requests());
}

/// The clock moves on while the network times out: the first ones are due again before the last.
#[tokio::test]
async fn each_profile_is_attempted_once_per_call() {
    let (installation, running) = authors(3).await;
    let gate = gate();
    *installation.api.gate.lock().unwrap() = Some(Arc::clone(&gate));
    installation.api.remote().mods_error = Some(|| CoreError::Network("timeout".to_owned()));
    let coordinator = Arc::clone(&running.coordinator);
    let round = tokio::spawn(async move { coordinator.sync_due().await });
    for now in ["12:05", "12:10", "12:15"] {
        gate.entered.notified().await;
        installation.clock.set(&format!("2026-03-10T{now}:00Z"));
        gate.leave.notify_one();
    }
    within(round).await.unwrap();
    assert_eq!(synchronised(&installation), [1, 2, 3]);
}

#[tokio::test]
async fn digests_do_not_wait_for_a_synchronisation() {
    let installation = Installation::new("2026-03-10T19:59:00Z");
    let profiles = installation.with_two_profiles().await;
    let running = Running::start(&installation, profiles).await;
    running.coordinator.sync_due().await;
    installation.clock.set("2026-03-10T20:30:00Z");
    let gate = gate();
    *installation.api.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let coordinator = Arc::clone(&running.coordinator);
    let round = tokio::spawn(async move { coordinator.sync_due().await });
    gate.entered.notified().await;
    assert_eq!(running.profiles.take_due_digests().await.len(), 2);
    *installation.api.gate.lock().unwrap() = None;
    gate.leave.notify_one();
    round.await.unwrap();
}

#[tokio::test]
async fn a_limit_met_while_looking_for_an_account_counts_for_everyone() {
    for is_added in [true, false] {
        let (installation, running) = authors(2).await;
        installation.api.remote().accounts_error = Some(LIMITED);
        let refused = if is_added {
            running.coordinator.add(77).await
        } else {
            running.coordinator.find_account("Nobody").await.map(drop)
        };
        assert!(matches!(refused, Err(CoreError::RateLimited { .. })));
        running.coordinator.sync_due().await;
        assert!(synchronised(&installation).is_empty());
        installation.api.remote().accounts_error = None;
        installation.clock.set("2026-03-10T13:00:00Z");
        running.coordinator.sync_due().await;
        assert_eq!(synchronised(&installation), [1, 2]);
    }
}

#[tokio::test]
async fn what_was_found_is_told_even_when_the_list_cannot_be_written() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    let running = Running::start(&installation, profiles).await;
    running.coordinator.sync_due().await;
    running.witness.take();
    installation.clock.set("2026-03-10T12:30:00Z");
    {
        let mut remote = installation.api.remote();
        remote.endorse("a", 9, "2026-03-10T12:20:00Z");
        remote.accounts.get_mut(&AUTHOR).unwrap().kudos += 1;
    }
    let holder = rusqlite::Connection::open(installation.files().application()).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    running.coordinator.sync(AUTHOR).await.unwrap();
    assert!(running.witness.take().contains(&Told::Found(AUTHOR, 1)));
    let kudos = || running.profiles.list()[0].account.kudos;
    assert_eq!(kudos(), 0);

    holder.execute_batch("ROLLBACK").unwrap();
    running.coordinator.sync(AUTHOR).await.unwrap();
    assert_eq!(kudos(), 1, "left for the next synchronisation");
    assert_eq!(running.coordinator.status(OTHER_AUTHOR).last_error, None);
}
