use super::support::{World, at, day};
use crate::domain::{
    ActivityFilter, ActivityKind, AlertRule, AlertRuleDraft, AlertTrigger, Metric, VideoCounter,
};
use crate::error::CoreError;
use crate::sync::{Notice, SyncOutcome};

const FIRST: &str = "2026-03-10T09:00:00Z";

fn daily(threshold: u64) -> AlertTrigger {
    AlertTrigger::DailyGain {
        metric: Metric::Downloads,
        threshold,
    }
}

fn draft(mod_uid: Option<&str>, trigger: AlertTrigger) -> AlertRuleDraft {
    AlertRuleDraft {
        mod_uid: mod_uid.map(str::to_owned),
        trigger,
        enabled: true,
    }
}

async fn save(world: &World, id: Option<i64>, draft: AlertRuleDraft) -> AlertRule {
    world.service.save_alert_rule(id, draft).await.unwrap()
}

/// Value and start of the period of each alert.
fn alerts(outcome: &SyncOutcome) -> Vec<(u64, Option<String>)> {
    outcome
        .notices
        .iter()
        .filter_map(|notice| match notice {
            Notice::Alert(item) => match &item.kind {
                ActivityKind::AlertTriggered { value, since, .. } => {
                    Some((*value, since.map(|day| day.to_string())))
                }
                _ => None,
            },
            Notice::Endorsements { .. } => None,
        })
        .collect()
}

#[tokio::test]
async fn default_rules_watch_endorsements_milestones_and_videos() {
    let world = World::tracking(FIRST, 95).await;
    let rules = world.service.alert_rules().await.unwrap();
    assert!(
        rules
            .iter()
            .all(|rule| rule.enabled && rule.reference.is_none())
    );
    let triggers: Vec<_> = rules.into_iter().map(|rule| rule.trigger).collect();
    assert_eq!(
        triggers,
        [
            AlertTrigger::NewEndorsement,
            AlertTrigger::Milestone {
                metric: Metric::Downloads
            },
            AlertTrigger::Milestone {
                metric: Metric::Endorsements
            },
            AlertTrigger::VideoActivity {
                counter: VideoCounter::Likes
            },
            AlertTrigger::VideoActivity {
                counter: VideoCounter::Comments
            },
        ]
    );

    world.api.remote().get("a").downloads = 300;
    let outcome = world.sync_at("2026-03-10T10:00:00Z").await;
    assert_eq!(alerts(&outcome), [(250, None)]);
    assert_eq!(outcome.report.alerts_triggered, 1);
    // The notice carries the very item of the feed.
    let feed = world.feed(ActivityFilter::Alerts).await;
    assert_eq!(outcome.notices, [Notice::Alert(feed[0].clone())]);
}

#[tokio::test]
async fn a_mod_seen_for_the_first_time_fires_nothing() {
    let world = World::tracking(FIRST, 1).await;
    world.api.remote().add_mod("b", 5_000);
    let outcome = world.sync_at("2026-03-10T10:00:00Z").await;
    assert_eq!(outcome.report.new_mods, 1);
    assert!(outcome.notices.is_empty());
}

#[tokio::test]
async fn a_mod_released_since_the_last_sync_can_fire_at_once() {
    let world = World::tracking(FIRST, 1).await;
    save(&world, None, draft(None, daily(100))).await;
    world.api.remote().add_mod("b", 600).created_at = at("2026-03-10T12:00:00Z");
    let outcome = world.sync_at("2026-03-10T20:00:00Z").await;
    assert_eq!(alerts(&outcome), [(500, None), (600, None)]);
    assert_eq!(outcome.report.downloads_gained, 600);

    // Released days ago, while the app was off.
    world.api.remote().add_mod("c", 200).created_at = at("2026-03-12T12:00:00Z");
    let outcome = world.sync_at("2026-03-15T20:00:00Z").await;
    assert_eq!(
        alerts(&outcome),
        [(100, None), (200, Some("2026-03-12".to_owned()))]
    );
}

