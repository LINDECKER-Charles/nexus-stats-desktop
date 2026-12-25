use super::support::{World, at, day};
use crate::domain::DayTotals;
use crate::error::CoreError;

#[tokio::test]
async fn a_new_day_opens_with_the_last_counter_of_the_previous_one() {
    let world = World::tracking("2026-03-09T09:00:00Z", 100).await;
    for (now, downloads) in [
        ("2026-03-09T22:00:00Z", 110),
        ("2026-03-10T08:00:00Z", 115),
        ("2026-03-10T09:00:00Z", 118),
    ] {
        world.api.remote().get("a").downloads = downloads;
        world.sync_at(now).await;
    }

    let today = world.service.dashboard().await.unwrap().today;
    assert_eq!(today.totals.downloads, 8);
    assert_eq!(today.downloads_since, None);
    let previous = DayTotals {
        downloads: 10,
        endorsements: 0,
        active_mods: 1,
    };
    assert_eq!(today.previous_totals, Some(previous.clone()));
    let yesterday = world
        .service
        .daily_summary(day("2026-03-09"))
        .await
        .unwrap();
    assert_eq!(yesterday.totals, previous);
    assert_eq!(yesterday.mods[0].downloads_total, 110);
    assert_eq!(yesterday.previous_totals, None);
    let overview = &world.service.mods().await.unwrap()[0];
    assert_eq!(overview.downloads_today, 8);
    assert_eq!(overview.downloads_last_7_days, 18);
}

#[tokio::test]
async fn after_several_days_off_the_gain_goes_to_the_day_it_came_back() {
    let world = World::tracking("2026-03-05T09:00:00Z", 100).await;
    world.api.remote().get("a").downloads = 170;
    world.api.remote().endorse("a", 1, "2026-03-07T10:00:00Z");
    world.sync_at("2026-03-10T09:00:00Z").await;

    let dashboard = world.service.dashboard().await.unwrap();
    assert_eq!(dashboard.today.totals.downloads, 70);
    assert_eq!(dashboard.today.downloads_since, Some(day("2026-03-05")));
    assert_eq!(dashboard.today.previous_totals, None);
    let downloads: Vec<_> = dashboard.history[24..]
        .iter()
        .map(|point| point.downloads)
        .collect();
    assert_eq!(downloads, [Some(0), None, None, None, None, Some(70)]);
    // Endorsements are dated: they land on their own day.
    assert_eq!(dashboard.today.totals.endorsements, 0);
    assert_eq!(dashboard.history[26].endorsements, Some(1));
    let gap = world
        .service
        .daily_summary(day("2026-03-07"))
        .await
        .unwrap();
    assert!(dashboard.today.observed);
    assert!(!gap.observed);
    assert_eq!(gap.totals.endorsements, 1);
    assert_eq!(gap.mods[0].downloads_total, 100);
}

#[tokio::test]
async fn a_counter_can_go_down() {
    let world = World::tracking("2026-03-10T09:00:00Z", 100).await;
    world.api.remote().get("a").downloads = 80;
    let outcome = world.sync_at("2026-03-10T10:00:00Z").await;
    assert_eq!(outcome.report.downloads_gained, -20);
    assert!(outcome.notices.is_empty());
    let today = world.service.dashboard().await.unwrap().today;
    assert_eq!(today.totals.downloads, -20);
    assert_eq!(today.totals.active_mods, 0);
}

#[tokio::test]
async fn summaries_stay_within_the_observed_days() {
    let world = World::tracking("2026-03-09T09:00:00Z", 100).await;
    world.clock.set("2026-03-10T09:00:00Z");
    for date in ["2026-03-09", "2026-03-10"] {
        let summary = world.service.daily_summary(day(date)).await.unwrap();
        assert_eq!(summary.first_day, day("2026-03-09"));
        assert_eq!(summary.last_day, day("2026-03-10"));
    }
    for date in ["2026-03-08", "2026-03-11"] {
        let result = world.service.daily_summary(day(date)).await;
        assert!(matches!(result, Err(CoreError::InvalidInput(_))), "{date}");
    }
}

