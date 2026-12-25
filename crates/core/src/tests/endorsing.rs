use super::support::{World, at};
use crate::domain::ActivityFilter;
use crate::sync::Notice;

const FIRST: &str = "2026-03-10T12:00:00Z";

#[tokio::test]
async fn groups_the_new_endorsements_of_a_mod_in_one_notice() {
    let world = World::tracking(FIRST, 1).await;
    world.api.remote().endorse("a", 1, "2026-03-10T12:10:00Z");
    world.api.remote().endorse("a", 2, "2026-03-10T12:20:00Z");
    let outcome = world.sync_at("2026-03-10T13:00:00Z").await;

    let [
        Notice::Endorsements {
            reference,
            member_names,
            total,
        },
    ] = outcome.notices.as_slice()
    else {
        panic!("unexpected notices: {:?}", outcome.notices);
    };
    assert_eq!(reference.uid, "a");
    assert_eq!(member_names, &["Member 2", "Member 1"]);
    assert_eq!(*total, 2);
    assert_eq!(outcome.report.alerts_triggered, 0);

    let again = world.sync_at("2026-03-10T14:00:00Z").await;
    assert!(again.notices.is_empty());
    let detail = world.service.mod_detail("a").await.unwrap();
    assert_eq!(detail.recent_endorsements[0].member_id, 2);
    assert_eq!(detail.overview.endorsements_today, 2);
    assert_eq!(
        detail.overview.last_endorsed_at,
        Some(at("2026-03-10T12:20:00Z"))
    );
}

#[tokio::test]
async fn stays_silent_without_an_enabled_rule() {
    let world = World::tracking(FIRST, 1).await;
    let rules = world.service.alert_rules().await.unwrap();
    world.service.delete_alert_rule(rules[0].id).await.unwrap();
    world.api.remote().endorse("a", 1, "2026-03-10T12:10:00Z");
    let outcome = world.sync_at("2026-03-10T13:00:00Z").await;
    assert_eq!(outcome.report.new_endorsements, 1);
    assert!(outcome.notices.is_empty());
    assert_eq!(world.feed(ActivityFilter::Endorsements).await.len(), 1);
}

#[tokio::test]
async fn fetches_only_when_the_counter_moved() {
    let world = World::new(FIRST);
    world.api.remote().add_mod("a", 1);
    world.api.remote().add_mod("b", 1);
    world.api.remote().endorse("a", 1, "2026-03-09T00:00:00Z");
    world.track_and_sync().await;
    assert_eq!(world.api.remote().endorser_requests, ["a"]);

    world.sync_at("2026-03-10T13:00:00Z").await;
    assert_eq!(world.api.remote().endorser_requests, ["a"]);

    // The counter is ahead of the list: asked once, then left alone.
    world.api.remote().get("a").endorsements = 2;
    world.sync_at("2026-03-10T14:00:00Z").await;
    world.sync_at("2026-03-10T15:00:00Z").await;
    assert_eq!(world.api.remote().endorser_requests, ["a", "a"]);

    // The late endorsement is picked up at the next move of the counter, downwards included.
    world
        .api
        .remote()
        .list_endorser("a", 2, "2026-03-10T14:30:00Z");
    world.api.remote().get("a").endorsements = 1;
    let outcome = world.sync_at("2026-03-10T16:00:00Z").await;
    assert_eq!(outcome.report.new_endorsements, 1);
}

#[tokio::test]
async fn catches_up_after_a_failed_fetch() {
    let world = World::new(FIRST);
    world.api.remote().add_mod("a", 1);
    world.api.remote().add_mod("b", 50);
    world.api.remote().endorse("a", 1, "2026-03-09T00:00:00Z");
    world.api.remote().endorse("b", 1, "2026-03-09T00:00:00Z");
    world.api.remote().endorser_errors.insert("a".to_owned());
    world.track_and_sync().await;
    // The other counters and endorsements are recorded all the same.
    assert_eq!(world.feed(ActivityFilter::Endorsements).await.len(), 1);
    assert_eq!(world.service.mods().await.unwrap().len(), 2);
    let detail = world.service.mod_detail("a").await.unwrap();
    assert!(
        detail
            .history
            .iter()
            .all(|point| point.endorsements.is_none())
    );

    world.api.remote().endorse("a", 2, "2026-03-10T12:30:00Z");
    world.api.remote().endorser_errors.clear();
    let outcome = world.sync_at("2026-03-10T13:00:00Z").await;
    // Only what happened since the account is tracked is news.
    assert_eq!(outcome.report.new_endorsements, 1);
    let feed = world.feed(ActivityFilter::Endorsements).await;
    let read: Vec<bool> = feed.iter().map(|item| item.read).collect();
    assert_eq!(read, [false, true, true]);

    // A failure on a mod already followed is caught up too, with nothing lost.
    world.api.remote().endorse("a", 3, "2026-03-10T13:30:00Z");
    world.api.remote().endorser_errors.insert("a".to_owned());
    let failed = world.sync_at("2026-03-10T14:00:00Z").await;
    assert_eq!(failed.report.new_endorsements, 0);
    world.api.remote().endorser_errors.clear();
    let recovered = world.sync_at("2026-03-10T15:00:00Z").await;
    assert_eq!(recovered.report.new_endorsements, 1);
}

#[tokio::test]
async fn endorsing_again_is_not_a_new_endorsement() {
    let world = World::tracking(FIRST, 1).await;
    world.api.remote().endorse("a", 1, "2026-03-10T12:10:00Z");
    world.sync_at("2026-03-10T13:00:00Z").await;
    world.api.remote().endorsements.clear();
    world.api.remote().get("a").endorsements = 0;
    world.sync_at("2026-03-10T14:00:00Z").await;
    world.api.remote().endorse("a", 1, "2026-03-11T09:00:00Z");
    let outcome = world.sync_at("2026-03-11T10:00:00Z").await;
    assert_eq!(outcome.report.new_endorsements, 0);
    assert_eq!(world.feed(ActivityFilter::Endorsements).await.len(), 1);
}

#[tokio::test]
async fn days_before_the_known_history_are_unknown() {
    let world = World::new(FIRST);
    {
        let mut remote = world.api.remote();
        remote.add_mod("old", 1);
        remote.endorse("old", 1, "2024-01-01T00:00:00Z");
        remote.endorse("old", 2, "2026-03-05T00:00:00Z");
        remote.add_mod("recent", 1);
        remote.endorse("recent", 1, "2026-03-05T00:00:00Z");
    }
    world.track_and_sync().await;

    let old = world.service.mod_detail("old").await.unwrap().history;
    assert_eq!(old[59].endorsements, None);
    assert_eq!(old[60].endorsements, Some(0));
    assert_eq!(old[84].endorsements, Some(1));
    let recent = world.service.mod_detail("recent").await.unwrap().history;
    assert_eq!(recent[0].endorsements, Some(0));

    // The 30 days of the dashboard are covered from the first synchronisation.
    let history = world.service.dashboard().await.unwrap().history;
    assert_eq!(history.len(), 30);
    assert_eq!(history[0].endorsements, Some(0));
    assert_eq!(history[24].endorsements, Some(2));
}
