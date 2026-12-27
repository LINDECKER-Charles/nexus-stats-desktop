use super::support::{World, at, day};
use crate::domain::{ActivityFilter, ActivityKind, ModOverview, MonthPoint, SyncReport};
use crate::error::CoreError;
use crate::sync::SyncOutcome;

const FIRST: &str = "2026-03-10T12:00:00Z";
const LATER: &str = "2026-03-10T13:00:00Z";

#[tokio::test]
async fn the_first_synchronisation_announces_nothing() {
    let world = World::new(FIRST);
    {
        let mut remote = world.api.remote();
        remote.add_mod("a", 5_000);
        remote.endorse("a", 1, "2026-01-01T00:00:00Z");
        remote.endorse("a", 2, "2026-03-09T10:00:00Z");
        remote.endorse("a", 3, "2026-03-10T10:00:00Z");
    }
    world.track(super::support::AUTHOR).await;
    let outcome = world.service.sync().await.unwrap();

    assert_eq!(outcome, SyncOutcome::default());
    let feed = world.feed(ActivityFilter::All).await;
    assert_eq!(
        feed.len(),
        2,
        "endorsements older than 30 days are left out"
    );
    assert!(feed.iter().all(|item| item.read));
    let dashboard = world.service.dashboard().await.unwrap();
    assert_eq!(dashboard.unread_activity, 0);
    assert_eq!(dashboard.totals.downloads, 5_000);
    assert_eq!(dashboard.totals.endorsements, 3);
    assert_eq!(dashboard.totals.unique_downloads, 7);
    assert_eq!(dashboard.today.totals.endorsements, 1);
    assert_eq!(dashboard.today.totals.downloads, 0);
    assert_eq!(world.service.last_sync_at().await.unwrap(), Some(at(FIRST)));
}

#[tokio::test]
async fn reports_what_changed_since_the_previous_one() {
    let world = World::tracking(FIRST, 100).await;
    {
        let mut remote = world.api.remote();
        remote.get("a").downloads = 130;
        remote.get("a").version = "1.1".to_owned();
        remote.get("a").updated_at = at("2026-03-10T12:30:00Z");
        remote.endorse("a", 1, "2026-03-10T12:40:00Z");
        let published = remote.add_mod("b", 4);
        published.created_at = at("2026-03-10T12:45:00Z");
        published.adult_content = true;
    }
    let outcome = world.sync_at(LATER).await;

    // The download milestones are 100 and 250: neither was crossed.
    let expected = SyncReport {
        downloads_gained: 34,
        new_endorsements: 1,
        new_mods: 1,
        ..SyncReport::default()
    };
    assert_eq!(outcome.report, expected);
    let feed = world.feed(ActivityFilter::All).await;
    let kinds: Vec<_> = feed
        .iter()
        .map(|item| {
            let reference = item.subject.as_mod().unwrap();
            (reference.uid.as_str(), &item.kind, item.occurred_at)
        })
        .collect();
    assert!(matches!(
        kinds.as_slice(),
        [
            ("b", ActivityKind::ModPublished, _),
            ("a", ActivityKind::Endorsement { .. }, _),
            ("a", ActivityKind::ModUpdated { .. }, updated),
        ] if *updated == at("2026-03-10T12:30:00Z")
    ));
    assert!(feed.iter().all(|item| !item.read));
    let adult: Vec<bool> = feed
        .iter()
        .map(|item| item.subject.as_mod().unwrap().adult_content)
        .collect();
    assert_eq!(adult, [true, false, false]);
}

#[tokio::test]
async fn a_failed_synchronisation_writes_nothing() {
    let world = World::tracking(FIRST, 100).await;
    {
        let mut remote = world.api.remote();
        remote.get("a").downloads = 500;
        remote.mods_error = Some(|| CoreError::RateLimited {
            retry_after_secs: Some(60),
        });
    }
    world.clock.set(LATER);
    let result = world.service.sync().await;
    assert!(matches!(
        result,
        Err(CoreError::RateLimited {
            retry_after_secs: Some(60)
        })
    ));
    assert_eq!(world.service.mods().await.unwrap()[0].downloads, 100);
    assert_eq!(world.service.last_sync_at().await.unwrap(), Some(at(FIRST)));

    world.api.remote().mods_error = None;
    let outcome = world.sync_at(LATER).await;
    assert_eq!(outcome.report.downloads_gained, 400);
}

