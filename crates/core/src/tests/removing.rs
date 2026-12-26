//! A removed profile never comes back, whatever is running and whatever happens to its files.

use std::sync::Arc;

use super::profile_support::{Installation, NOW, Running, active};
use super::support::{AUTHOR, Gate, OTHER_AUTHOR};
use crate::error::CoreError;
use crate::storage::{self, Schema, profiles};

#[tokio::test]
async fn erases_the_files_and_shows_another_profile() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    profiles.remove(OTHER_AUTHOR).await.unwrap();
    assert_eq!(profiles.members(), [AUTHOR]);
    assert_eq!(active(&profiles), Some(AUTHOR));
    let gone = profiles.service(OTHER_AUTHOR).await.map(drop);
    assert!(matches!(gone, Err(CoreError::NotTracking)));
    let again = profiles.remove(OTHER_AUTHOR).await;
    assert!(matches!(again, Err(CoreError::NotTracking)));

    profiles.remove(AUTHOR).await.unwrap();
    assert_eq!(active(&profiles), None);
    drop(profiles);
    assert_eq!(installation.stored(), ["app.db"]);
    assert!(installation.open().list().is_empty());
}

#[tokio::test]
async fn removing_a_profile_that_is_not_shown_changes_nothing_on_screen() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    profiles.remove(AUTHOR).await.unwrap();
    assert_eq!(active(&profiles), Some(OTHER_AUTHOR));
}

#[tokio::test]
async fn a_synchronisation_in_flight_is_interrupted() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    let running = Running::start(&installation, profiles).await;
    let gate = Arc::new(Gate::default());
    *installation.api.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let coordinator = Arc::clone(&running.coordinator);
    let sync = tokio::spawn(async move { coordinator.sync(OTHER_AUTHOR).await });
    gate.entered.notified().await;
    let late = running.profiles.service(OTHER_AUTHOR).await.unwrap();

    // The answer of Nexus Mods never comes: nothing waits for it.
    running.profiles.remove(OTHER_AUTHOR).await.unwrap();
    running.coordinator.forget(OTHER_AUTHOR);
    let interrupted = sync.await.unwrap();
    assert!(matches!(interrupted, Err(CoreError::NotTracking)));
    let stored = installation.stored();
    assert!(
        !stored.iter().any(|path| path.contains("202")),
        "{stored:?}"
    );

    // A command sent just before does not bring the file back.
    assert!(matches!(late.mods().await, Err(CoreError::NotTracking)));
    assert!(matches!(late.sync().await, Err(CoreError::NotTracking)));
    assert!(!installation.files().profile(OTHER_AUTHOR).exists());

    *installation.api.gate.lock().unwrap() = None;
    running.coordinator.sync(AUTHOR).await.unwrap();
}

#[tokio::test]
async fn following_it_again_starts_from_scratch() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    profiles.sync(AUTHOR).await.unwrap();
    let rules = profiles.service(AUTHOR).await.unwrap().alert_rules().await;
    let first = rules.unwrap()[0].id;
    let service = profiles.service(AUTHOR).await.unwrap();
    service.delete_alert_rule(first).await.unwrap();

    profiles.remove(AUTHOR).await.unwrap();
    profiles.add(AUTHOR).await.unwrap();
    let service = profiles.service(AUTHOR).await.unwrap();
    assert!(service.mods().await.unwrap().is_empty());
    assert_eq!(service.alert_rules().await.unwrap().len(), 3);
    assert_eq!(service.last_sync_at().await.unwrap(), None);
    assert_eq!(profiles.members(), [OTHER_AUTHOR, AUTHOR]);
}

/// A folder in the place of a file cannot be deleted as one, on any system.
#[tokio::test]
async fn files_that_resist_are_erased_at_the_next_start() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    let database = installation.files().profile(AUTHOR);
    let obstacle = database.with_extension("db-journal");
    std::fs::create_dir(&obstacle).unwrap();
    profiles.remove(AUTHOR).await.unwrap();
    assert!(database.exists());
    drop(profiles);

    let profiles = installation.open();
    assert_eq!(profiles.members(), [OTHER_AUTHOR], "never comes back");
    assert!(database.exists());
    drop(profiles);

    std::fs::remove_dir(&obstacle).unwrap();
    let profiles = installation.open();
    assert_eq!(profiles.members(), [OTHER_AUTHOR]);
    assert!(!database.exists());
}

/// Windows does not delete a database that another program holds open.
#[cfg(windows)]
#[tokio::test]
async fn a_file_held_by_another_program_does_not_bring_its_content_back() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    profiles.sync(AUTHOR).await.unwrap();
    let database = installation.files().profile(AUTHOR);
    let holder = rusqlite::Connection::open(&database).unwrap();
    let mods = |conn: &rusqlite::Connection| -> i64 {
        conn.query_row("SELECT COUNT(*) FROM mods", [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(mods(&holder), 1);
    profiles.remove(AUTHOR).await.unwrap();
    assert!(database.exists());

    profiles.add(AUTHOR).await.unwrap();
    let service = profiles.service(AUTHOR).await.unwrap();
    assert!(service.mods().await.unwrap().is_empty());
    assert_eq!(mods(&holder), 0);
    drop((holder, service, profiles));

    // Followed again: it is no longer to be erased.
    let profiles = installation.open();
    assert_eq!(profiles.members(), [OTHER_AUTHOR, AUTHOR]);
    assert!(profiles.service(AUTHOR).await.is_ok());
}

#[tokio::test]
async fn an_addition_cut_short_leaves_nothing_behind() {
    let installation = Installation::new(NOW);
    let files = installation.files();
    {
        let app = storage::connect(&files.application(), Schema::Application).unwrap();
        profiles::require_erasure(&app, AUTHOR).unwrap();
        storage::connect(&files.profile(AUTHOR), Schema::Profile).unwrap();
    }
    assert!(installation.open().list().is_empty());
    assert_eq!(installation.stored(), ["app.db"]);
}
