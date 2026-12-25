use std::sync::Arc;

use super::support::{AUTHOR, Gate, OTHER_AUTHOR, World, day};
use crate::domain::{ActivityFilter, AlertRuleDraft, AlertTrigger, LanguagePreference, Settings};
use crate::error::CoreError;

const NOW: &str = "2026-03-10T12:00:00Z";

#[tokio::test]
async fn finds_an_account_by_name_or_address() {
    let world = World::new(NOW);
    for query in [
        " some author ",
        "https://www.nexusmods.com/profile/Some%20Author/mods",
        "nexusmods.com/users/101",
    ] {
        let found = world.service.find_account(query).await.unwrap();
        assert_eq!(found.member_id, AUTHOR, "{query}");
    }
    let unknown = world.service.find_account("Nobody").await;
    assert!(matches!(unknown, Err(CoreError::AccountNotFound(_))));
    let invalid = world.service.find_account("  ").await;
    assert!(matches!(invalid, Err(CoreError::InvalidInput(_))));
    assert_eq!(world.service.account().await.unwrap(), None);
}

#[tokio::test]
async fn needs_an_account_for_everything_but_settings() {
    let world = World::new(NOW);
    let service = &world.service;
    let draft = AlertRuleDraft {
        mod_uid: None,
        trigger: AlertTrigger::NewEndorsement,
        enabled: true,
    };
    let errors = [
        service.sync().await.err(),
        service.dashboard().await.err(),
        service.mods().await.err(),
        service.mod_detail("a").await.err(),
        service.daily_summary(day("2026-03-10")).await.err(),
        service.activity(ActivityFilter::All, None).await.err(),
        service.mark_activity_read().await.err(),
        service.alert_rules().await.err(),
        service.save_alert_rule(None, draft).await.err(),
        service.delete_alert_rule(1).await.err(),
    ];
    for (index, error) in errors.into_iter().enumerate() {
        assert!(
            matches!(error, Some(CoreError::NotTracking)),
            "call {index}"
        );
    }
    assert_eq!(service.last_sync_at().await.unwrap(), None);
    assert_eq!(service.take_due_digest().await.unwrap(), None);
    assert_eq!(service.settings().await.unwrap(), Settings::default());
}

#[tokio::test]
async fn is_empty_but_valid_before_the_first_synchronisation() {
    let world = World::new(NOW);
    world.service.track_account(AUTHOR).await.unwrap();

    let dashboard = world.service.dashboard().await.unwrap();
    let today = day("2026-03-10");
    assert_eq!(
        (dashboard.today.first_day, dashboard.today.last_day),
        (today, today)
    );
    assert!(dashboard.today.mods.is_empty());
    assert_eq!(dashboard.history.len(), 30);
    assert!(
        dashboard
            .history
            .iter()
            .all(|point| point.downloads.is_none() && point.endorsements.is_none())
    );
    assert!(world.service.mods().await.unwrap().is_empty());
}

#[tokio::test]
async fn tracking_the_same_account_again_keeps_its_data() {
    let world = World::tracking(NOW, 100).await;
    let rules = world.service.alert_rules().await.unwrap();
    assert_eq!(rules.len(), 3);
    world.service.delete_alert_rule(rules[0].id).await.unwrap();

    world.service.track_account(AUTHOR).await.unwrap();

    assert_eq!(world.service.alert_rules().await.unwrap().len(), 2);
    assert_eq!(world.service.mods().await.unwrap().len(), 1);
    assert!(world.service.last_sync_at().await.unwrap().is_some());
}

#[tokio::test]
async fn tracking_another_account_starts_from_scratch() {
    let world = World::tracking(NOW, 100).await;
    let settings = Settings {
        language: LanguagePreference::Fr,
        ..Settings::default()
    };
    world
        .service
        .update_settings(settings.clone())
        .await
        .unwrap();
    let rules = world.service.alert_rules().await.unwrap();
    world.service.delete_alert_rule(rules[0].id).await.unwrap();

    world.service.track_account(OTHER_AUTHOR).await.unwrap();

    let tracked = world.service.account().await.unwrap().unwrap();
    assert_eq!(tracked.member_id, OTHER_AUTHOR);
    assert!(world.service.mods().await.unwrap().is_empty());
    assert_eq!(world.service.last_sync_at().await.unwrap(), None);
    assert_eq!(world.service.alert_rules().await.unwrap().len(), 3);
    assert_eq!(world.service.settings().await.unwrap(), settings);
}