#[tokio::test]
async fn refuses_a_list_that_became_empty_while_the_account_has_mods() {
    let world = World::tracking(FIRST, 100).await;
    world.api.remote().mods.clear();
    let result = world.service.sync().await;
    assert!(matches!(result, Err(CoreError::NexusUnavailable(_))));
    assert_eq!(world.service.mods().await.unwrap().len(), 1);
}

#[tokio::test]
async fn keeps_the_monthly_downloads_when_they_cannot_be_refreshed() {
    let month = |month, downloads| MonthPoint {
        year: 2026,
        month,
        downloads,
        unique_downloads: 1,
    };
    let world = World::new(FIRST);
    world.api.remote().monthly = vec![month(2, 10), month(3, 20)];
    world.track_and_sync().await;

    world.api.remote().monthly_error = Some(|| CoreError::Network("timeout".to_owned()));
    world.sync_at(LATER).await;
    let monthly = world.service.dashboard().await.unwrap().monthly;
    assert_eq!(monthly, [month(2, 10), month(3, 20)]);

    world.api.remote().monthly_error = None;
    world.api.remote().monthly = vec![month(3, 25)];
    world.sync_at(LATER).await;
    let monthly = world.service.dashboard().await.unwrap().monthly;
    assert_eq!(monthly, [month(2, 10), month(3, 25)]);
}

fn uids(mods: Vec<ModOverview>) -> Vec<String> {
    mods.into_iter().map(|item| item.reference.uid).collect()
}

#[tokio::test]
async fn a_hidden_mod_is_archived_then_comes_back_quietly() {
    let world = World::tracking("2026-03-08T12:00:00Z", 100).await;
    world.api.remote().add_mod("b", 10);
    world.api.remote().get("a").downloads = 120;
    world.sync_at("2026-03-09T12:00:00Z").await;

    let hidden = world.api.remote().mods.remove(0);
    world.sync_at("2026-03-10T12:00:00Z").await;
    assert_eq!(uids(world.service.mods().await.unwrap()), ["b"]);
    let dashboard = world.service.dashboard().await.unwrap();
    assert_eq!(dashboard.totals.mods, 1);
    assert_eq!(dashboard.today.mods.len(), 1);
    // Its past stays, in the summaries as in the history and on its own page.
    let past = world
        .service
        .daily_summary(day("2026-03-09"))
        .await
        .unwrap();
    assert_eq!(past.totals.downloads, 20);
    assert_eq!(dashboard.history[28].downloads, Some(20));
    let detail = world.service.mod_detail("a").await.unwrap();
    assert_eq!(detail.history[88].downloads, Some(20));

    world.api.remote().mods.push(hidden);
    world.api.remote().get("a").downloads = 123;
    let outcome = world.sync_at("2026-03-12T12:00:00Z").await;
    assert_eq!(outcome.report.new_mods, 0);
    assert_eq!(outcome.report.downloads_gained, 3);
    assert_eq!(uids(world.service.mods().await.unwrap()), ["a", "b"]);
    let published = world.feed(ActivityFilter::Mods).await;
    assert_eq!(published.len(), 1, "only b was ever published");
}

#[tokio::test]
async fn a_refusal_of_the_optional_requests_is_passed_on() {
    let world = World::tracking(FIRST, 100).await;
    let accepted = world.sync_at(LATER).await;
    assert!(!accepted.rate_limited);
    assert_eq!(accepted.retry_after_secs, None);

    world.api.remote().get("a").downloads = 130;
    world.api.remote().monthly_error = Some(|| CoreError::RateLimited {
        retry_after_secs: Some(3_600),
    });
    let outcome = world.sync_at(LATER).await;
    assert_eq!(outcome.report.downloads_gained, 30);
    assert!(outcome.rate_limited);
    assert_eq!(outcome.retry_after_secs, Some(3_600));

    // The server does not always say how long to wait.
    world.api.remote().monthly_error = Some(|| CoreError::RateLimited {
        retry_after_secs: None,
    });
    let outcome = world.sync_at(LATER).await;
    assert!(outcome.rate_limited);
    assert_eq!(outcome.retry_after_secs, None);
}