#[tokio::test]
async fn a_daily_gain_fires_once_per_day() {
    let world = World::tracking(FIRST, 100).await;
    save(&world, None, draft(Some("a"), daily(5))).await;
    let mut fired = Vec::new();
    for (now, downloads) in [
        ("2026-03-10T10:00:00Z", 104),
        ("2026-03-10T11:00:00Z", 106),
        ("2026-03-10T12:00:00Z", 120),
        ("2026-03-11T10:00:00Z", 126),
        ("2026-03-14T10:00:00Z", 140),
    ] {
        world.api.remote().get("a").downloads = downloads;
        fired.push(alerts(&world.sync_at(now).await));
    }
    assert_eq!(
        fired,
        [
            vec![],
            vec![(6, None)],
            vec![],
            vec![(6, None)],
            vec![(14, Some(day("2026-03-11").to_string()))],
        ]
    );
}

#[tokio::test]
async fn changing_a_rule_makes_it_start_afresh() {
    let world = World::tracking(FIRST, 100).await;
    let rule = save(&world, None, draft(Some("a"), daily(5))).await;
    world.api.remote().get("a").downloads = 110;
    let fired = world.sync_at("2026-03-10T10:00:00Z").await;
    assert_eq!(alerts(&fired).len(), 1);
    let repeated = world.sync_at("2026-03-10T11:00:00Z").await;
    assert!(alerts(&repeated).is_empty());

    let changed = save(&world, Some(rule.id), draft(None, daily(8))).await;
    assert_eq!((changed.id, changed.reference), (rule.id, None));
    let fired_again = world.sync_at("2026-03-10T12:00:00Z").await;
    assert_eq!(alerts(&fired_again).len(), 1);

    let disabled = AlertRuleDraft {
        enabled: false,
        ..draft(None, daily(8))
    };
    save(&world, Some(rule.id), disabled).await;
    let silent = world.sync_at("2026-03-10T13:00:00Z").await;
    assert!(alerts(&silent).is_empty());
}

#[tokio::test]
async fn turning_a_rule_off_and_on_repeats_nothing() {
    let world = World::tracking(FIRST, 100).await;
    let rule = save(&world, None, draft(Some("a"), daily(5))).await;
    world.api.remote().get("a").downloads = 110;
    world.sync_at("2026-03-10T10:00:00Z").await;
    for enabled in [false, true] {
        let draft = AlertRuleDraft {
            enabled,
            ..draft(Some("a"), daily(5))
        };
        save(&world, Some(rule.id), draft).await;
    }
    let outcome = world.sync_at("2026-03-10T11:00:00Z").await;
    assert!(alerts(&outcome).is_empty());
}

#[tokio::test]
async fn a_day_that_comes_back_repeats_nothing() {
    let world = World::tracking("2026-03-09T12:00:00Z", 100).await;
    save(&world, None, draft(Some("a"), daily(5))).await;
    world.api.remote().get("a").downloads = 110;
    let mut fired = Vec::new();
    for now in [
        "2026-03-09T23:00:00Z",
        "2026-03-10T00:30:00Z",
        "2026-03-09T23:30:00Z",
    ] {
        fired.push(alerts(&world.sync_at(now).await).len());
    }
    assert_eq!(fired, [1, 0, 0]);
}

#[tokio::test]
async fn refuses_rules_that_make_no_sense() {
    let world = World::tracking(FIRST, 100).await;
    let service = &world.service;
    let zero = service.save_alert_rule(None, draft(None, daily(0))).await;
    assert!(matches!(zero, Err(CoreError::InvalidInput(_))));
    let unknown_mod = service
        .save_alert_rule(None, draft(Some("z"), daily(1)))
        .await;
    assert!(matches!(unknown_mod, Err(CoreError::ModNotFound(_))));
    let unknown_rule = service
        .save_alert_rule(Some(99), draft(None, daily(1)))
        .await;
    assert!(matches!(unknown_rule, Err(CoreError::InvalidInput(_))));
    assert_eq!(service.alert_rules().await.unwrap().len(), 5);
}
