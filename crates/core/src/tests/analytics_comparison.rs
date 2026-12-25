//! A day in progress is never compared with a whole one.

use super::analytics::{TODAY, analytics, follow, last_days};
use super::support::{World, at, day};
use crate::domain::{AnalyticsPeriod, UnknownReason, UpdateEffect};

/// A hundred downloads and two endorsements a day, late in the evening, until 9 March.
async fn steady() -> World {
    let world = World::tracking("2026-02-18T23:00:00Z", 1_000).await;
    let start = at("2026-02-19T23:00:00Z");
    for index in 0..19_u32 {
        let now = start + jiff::ToSpan::hours(24 * i64::from(index));
        world.api.remote().get("a").downloads += 100;
        for member in [2 * index + 1, 2 * index + 2] {
            let when = (now - jiff::ToSpan::hours(1)).to_string();
            world.api.remote().endorse("a", member, &when);
        }
        world.sync_at(&now.to_string()).await;
    }
    world
}

#[tokio::test]
async fn a_steady_rhythm_shows_no_trend_after_midnight() {
    let world = steady().await;
    world.sync_at("2026-03-10T00:10:00Z").await;
    let summary = analytics(&world, last_days(7)).await.summary;
    for figure in [
        summary.downloads,
        summary.endorsements,
        summary.endorsement_rate,
        summary.downloads_per_day,
        summary.best_day,
    ] {
        assert_eq!(figure.incomparable, None);
        assert_eq!(figure.change, Some(0.0));
    }
    assert_eq!(summary.downloads.value, Some(600.0));
}

#[tokio::test]
async fn today_counts_in_the_total_but_not_in_the_comparison() {
    let world = steady().await;
    world.api.remote().get("a").downloads += 70;
    world.sync_at(TODAY).await;
    let result = analytics(&world, last_days(7)).await;
    let downloads = result.summary.downloads;
    assert_eq!(downloads.value, Some(670.0));
    assert_eq!(downloads.previous, Some(600.0));
    // From the 4th to the 9th, against the six days before.
    assert_eq!(downloads.change, Some(0.0));
    let previous = result.previous_range.unwrap();
    assert_eq!(previous.first, day("2026-02-26"));
    assert_eq!(previous.last, day("2026-03-03"));
}

#[tokio::test]
async fn a_period_that_is_over_is_compared_as_a_whole() {
    let world = steady().await;
    world.sync_at(TODAY).await;
    let past = AnalyticsPeriod::Custom {
        first: day("2026-03-04"),
        last: day("2026-03-08"),
    };
    let result = analytics(&world, past).await;
    assert_eq!(result.previous_range.unwrap().length(), 5);
    assert_eq!(result.summary.downloads.change, Some(0.0));
}

#[tokio::test]
async fn today_alone_has_nothing_to_be_compared_with() {
    let world = World::tracking("2026-03-07T12:00:00Z", 1_000).await;
    follow(&world, "a", &[(8, 100), (9, 100)]).await;
    world.api.remote().get("a").downloads += 5;
    world.sync_at("2026-03-10T01:00:00Z").await;
    let result = analytics(&world, last_days(1)).await;
    assert_eq!(result.summary.downloads.value, Some(5.0));
    assert_eq!(result.summary.downloads.change, None);
    assert_eq!(
        result.summary.downloads.incomparable,
        Some(UnknownReason::NoCompleteDay)
    );
    assert_eq!(
        result.account.kudos.gained.incomparable,
        Some(UnknownReason::NoCompleteDay)
    );
    assert_eq!(result.previous_range, None);
}

/// Followed since 1 March, released and updated at the given instants.
async fn updated(released: &str, updated: &str, last_day: i8) -> World {
    let world = World::tracking("2026-03-01T12:00:00Z", 100).await;
    for date in 2..=last_day {
        let noon = format!("2026-03-{date:02}T12:00:00Z");
        if released <= noon.as_str() && world.api.remote().mods.len() == 1 {
            let mut remote = world.api.remote();
            let new = remote.add_mod("new", 25);
            new.created_at = at(released);
            new.updated_at = new.created_at;
        }
        if updated <= noon.as_str() {
            let mut remote = world.api.remote();
            remote.get("new").version = "1.1".to_owned();
            remote.get("new").updated_at = at(updated);
        }
        follow(&world, "a", &[(date, 1)]).await;
    }
    world
}

async fn effect(world: &World) -> UpdateEffect {
    let updates = analytics(world, last_days(30)).await.updates;
    assert_eq!(updates.len(), 1);
    updates.into_iter().next().unwrap()
}

#[tokio::test]
async fn an_update_without_enough_days_says_which_side_lacks_them() {
    // A fix two days after the release will never have enough days before it.
    let fix = updated("2026-03-04T08:00:00Z", "2026-03-06T08:00:00Z", 20).await;
    let fresh = updated("2026-03-02T08:00:00Z", "2026-03-09T08:00:00Z", 10).await;
    let removed = updated("2026-03-02T08:00:00Z", "2026-03-09T08:00:00Z", 10).await;
    removed.api.remote().mods.pop();
    follow(&removed, "a", &[(11, 1), (20, 1)]).await;
    for (world, expected) in [
        (fix, UnknownReason::TooCloseToRelease),
        (fresh, UnknownReason::TooRecent),
        (removed, UnknownReason::Withdrawn),
    ] {
        let effect = effect(&world).await;
        assert_eq!(effect.days, 0);
        assert_eq!(effect.downloads.unknown, Some(expected));
        assert_eq!(effect.endorsements.unknown, Some(expected));
    }
}

#[tokio::test]
async fn updates_left_out_are_counted() {
    let world = World::tracking("2026-02-10T12:00:00Z", 100).await;
    for index in 0..25 {
        let now = at("2026-02-11T12:00:00Z") + jiff::ToSpan::hours(24 * index);
        world.api.remote().get("a").version = format!("2.{index}");
        world.api.remote().get("a").updated_at = now;
        world.sync_at(&now.to_string()).await;
    }
    let result = analytics(&world, last_days(30)).await;
    assert_eq!(result.updates.len(), 20);
    assert_eq!(result.updates_total, 25);
}
