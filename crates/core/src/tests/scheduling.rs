//! Several profiles share one synchronisation at a time, one rate limit and one allowance.

use std::sync::Arc;

use super::profile_support::{Installation, NOW, Running, Told};
use super::support::{AUTHOR, Gate, OTHER_AUTHOR, account, at};
use crate::error::{CoreError, ErrorCode};

const LIMITED: fn() -> CoreError = || CoreError::RateLimited {
    retry_after_secs: Some(3_600),
};

async fn two_profiles() -> (Installation, Running) {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    let running = Running::start(&installation, profiles).await;
    (installation, running)
}

/// Accounts synchronised since the last call, in order.
fn synchronised(installation: &Installation) -> Vec<u32> {
    std::mem::take(&mut installation.api.remote().mods_requests)
}

/// Months never end: the history of every profile always has more to give.
fn endless_history(installation: &Installation) {
    let mut remote = installation.api.remote();
    for uid in ["a", "b"] {
        for member in 1..=400 {
            remote.endorse(uid, member, "2024-01-01T00:00:00Z");
        }
    }
}

#[tokio::test]
async fn every_profile_is_read_whichever_is_on_screen() {
    let (installation, running) = two_profiles().await;
    assert!(running.coordinator.sync_due().await);
    assert_eq!(synchronised(&installation), [AUTHOR, OTHER_AUTHOR]);
    assert!(!running.coordinator.sync_due().await, "nothing is due yet");

    installation.clock.set("2026-03-10T12:30:00Z");
    installation
        .api
        .remote()
        .endorse("a", 9, "2026-03-10T12:20:00Z");
    running.witness.take();
    running.coordinator.sync_due().await;
    let told = running.witness.take();
    assert!(told.contains(&Told::Found(AUTHOR, 1)), "{told:?}");
    assert!(told.contains(&Told::Data(AUTHOR)));
    assert!(told.contains(&Told::Data(OTHER_AUTHOR)));
    assert!(
        !told
            .iter()
            .any(|event| matches!(event, Told::Found(OTHER_AUTHOR, _)))
    );
}

#[tokio::test]
async fn a_failure_only_delays_its_own_profile() {
    let (installation, running) = two_profiles().await;
    let down = || CoreError::NexusUnavailable("HTTP 502".to_owned());
    installation.api.remote().mods_errors.insert(AUTHOR, down);
    assert!(running.coordinator.sync_due().await);
    let failed = running.coordinator.status(AUTHOR);
    assert_eq!(failed.last_error.unwrap().code, ErrorCode::NexusUnavailable);
    assert_eq!(failed.next_sync_at, Some(at("2026-03-10T12:02:00Z")));
    let other = running.coordinator.status(OTHER_AUTHOR);
    assert_eq!(other.last_error, None);
    assert_eq!(other.next_sync_at, Some(at("2026-03-10T12:30:00Z")));
}

#[tokio::test]
async fn a_rate_limit_stops_everyone_and_the_next_in_line_goes_first() {
    let (installation, running) = two_profiles().await;
    installation.api.remote().mods_error = Some(LIMITED);
    assert!(!running.coordinator.sync_due().await);
    assert_eq!(synchronised(&installation), [AUTHOR], "the other one waits");
    for member_id in [AUTHOR, OTHER_AUTHOR] {
        running.coordinator.sync_due().await;
        let next = running.coordinator.status(member_id).next_sync_at;
        let known = next.is_none_or(|next| next == at("2026-03-10T13:00:00Z"));
        assert!(known, "{member_id}: {next:?}");
    }
    assert!(synchronised(&installation).is_empty());

    installation.api.remote().mods_error = None;
    installation.clock.set("2026-03-10T12:59:59Z");
    running.coordinator.sync_due().await;
    assert!(synchronised(&installation).is_empty());
    installation.clock.set("2026-03-10T13:00:00Z");
    running.coordinator.sync_due().await;
    assert_eq!(synchronised(&installation), [OTHER_AUTHOR, AUTHOR]);
}

#[tokio::test]
async fn a_limit_met_by_the_history_holds_every_synchronisation_back() {
    let (installation, running) = two_profiles().await;
    endless_history(&installation);
    running.coordinator.sync_due().await;
    installation.api.remote().history_error = Some(LIMITED);
    running.coordinator.complete_history().await;
    let expected = Some(at("2026-03-10T13:00:00Z"));
    for member_id in [AUTHOR, OTHER_AUTHOR] {
        let next = running.coordinator.status(member_id).next_sync_at;
        assert_eq!(next, expected);
    }
    installation.clock.set("2026-03-10T12:45:00Z");
    synchronised(&installation);
    running.coordinator.sync_due().await;
    assert!(synchronised(&installation).is_empty());
}