#[tokio::test]
async fn untracking_erases_everything_but_the_settings() {
    let world = World::tracking(NOW, 100).await;
    world.service.untrack_account().await.unwrap();
    assert_eq!(world.service.account().await.unwrap(), None);
    assert!(matches!(
        world.service.dashboard().await,
        Err(CoreError::NotTracking)
    ));
}

#[tokio::test]
async fn an_unknown_account_does_not_replace_the_current_one() {
    let world = World::tracking(NOW, 100).await;
    let result = world.service.track_account(999).await;
    assert!(matches!(result, Err(CoreError::AccountNotFound(_))));
    assert_eq!(world.service.mods().await.unwrap().len(), 1);
}

#[derive(Debug, Clone, Copy)]
enum Meanwhile {
    Untrack,
    TrackAnother,
    TrackAgain,
}

#[tokio::test]
async fn a_change_of_account_discards_the_synchronisation_in_flight() {
    for meanwhile in [
        Meanwhile::Untrack,
        Meanwhile::TrackAnother,
        Meanwhile::TrackAgain,
    ] {
        let world = World::new(NOW);
        world.api.remote().add_mod("a", 100);
        world.service.track_account(AUTHOR).await.unwrap();
        let gate = Arc::new(Gate::default());
        *world.api.gate.lock().unwrap() = Some(Arc::clone(&gate));
        let service = Arc::clone(&world.service);
        let running = tokio::spawn(async move { service.sync().await });
        gate.entered.notified().await;

        let concurrent = world.service.sync().await;
        assert!(matches!(concurrent, Err(CoreError::SyncInProgress)));
        match meanwhile {
            Meanwhile::Untrack => world.service.untrack_account().await.unwrap(),
            Meanwhile::TrackAnother => {
                world.service.track_account(OTHER_AUTHOR).await.unwrap();
            }
            Meanwhile::TrackAgain => {
                world.service.untrack_account().await.unwrap();
                world.service.track_account(AUTHOR).await.unwrap();
            }
        }
        *world.api.gate.lock().unwrap() = None;

        // The next synchronisation starts at once, without waiting for the former one's requests.
        let next = world.service.sync().await;
        let interrupted = running.await.unwrap();
        assert!(
            matches!(interrupted, Err(CoreError::NotTracking)),
            "{meanwhile:?}"
        );
        match meanwhile {
            Meanwhile::Untrack => assert!(matches!(next, Err(CoreError::NotTracking))),
            Meanwhile::TrackAnother | Meanwhile::TrackAgain => {
                assert!(next.is_ok(), "{meanwhile:?}");
            }
        }
    }
}

/// The transaction checks on its own, for a change that comes too late to interrupt anything.
#[tokio::test]
async fn answers_requested_for_a_former_tracking_are_never_recorded() {
    for tracked_since in [None, Some(AUTHOR), Some(OTHER_AUTHOR)] {
        let world = World::new(NOW);
        world.api.remote().add_mod("a", 100);
        world.service.track_account(AUTHOR).await.unwrap();
        let gate = Arc::new(Gate::default());
        *world.api.gate.lock().unwrap() = Some(Arc::clone(&gate));

        let sync = world.service.uninterruptible_sync();
        let change = async {
            gate.entered.notified().await;
            world.service.untrack_account().await.unwrap();
            if let Some(member_id) = tracked_since {
                world.service.track_account(member_id).await.unwrap();
            }
            gate.leave.notify_one();
        };
        let (outcome, ()) = tokio::join!(sync, change);

        assert!(matches!(outcome, Err(CoreError::NotTracking)));
        assert_eq!(world.service.last_sync_at().await.unwrap(), None);
        if tracked_since.is_some() {
            assert!(world.service.mods().await.unwrap().is_empty());
        }
    }
}
