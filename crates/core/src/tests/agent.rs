//! An agent works on the data from another process, while the application runs.

use std::path::Path;

use rusqlite::Connection;

use super::profile_support::{Installation, NOW};
use super::support::{AUTHOR, OTHER_AUTHOR};
use crate::agent::AgentDesk;
use crate::error::CoreError;

fn desk(installation: &Installation) -> AgentDesk {
    let (api, clock) = (installation.api.clone(), installation.clock.clone());
    AgentDesk::new(installation.path(), api, clock)
}

fn version(database: &Path) -> i64 {
    let conn = Connection::open(database).unwrap();
    conn.pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap()
}

#[tokio::test]
async fn sees_the_profiles_and_the_mods_of_each() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    for member_id in [AUTHOR, OTHER_AUTHOR] {
        profiles.sync(member_id).await.unwrap();
    }
    let desk = desk(&installation);

    let followed = desk.profiles().await.unwrap();
    let ids: Vec<_> = followed.iter().map(|account| account.member_id).collect();
    assert_eq!(ids, [AUTHOR, OTHER_AUTHOR]);

    for (member_id, uid) in [(AUTHOR, "a"), (OTHER_AUTHOR, "b")] {
        let mods = desk.mods(member_id).await.unwrap();
        let uids: Vec<_> = mods.iter().map(|item| item.uid.as_str()).collect();
        assert_eq!(uids, [uid]);
    }
    assert!(matches!(desk.mods(999).await, Err(CoreError::NotTracking)));
}

#[tokio::test]
async fn neither_creates_nor_migrates_anything() {
    let installation = Installation::new(NOW);
    let desk = desk(&installation);
    assert!(desk.profiles().await.is_err());
    assert_eq!(std::fs::read_dir(installation.path()).unwrap().count(), 0);

    drop(installation.with_two_profiles().await);
    let database = installation.files().profile(AUTHOR);
    let conn = Connection::open(&database).unwrap();
    conn.pragma_update(None, "user_version", 3).unwrap();
    drop(conn);
    assert!(matches!(
        desk.mods(AUTHOR).await,
        Err(CoreError::Storage(_))
    ));
    assert_eq!(version(&database), 3);
}

#[tokio::test]
async fn the_application_notices_what_another_process_writes() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    let service = profiles.service(AUTHOR).await.unwrap();
    assert!(!service.changed_elsewhere().await.unwrap());
    service.mark_activity_read().await.unwrap();
    assert!(!service.changed_elsewhere().await.unwrap(), "its own write");

    let conn = Connection::open(installation.files().profile(AUTHOR)).unwrap();
    conn.execute("UPDATE account SET kudos = kudos + 1", [])
        .unwrap();
    assert!(service.changed_elsewhere().await.unwrap());
    assert!(!service.changed_elsewhere().await.unwrap(), "told once");
}
