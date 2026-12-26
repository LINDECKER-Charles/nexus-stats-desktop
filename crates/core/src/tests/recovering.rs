//! What is recorded cannot be downloaded again: it survives a lost list, a power cut and files that
//! are out of reach for a while.

use std::time::{Duration, Instant};

use rusqlite::Connection;

use super::adopting::{FORMER, installed};
use super::profile_support::{Installation, NOW, Running, active};
use super::support::{AUTHOR, OTHER_AUTHOR};
use crate::error::CoreError;
use crate::profiles::Profiles;

fn readings(installation: &Installation, member_id: u32) -> i64 {
    let conn = Connection::open(installation.files().profile(member_id)).unwrap();
    conn.query_row("SELECT COUNT(*) FROM daily_stats", [], |row| row.get(0))
        .unwrap()
}

async fn names(profiles: &Profiles, member_id: u32) -> Vec<String> {
    let service = profiles.service(member_id).await.unwrap();
    let mods = service.mods().await.unwrap();
    mods.into_iter().map(|item| item.reference.name).collect()
}

#[tokio::test]
async fn a_lost_list_is_found_again_from_the_files() {
    for content in [None, Some(vec![]), Some(vec![7_u8; 8_192])] {
        let installation = installed();
        drop(installation.open());
        let before = readings(&installation, AUTHOR);
        assert!(before > 0);
        let list = installation.files().application();
        match &content {
            Some(content) => std::fs::write(&list, content).unwrap(),
            None => std::fs::remove_file(&list).unwrap(),
        }

        let profiles = installation.open();
        assert_eq!(profiles.members(), [AUTHOR]);
        assert_eq!(active(&profiles), Some(AUTHOR));
        profiles.add(AUTHOR).await.unwrap();
        drop(profiles);
        assert_eq!(readings(&installation, AUTHOR), before);

        // What could not be read is kept under another name.
        let aside = installation.path().join("app.damaged-1.db");
        let damaged = content.filter(|content| !content.is_empty());
        assert_eq!(std::fs::read(aside).ok(), damaged);
    }
}

#[tokio::test]
async fn profiles_found_again_keep_their_order() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    profiles.sync(OTHER_AUTHOR).await.unwrap();
    installation.clock.set("2026-03-10T13:00:00Z");
    profiles.sync(AUTHOR).await.unwrap();
    drop(profiles);
    std::fs::remove_file(installation.files().application()).unwrap();
    let profiles = installation.open();
    assert_eq!(profiles.members(), [OTHER_AUTHOR, AUTHOR]);
    assert_eq!(active(&profiles), Some(OTHER_AUTHOR));
}

/// Out of reach when the application started, so that it is not on the list.
#[tokio::test]
async fn adding_an_account_resumes_the_history_that_is_there() {
    let source = installed();
    drop(source.open());
    let installation = Installation::new(NOW);
    let profiles = installation.open();
    let database = installation.files().profile(AUTHOR);
    std::fs::copy(source.files().profile(AUTHOR), &database).unwrap();
    profiles.add(AUTHOR).await.unwrap();
    assert_eq!(names(&profiles, AUTHOR).await.len(), 2);
    drop(profiles);
    assert_eq!(
        readings(&installation, AUTHOR),
        readings(&source, AUTHOR),
        "history erased"
    );
}

/// The list is flushed to the disk at once, the database of a profile a little later.
#[tokio::test]
async fn a_power_cut_right_after_an_addition_leaves_a_working_profile() {
    let running = Installation::new(NOW);
    let profiles = running.with_two_profiles().await;
    let cut = Installation::new(NOW);
    cut.files();
    cut.api.remote().add_mod_of(AUTHOR, "a", 100);
    for name in ["app.db", "app.db-wal", "profiles/101.db"] {
        std::fs::copy(running.path().join(name), cut.path().join(name)).unwrap();
    }
    drop(profiles);

    let profiles = cut.open();
    let service = profiles.service(AUTHOR).await.unwrap();
    assert_eq!(service.alert_rules().await.unwrap().len(), 3);
    let state = Running::start(&cut, profiles).await;
    assert!(state.coordinator.sync_due().await);
    assert_eq!(state.coordinator.status(AUTHOR).last_error, None);
    assert_eq!(names(&state.profiles, AUTHOR).await, ["Mod a"]);
}

#[tokio::test]
async fn a_profile_out_of_reach_at_the_start_comes_back_by_itself() {
    let installation = Installation::new(NOW);
    drop(installation.with_two_profiles().await);
    let database = installation.files().profile(AUTHOR);
    let away = database.with_extension("away");
    std::fs::rename(&database, &away).unwrap();

    let running = Running::start(&installation, installation.open()).await;
    running.coordinator.sync_due().await;
    let status = running.coordinator.status(AUTHOR);
    assert!(status.last_error.is_some(), "the profile says so");
    assert!(!database.exists(), "never replaced by an empty one");

    std::fs::rename(&away, &database).unwrap();
    installation.clock.set("2026-03-10T12:02:00Z");
    running.coordinator.sync_due().await;
    assert_eq!(running.coordinator.status(AUTHOR).last_error, None);
    assert_eq!(names(&running.profiles, AUTHOR).await, ["Mod a"]);
}

#[tokio::test]
async fn locked_databases_do_not_hold_the_start_back() {
    let installation = Installation::new(NOW);
    drop(installation.with_two_profiles().await);
    let lock = |member_id| {
        let conn = Connection::open(installation.files().profile(member_id)).unwrap();
        conn.pragma_update(None, "locking_mode", "EXCLUSIVE")
            .unwrap();
        conn.execute("UPDATE account SET kudos = 1", []).unwrap();
        conn
    };
    let holders = [AUTHOR, OTHER_AUTHOR].map(lock);

    let started = Instant::now();
    let running = Running::start(&installation, installation.open()).await;
    assert!(started.elapsed() < Duration::from_secs(3));
    let locked = running.profiles.service(AUTHOR).await;
    assert!(matches!(locked.map(drop), Err(CoreError::Storage(_))));

    drop(holders);
    running.profiles.service(AUTHOR).await.unwrap();
}

/// Files of a removed profile that resisted, then an older version started again.
#[tokio::test]
async fn what_had_to_be_erased_does_not_come_back_with_a_former_database() {
    let installation = installed();
    drop(installation.open());
    let database = installation.files().profile(AUTHOR);
    let conn = Connection::open(&database).unwrap();
    conn.execute("UPDATE mods SET name = 'Erased'", []).unwrap();
    drop(conn);
    let profiles = installation.open();
    let obstacle = database.with_extension("db-journal");
    std::fs::create_dir(&obstacle).unwrap();
    profiles.remove(AUTHOR).await.unwrap();
    drop(profiles);
    std::fs::write(installation.files().former(), FORMER).unwrap();

    // Still there: nothing may take its place yet.
    assert!(installation.open().list().is_empty());
    std::fs::remove_dir(&obstacle).unwrap();
    let profiles = installation.open();
    assert_eq!(profiles.members(), [AUTHOR]);
    let found = names(&profiles, AUTHOR).await;
    assert!(!found.contains(&"Erased".to_owned()), "{found:?}");
}
