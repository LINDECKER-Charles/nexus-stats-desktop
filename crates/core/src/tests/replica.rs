//! Two isolated installations, with no network or access to the user's data.

use serde_json::{Value, json};

use super::profile_support::{Installation, NOW, Running, Told, active};
use super::support::{AUTHOR, OTHER_AUTHOR, at};
use super::video_support::remote_channel;
use crate::domain::{AlertRuleDraft, AlertTrigger, Metric, ModPostsReading, MonthPoint, Platform};
use crate::error::CoreError;
use crate::{MAX_SNAPSHOT_BYTES, Profiles};

const LATER: &str = "2026-03-10T13:00:00Z";

async fn populate(pc: &Installation) -> Profiles {
    {
        let mut nexus = pc.api.remote();
        nexus.add_mod("a", 100);
        nexus.monthly.push(MonthPoint {
            year: 2026,
            month: 3,
            downloads: 50,
            unique_downloads: 20,
        });
    }
    let profiles = pc.open();
    profiles.add(AUTHOR).await.unwrap();
    profiles.sync(AUTHOR).await.unwrap();
    profiles
}

async fn snapshot() -> Vec<u8> {
    let source = Installation::new(NOW);
    let profiles = populate(&source).await;
    let service = profiles.service(AUTHOR).await.unwrap();
    service
        .save_alert_rule(
            None,
            AlertRuleDraft {
                mod_uid: None,
                trigger: AlertTrigger::DailyGain {
                    metric: Metric::Downloads,
                    threshold: 1,
                },
                enabled: true,
            },
        )
        .await
        .unwrap();
    service
        .record_mod_posts(vec![ModPostsReading {
            mod_uid: "a".into(),
            posts: 777,
        }])
        .await
        .unwrap();
    source.clock.set(LATER);
    {
        let mut nexus = source.api.remote();
        nexus.get("a").downloads += 10;
        nexus.get("a").version = "1.1".into();
        nexus.endorse("a", 9, "2026-03-10T12:15:00Z");
        nexus.add_mod("b", 50);
    }
    assert!(profiles.sync(AUTHOR).await.unwrap().report.alerts_triggered > 0);
    profiles.export_nexus(AUTHOR).await.unwrap()
}

#[tokio::test]
async fn offline_round_trip_is_stable_and_only_public_observations_travel() {
    let bytes = snapshot().await;
    let data: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(data["account"]["memberId"], AUTHOR);
    assert_eq!(data["firstSyncAt"], at(NOW).as_second());
    assert_eq!(data["lastSyncAt"], at(LATER).as_second());
    assert_eq!(data["activity"].as_array().unwrap().len(), 3);
    assert_eq!(data["monthlyDownloads"][0]["downloads"], 50);
    assert_eq!(data["endorsements"][0]["memberId"], 9);
    assert!(data["activity"][0].get("read").is_none());
    assert!(!data.to_string().contains("777"));
    let pc = Installation::new(LATER);
    pc.api.remote().accounts.clear();
    let profiles = pc.open();
    profiles.import_nexus(AUTHOR, &bytes).await.unwrap();
    assert_eq!(active(&profiles), Some(AUTHOR));
    assert!(pc.api.remote().mods_requests.is_empty());
    assert_eq!(profiles.export_nexus(AUTHOR).await.unwrap(), bytes);
    drop(profiles);
    let profiles = pc.open();
    profiles.import_nexus(AUTHOR, &bytes).await.unwrap();
    let service = profiles.service(AUTHOR).await.unwrap();
    assert_eq!(service.unread_activity().await.unwrap(), 0);
    assert!(service.dashboard().await.unwrap().today.posts.is_none());
    assert_eq!(profiles.export_nexus(AUTHOR).await.unwrap(), bytes);
}

