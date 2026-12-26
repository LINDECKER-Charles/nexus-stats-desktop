//! Everything at once, in an order that changes every time.

use std::sync::Arc;
use std::time::Duration;

use rusqlite::Connection;

use super::profile_support::{Installation, NOW, Running, active};
use super::support::account;
use crate::error::CoreError;

const ACCOUNTS: u32 = 12;

fn next(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

async fn act(running: &Running, kind: u32, id: u32) {
    let Running {
        profiles,
        coordinator,
        ..
    } = running;
    match kind {
        0 | 1 => {
            if coordinator.add(id).await.is_ok() {
                drop(coordinator.sync(id).await);
            }
        }
        2 => {
            if profiles.remove(id).await.is_ok() {
                coordinator.forget(id);
            }
        }
        3 => drop(profiles.activate(id).await),
        4 => drop(coordinator.sync_all().await),
        5 => drop(coordinator.sync_due().await),
        6 => coordinator.complete_history().await,
        7 => drop(profiles.take_due_digests().await),
        _ => {
            let mods = match profiles.service(id).await {
                Ok(service) => service.mods().await,
                Err(error) => Err(error),
            };
            match mods {
                Ok(mods) => assert!(mods.iter().all(|it| it.reference.uid == format!("m{id}"))),
                Err(CoreError::NotTracking) => {}
                Err(error) => panic!("{error}"),
            }
        }
    }
}

fn with_remote_accounts() -> Installation {
    let installation = Installation::new(NOW);
    for id in 1..=ACCOUNTS {
        let mut remote = installation.api.remote();
        let author = account(id, &format!("Author {id}"));
        remote.accounts.insert(id, author);
        remote.add_mod_of(id, &format!("m{id}"), 10);
        remote.endorse(&format!("m{id}"), 1, "2024-01-01T00:00:00Z");
    }
    installation
}

fn owner_of(installation: &Installation, id: u32) -> u32 {
    let conn = Connection::open(installation.files().profile(id)).unwrap();
    conn.query_row("SELECT member_id FROM account", [], |row| row.get(0))
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn the_list_the_files_and_the_schedule_stay_consistent() {
    let installation = with_remote_accounts();
    let running = Arc::new(Running::start(&installation, installation.open()).await);
    let workers: Vec<_> = (1..=16)
        .map(|worker| {
            let running = Arc::clone(&running);
            tokio::spawn(async move {
                let mut seed = 7919 * worker;
                for _ in 0..40 {
                    let id = next(&mut seed) % ACCOUNTS + 1;
                    act(&running, next(&mut seed) % 9, id).await;
                }
            })
        })
        .collect();
    for worker in workers {
        let ended = tokio::time::timeout(Duration::from_secs(120), worker).await;
        ended.expect("deadlock").unwrap();
    }

    let members = running.profiles.members();
    let shown = active(&running.profiles);
    assert!(members.len() <= 10);
    assert_eq!(shown.is_some(), !members.is_empty());
    let is_running = |id: &u32| running.coordinator.status(*id).running;
    assert!(!members.iter().any(is_running));
    drop(running);

    let reopened = installation.open();
    assert_eq!(reopened.members(), members);
    assert_eq!(active(&reopened), shown);
    drop(reopened);
    for id in &members {
        assert_eq!(owner_of(&installation, *id), *id);
    }
    assert_eq!(
        installation.files().stored_profiles().unwrap().len(),
        members.len()
    );
}