#[tokio::test]
async fn puts_the_most_active_mods_first() {
    let world = World::new("2026-03-10T09:00:00Z");
    for (uid, downloads) in [("quiet", 900), ("falling", 800), ("liked", 5), ("busy", 5)] {
        world.api.remote().add_mod(uid, downloads);
    }
    world.track_and_sync().await;
    world.api.remote().get("falling").downloads = 700;
    world.api.remote().get("busy").downloads = 9;
    world
        .api
        .remote()
        .endorse("liked", 1, "2026-03-10T09:30:00Z");
    world.sync_at("2026-03-10T10:00:00Z").await;

    let today = world.service.dashboard().await.unwrap().today;
    let order: Vec<_> = today
        .mods
        .iter()
        .map(|stats| stats.reference.uid.as_str())
        .collect();
    assert_eq!(order, ["busy", "liked", "quiet", "falling"]);
    assert_eq!(today.totals.active_mods, 2);
}

/// Clocks go forward on 2026-03-29 at 01:00 UTC, from UTC+1 to UTC+2: the day lasts 23 hours.
#[tokio::test]
async fn days_follow_daylight_saving_changes() {
    let world = World::in_zone("2026-03-28T22:30:00Z", "CET-1CEST,M3.5.0,M10.5.0/3");
    world.api.remote().add_mod("a", 100);
    world.track_and_sync().await;
    {
        let mut remote = world.api.remote();
        remote.endorse("a", 1, "2026-03-28T22:59:59Z");
        remote.endorse("a", 2, "2026-03-28T23:00:00Z");
        remote.endorse("a", 3, "2026-03-29T21:59:59Z");
        remote.endorse("a", 4, "2026-03-29T22:00:00Z");
        remote.get("a").downloads = 107;
    }
    world.sync_at("2026-03-29T21:59:59Z").await;
    world.api.remote().get("a").downloads = 110;
    world.sync_at("2026-03-29T22:30:00Z").await;

    let history = world.service.dashboard().await.unwrap().history;
    let last: Vec<_> = history[27..]
        .iter()
        .map(|point| (point.day, point.downloads, point.endorsements))
        .collect();
    assert_eq!(
        last,
        [
            (day("2026-03-28"), Some(0), Some(1)),
            (day("2026-03-29"), Some(7), Some(2)),
            (day("2026-03-30"), Some(3), Some(1)),
        ]
    );
}

/// Travelling west brings the previous day back; nothing must be counted twice.
#[tokio::test]
async fn going_back_to_the_previous_day_counts_downloads_once() {
    let world = World::tracking("2026-03-09T12:00:00Z", 100).await;
    for (now, downloads) in [
        ("2026-03-10T00:30:00Z", 110),
        ("2026-03-09T23:30:00Z", 115),
        ("2026-03-10T01:00:00Z", 118),
    ] {
        world.api.remote().get("a").downloads = downloads;
        world.sync_at(now).await;
    }
    let history = world.service.dashboard().await.unwrap().history;
    assert_eq!(history[28].downloads, Some(5));
    assert_eq!(history[29].downloads, Some(13));
}

#[tokio::test]
async fn every_download_of_a_mod_created_today_was_gained_today() {
    let world = World::new("2026-03-09T09:00:00Z");
    world.api.remote().add_mod("old", 500);
    world.api.remote().add_mod("fresh", 12).created_at = at("2026-03-09T07:00:00Z");
    world.track_and_sync().await;
    let today = world.service.dashboard().await.unwrap().today;
    assert_eq!(today.totals.downloads, 12);

    // Created while the app was off, next to one that was only hidden until now.
    world.api.remote().add_mod("released", 30).created_at = at("2026-03-10T20:00:00Z");
    world.api.remote().add_mod("unhidden", 900);
    world.sync_at("2026-03-12T09:00:00Z").await;
    let today = world.service.dashboard().await.unwrap().today;
    assert_eq!(today.totals.downloads, 30);
}