#[tokio::test]
async fn nexus_status_survives_restart_and_a_newer_unban_replaces_it() {
    use crate::domain::NexusStatus::{Banned, NotBanned};
    let source = Installation::new(NOW);
    source
        .api
        .remote()
        .accounts
        .get_mut(&AUTHOR)
        .unwrap()
        .nexus_status = Some(Banned);
    let primary = populate(&source).await;
    let first = primary.export_nexus(AUTHOR).await.unwrap();
    let mut legacy: Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(
        legacy["account"]
            .as_object_mut()
            .unwrap()
            .remove("nexusStatus"),
        Some(json!("banned"))
    );
    let second = Installation::new(LATER);
    let profiles = second.open();
    profiles
        .import_nexus(AUTHOR, &serde_json::to_vec(&legacy).unwrap())
        .await
        .unwrap();
    assert_eq!(profiles.list()[0].account.nexus_status, None);
    profiles.import_nexus(AUTHOR, &first).await.unwrap();
    assert_eq!(profiles.export_nexus(AUTHOR).await.unwrap(), first);
    drop(profiles);
    let profiles = second.open();
    assert_eq!(profiles.list()[0].account.nexus_status, Some(Banned));
    source
        .api
        .remote()
        .accounts
        .get_mut(&AUTHOR)
        .unwrap()
        .nexus_status = Some(NotBanned);
    source.clock.set(LATER);
    primary.sync(AUTHOR).await.unwrap();
    let later = primary.export_nexus(AUTHOR).await.unwrap();
    profiles.import_nexus(AUTHOR, &later).await.unwrap();
    profiles.import_nexus(AUTHOR, &first).await.unwrap();
    let dashboard = profiles
        .service(AUTHOR)
        .await
        .unwrap()
        .dashboard()
        .await
        .unwrap();
    assert_eq!(dashboard.account.nexus_status, Some(NotBanned));
    assert_eq!(profiles.list()[0].account.nexus_status, Some(NotBanned));
    legacy["account"]["nexusStatus"] = json!("invalid");
    assert!(
        profiles
            .import_nexus(AUTHOR, &serde_json::to_vec(&legacy).unwrap())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn importing_a_paired_profile_does_not_acknowledge_unread_history() {
    let bytes = snapshot().await;
    let pc = Installation::new(LATER);
    let profiles = pc.open();
    profiles
        .import_with_receipts(AUTHOR, &bytes, true)
        .await
        .unwrap();
    let service = profiles.service(AUTHOR).await.unwrap();
    assert_eq!(service.unread_activity().await.unwrap(), 3);
    service.mark_activity_read().await.unwrap();
    profiles
        .import_with_receipts(AUTHOR, &bytes, true)
        .await
        .unwrap();
    assert_eq!(service.unread_activity().await.unwrap(), 0);
}

#[tokio::test]
async fn newer_wins_but_local_preferences_read_flags_and_posts_stay() {
    let pc = Installation::new(NOW);
    let profiles = populate(&pc).await;
    profiles.add(OTHER_AUTHOR).await.unwrap();
    let old = profiles.export_nexus(AUTHOR).await.unwrap();
    let service = profiles.service(AUTHOR).await.unwrap();
    service
        .record_mod_posts(vec![ModPostsReading {
            mod_uid: "a".into(),
            posts: 12,
        }])
        .await
        .unwrap();
    let local_rules = service.alert_rules().await.unwrap();
    let bytes = snapshot().await;
    profiles.import_nexus(AUTHOR, &bytes).await.unwrap();
    assert_eq!(active(&profiles), Some(OTHER_AUTHOR));
    assert_eq!(service.unread_activity().await.unwrap(), 3);
    service.mark_activity_read().await.unwrap();
    profiles.import_nexus(AUTHOR, &old).await.unwrap();
    profiles.import_nexus(AUTHOR, &bytes).await.unwrap();
    assert_eq!(service.unread_activity().await.unwrap(), 0);
    assert_eq!(service.alert_rules().await.unwrap(), local_rules);
    assert_eq!(
        service
            .dashboard()
            .await
            .unwrap()
            .today
            .posts
            .unwrap()
            .total
            .value,
        Some(12)
    );
    assert_eq!(profiles.export_nexus(AUTHOR).await.unwrap(), bytes);
}

#[tokio::test]
async fn older_day_fills_a_gap_without_counting_its_downloads_twice() {
    let pc = Installation::new(NOW);
    let profiles = populate(&pc).await;
    pc.clock.set("2026-03-12T12:00:00Z");
    pc.api.remote().get("a").downloads = 160;
    profiles.sync(AUTHOR).await.unwrap();

    let other = Installation::new("2026-03-11T12:00:00Z");
    let remote = populate(&other).await;
    other.api.remote().get("a").downloads = 130;
    remote.sync(AUTHOR).await.unwrap();
    let middle = remote.export_nexus(AUTHOR).await.unwrap();
    profiles.import_nexus(AUTHOR, &middle).await.unwrap();
    let data: Value =
        serde_json::from_slice(&profiles.export_nexus(AUTHOR).await.unwrap()).unwrap();
    assert_eq!(data["mods"][0]["downloads"], 160);
    assert_eq!(data["dailyStats"][1]["downloadsOpen"], 100);
    assert_eq!(data["dailyStats"][2]["downloadsOpen"], 130);
    assert_eq!(data["dailyStats"][2]["baselineDay"], "2026-03-11");
    assert_eq!(data["accountStats"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn invalid_input_never_creates_a_profile() {
    let pc = Installation::new(LATER);
    let profiles = pc.open();
    let bytes = snapshot().await;
    assert!(profiles.import_nexus(OTHER_AUTHOR, &bytes).await.is_err());
    let data: Value = serde_json::from_slice(&bytes).unwrap();
    for (pointer, value) in [
        ("/version", json!(2)),
        ("/lastSyncAt", json!(0)),
        ("/mods/0/url", json!("file:///local")),
        ("/mods/0/thumbnailUrl", json!("https://example.com/image")),
        ("/mods/0/name", json!("a".repeat(1025))),
        ("/mods/0/downloads", json!(u64::MAX)),
        ("/dailyStats/0/day", json!("2026-02-29")),
        ("/endorsements/0/modUid", json!("missing")),
        ("/monthlyDownloads/0/month", json!(13)),
        ("/activity/0/kind", json!({"type":"alertTriggered"})),
        ("/mods/1", data["mods"][0].clone()),
    ] {
        let mut broken = data.clone();
        *broken.pointer_mut(pointer).unwrap() = value;
        let result = profiles
            .import_nexus(AUTHOR, &serde_json::to_vec(&broken).unwrap())
            .await;
        assert!(
            matches!(result, Err(CoreError::InvalidInput(_))),
            "{pointer}"
        );
    }
    reject_unknown_and_oversized(&profiles, data).await;
    assert!(profiles.list().is_empty());
    assert!(!pc.files().profile(AUTHOR).exists());
}

async fn reject_unknown_and_oversized(profiles: &Profiles, mut extra: Value) {
    extra["account"]["private"] = json!(true);
    assert!(
        profiles
            .import_nexus(AUTHOR, &serde_json::to_vec(&extra).unwrap())
            .await
            .is_err()
    );
    assert!(
        profiles
            .import_nexus(AUTHOR, &vec![0; MAX_SNAPSHOT_BYTES + 1])
            .await
            .is_err()
    );
}

#[tokio::test]
async fn refresh_is_offline_and_a_member_collection_obeys_shared_rate_limits() {
    let pc = Installation::new(LATER);
    let profiles = pc.open();
    profiles.add(OTHER_AUTHOR).await.unwrap();
    let run = Running::start(&pc, profiles).await;
    run.profiles
        .import_nexus(AUTHOR, &snapshot().await)
        .await
        .unwrap();
    assert_eq!(active(&run.profiles), Some(OTHER_AUTHOR));
    let coordinator = run.coordinator;
    coordinator.refresh_member(AUTHOR).await.unwrap();
    assert_eq!(coordinator.status(AUTHOR).last_success_at, Some(at(LATER)));
    assert!(run.witness.take().contains(&Told::Data(AUTHOR)));
    assert!(!coordinator.sync_member_due(AUTHOR).await.unwrap());
    assert!(pc.api.remote().mods_requests.is_empty());
    pc.api.remote().mods_error = Some(|| CoreError::RateLimited {
        retry_after_secs: Some(3600),
    });
    assert!(coordinator.sync_member_due(OTHER_AUTHOR).await.is_err());
    pc.clock.set("2026-03-10T13:30:00Z");
    pc.api.remote().mods_error = None;
    pc.api.remote().add_mod("a", 110);
    coordinator.refresh_member(AUTHOR).await.unwrap();
    assert!(!coordinator.sync_member_due(AUTHOR).await.unwrap());
    pc.clock.set("2026-03-10T14:00:00Z");
    assert!(coordinator.sync_member_due(AUTHOR).await.unwrap());
    assert_eq!(pc.api.remote().mods_requests, [OTHER_AUTHOR, AUTHOR]);
}

#[tokio::test]
async fn an_unsynchronised_profile_is_portable_and_cannot_clear_a_populated_one() {
    let source = Installation::new(NOW);
    let profiles = source.open();
    profiles.add(AUTHOR).await.unwrap();
    let empty = profiles.export_nexus(AUTHOR).await.unwrap();
    let pc = Installation::new(LATER);
    let other = pc.open();
    other.import_nexus(AUTHOR, &empty).await.unwrap();
    assert_eq!(other.export_nexus(AUTHOR).await.unwrap(), empty);
    let full = snapshot().await;
    other.import_nexus(AUTHOR, &full).await.unwrap();
    other.import_nexus(AUTHOR, &empty).await.unwrap();
    assert_eq!(other.export_nexus(AUTHOR).await.unwrap(), full);
}

#[tokio::test]
async fn a_full_roster_refuses_a_new_profile_without_creating_its_file() {
    let pc = Installation::new(LATER);
    let profiles = pc
        .with_authors(u32::try_from(crate::MAX_PROFILES).unwrap())
        .await;
    let result = profiles.import_nexus(AUTHOR, &snapshot().await).await;
    assert!(matches!(result, Err(CoreError::TooManyProfiles(_))));
    assert!(!pc.files().profile(AUTHOR).exists());
}

#[tokio::test]
async fn connecting_a_channel_does_not_change_the_export_and_import_leaves_it_alone() {
    let pc = Installation::new(LATER);
    let profiles = populate(&pc).await;
    let service = profiles.service(AUTHOR).await.unwrap();
    assert!(matches!(
        service.channel_identity(Platform::Youtube).await,
        Err(CoreError::NotConnected)
    ));
    let before = profiles.export_nexus(AUTHOR).await.unwrap();
    service
        .replace_channel(Platform::Youtube, &remote_channel("local-only"))
        .await
        .unwrap();
    let channel = service.channel(Platform::Youtube).await.unwrap();
    assert_eq!(
        service.channel_identity(Platform::Youtube).await.unwrap(),
        "local-only"
    );
    assert_eq!(profiles.export_nexus(AUTHOR).await.unwrap(), before);
    profiles
        .import_nexus(AUTHOR, &snapshot().await)
        .await
        .unwrap();
    assert_eq!(service.channel(Platform::Youtube).await.unwrap(), channel);
}