/// Requests for older statistics since the last call, by mod.
fn history_requests(installation: &Installation) -> [usize; 2] {
    let requests = std::mem::take(&mut installation.api.remote().endorser_requests);
    ["a", "b"].map(|uid| requests.iter().filter(|asked| *asked == uid).count())
}

#[tokio::test]
async fn the_history_of_all_the_profiles_shares_one_allowance() {
    let (installation, running) = two_profiles().await;
    endless_history(&installation);
    // Read on the first page of months, which counts like any other request.
    running.coordinator.sync_due().await;
    history_requests(&installation);
    installation.api.remote().monthly_requests.clear();

    running.coordinator.complete_history().await;
    let months = installation.api.remote().monthly_requests.len();
    let [first, second] = history_requests(&installation);
    assert_eq!(first + second + months, 20);
    assert_eq!(first, second, "split evenly");

    // Nothing more before the next interval, however many times it is asked.
    running.coordinator.complete_history().await;
    installation.clock.set("2026-03-10T12:29:00Z");
    running.coordinator.sync_due().await;
    running.coordinator.complete_history().await;
    assert_eq!(history_requests(&installation), [0, 0]);

    installation.clock.set("2026-03-10T12:30:00Z");
    running.coordinator.sync_due().await;
    history_requests(&installation);
    running.coordinator.complete_history().await;
    assert_eq!(history_requests(&installation).iter().sum::<usize>(), 20);
}

#[tokio::test]
async fn what_a_complete_profile_does_not_use_goes_to_the_others() {
    let (installation, running) = two_profiles().await;
    for member in 1..=400 {
        let mut remote = installation.api.remote();
        remote.endorse("a", member, "2024-01-01T00:00:00Z");
    }
    running.coordinator.sync_due().await;
    installation.api.remote().monthly_requests.clear();
    history_requests(&installation);
    running.coordinator.complete_history().await;
    let months = installation.api.remote().monthly_requests.len();
    let [long, short] = history_requests(&installation);
    assert_eq!((long + months, short), (20, 0));
}

#[tokio::test]
async fn one_synchronisation_at_a_time() {
    let (installation, running) = two_profiles().await;
    let gate = Arc::new(Gate::default());
    *installation.api.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let coordinator = Arc::clone(&running.coordinator);
    let background = tokio::spawn(async move { coordinator.sync_due().await });
    gate.entered.notified().await;

    let again = running.coordinator.sync(AUTHOR).await;
    assert!(matches!(again, Err(CoreError::SyncInProgress)));
    // The one of the profile on screen waits for its turn, and does not fail.
    let coordinator = Arc::clone(&running.coordinator);
    let wanted = tokio::spawn(async move { coordinator.sync(OTHER_AUTHOR).await });
    tokio::task::yield_now().await;
    assert_eq!(installation.api.remote().mods_requests, [AUTHOR]);

    gate.leave.notify_one();
    gate.entered.notified().await;
    assert!(!running.coordinator.status(AUTHOR).running);
    assert!(running.coordinator.status(OTHER_AUTHOR).running);
    gate.leave.notify_one();
    wanted.await.unwrap().unwrap();
    background.await.unwrap();
    assert_eq!(synchronised(&installation), [AUTHOR, OTHER_AUTHOR]);
}

#[tokio::test]
async fn a_new_profile_joins_the_schedule() {
    let (installation, running) = two_profiles().await;
    running.coordinator.sync_due().await;
    let newcomer = account(303, "New Author");
    installation.api.remote().accounts.insert(303, newcomer);
    running.profiles.add(303).await.unwrap();
    installation.clock.set("2026-03-10T12:10:00Z");
    running.coordinator.sync(303).await.unwrap();
    let next = running.coordinator.status(303).next_sync_at;
    assert_eq!(next, Some(at("2026-03-10T12:40:00Z")));

    synchronised(&installation);
    installation.clock.set("2026-03-10T12:40:00Z");
    running.coordinator.sync_due().await;
    assert_eq!(synchronised(&installation), [AUTHOR, OTHER_AUTHOR, 303]);
}

#[tokio::test]
async fn a_new_interval_applies_to_every_profile() {
    let (_installation, running) = two_profiles().await;
    running.coordinator.sync_due().await;
    let mut settings = running.profiles.settings();
    settings.sync_interval_minutes = 60;
    running.profiles.update_settings(settings).await.unwrap();
    running.coordinator.reschedule();
    for member_id in [AUTHOR, OTHER_AUTHOR] {
        let next = running.coordinator.status(member_id).next_sync_at;
        assert_eq!(next, Some(at("2026-03-10T13:00:00Z")));
    }
}
