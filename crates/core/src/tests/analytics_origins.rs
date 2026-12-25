//! Mods that were not all read at the same time: each gain keeps the days it covers.

use super::analytics::{analytics, follow, last_days};
use super::support::{World, at, day};
use crate::domain::{Analytics, UnknownReason};

/// Followed since 1 March, 500 a day. Another mod is released in the evening of the 8th, after the
/// last synchronisation of that day.
async fn released_in_the_evening() -> World {
    let world = World::tracking("2026-03-01T12:00:00Z", 1_000).await;
    let steady: Vec<_> = (2..=8).map(|date| (date, 500)).collect();
    follow(&world, "a", &steady).await;
    release(&world, "new", 3, "2026-03-08T20:00:00Z");
    follow(&world, "a", &[(9, 500), (10, 500)]).await;
    world
}

/// Ten downloads a day, next to a mod hidden from the 3rd to the 8th that comes back on the 9th
/// with 3,000 more.
async fn hidden_for_a_week() -> World {
    let world = World::new("2026-02-28T12:00:00Z");
    world.api.remote().add_mod("a", 1_000);
    world.api.remote().add_mod("b", 5_000);
    world.track_and_sync().await;
    follow(&world, "a", &[(1, 10), (2, 10)]).await;
    let mut hidden = world.api.remote().mods.pop().unwrap();
    let steady: Vec<_> = (3..=8).map(|date| (date, 10)).collect();
    follow(&world, "a", &steady).await;
    hidden.downloads += 3_000;
    world.api.remote().mods.push(hidden);
    follow(&world, "a", &[(9, 10), (10, 10)]).await;
    world
}

fn release(world: &World, uid: &str, downloads: u64, when: &str) {
    let mut remote = world.api.remote();
    let released = remote.add_mod(uid, downloads);
    released.created_at = at(when);
    released.updated_at = released.created_at;
}

/// What the bars show adds up to what the period gained, whatever they stand for. Only holds when
/// no reading goes back before the period.
fn assert_bars_keep_the_total(result: &Analytics) {
    let total = result.summary.downloads.value.unwrap();
    for series in &result.series {
        let bars = series.points.iter().map(|point| {
            let read = point.downloads.gained.unwrap_or(0);
            let read = i32::try_from(read).map(f64::from).unwrap();
            point.downloads.estimated.unwrap_or(read)
        });
        let bars: f64 = bars.sum();
        assert!(
            (bars - total).abs() < 1e-6,
            "{:?}: {bars} instead of {total}",
            series.granularity
        );
    }
}

fn close(value: Option<f64>, expected: f64) -> bool {
    value.is_some_and(|value| (value - expected).abs() < 1e-9)
}

#[tokio::test]
async fn an_evening_release_only_spreads_its_own_downloads() {
    let world = released_in_the_evening().await;
    let result = analytics(&world, last_days(5)).await;
    assert_bars_keep_the_total(&result);
    let points = &result.series[0].points;
    assert_eq!(points[2].downloads.estimated, Some(501.5));
    assert_eq!(points[3].downloads.estimated, Some(501.5));
    let summary = &result.summary;
    assert_eq!(summary.downloads.value, Some(2_503.0));
    assert_eq!(summary.best_day.value, Some(500.0));
    assert_eq!(summary.best_day_on, Some(day("2026-03-06")));
    assert_eq!(summary.measured_days, 4);
    assert!(close(summary.downloads_per_day.value, 2_003.0 / 4.0));
}

#[tokio::test]
async fn a_handful_of_doubtful_downloads_does_not_make_a_period_incomplete() {
    let world = released_in_the_evening().await;
    let result = analytics(&world, last_days(2)).await;
    assert_eq!(result.summary.downloads.value, Some(1_003.0));
    assert_eq!(result.coverage.downloads_since, None);
    assert_eq!(result.summary.downloads.incomparable, None);
    assert_eq!(result.summary.downloads.previous, Some(500.0));
    assert_eq!(result.mods[1].known_from, None, "released, not discovered");
}

#[tokio::test]
async fn a_mod_that_comes_back_does_not_carry_the_others_along() {
    let world = hidden_for_a_week().await;
    let result = analytics(&world, last_days(9)).await;
    assert_bars_keep_the_total(&result);
    let summary = &result.summary;
    assert_eq!(summary.downloads.value, Some(3_090.0));
    assert_eq!(result.coverage.unobserved_days, 0);
    assert_eq!(summary.best_day.value, Some(10.0));
    assert_eq!(summary.best_day_on, Some(day("2026-03-02")));
    // From the 2nd to the 9th, each day once.
    assert_eq!(summary.measured_days, 8);
    assert!(close(summary.downloads_per_day.value, 3_080.0 / 8.0));
}

#[tokio::test]
async fn a_mod_that_comes_back_leaves_the_period_uncertain_when_it_weighs() {
    let world = hidden_for_a_week().await;
    let result = analytics(&world, last_days(4)).await;
    assert_eq!(result.coverage.downloads_since, Some(day("2026-03-02")));
    assert_eq!(
        result.summary.downloads.incomparable,
        Some(UnknownReason::Incomplete)
    );
    // Three days of the seven that the 3,000 downloads cover.
    assert_eq!(result.summary.measured_days, 3);
    let expected = (30.0 + 3_000.0 * 3.0 / 7.0) / 3.0;
    assert!(close(result.summary.downloads_per_day.value, expected));
}

#[tokio::test]
async fn a_release_during_an_absence_starts_with_the_release() {
    let world = World::tracking("2026-03-01T12:00:00Z", 1_000).await;
    follow(&world, "a", &[(2, 10), (3, 10)]).await;
    release(&world, "new", 30, "2026-03-06T09:00:00Z");
    follow(&world, "a", &[(8, 50), (9, 10), (10, 10)]).await;
    let result = analytics(&world, last_days(9)).await;
    assert_bars_keep_the_total(&result);
    let estimates: Vec<_> = result.series[0].points[2..7]
        .iter()
        .map(|point| point.downloads.estimated.unwrap())
        .collect();
    assert_eq!(estimates, [10.0, 10.0, 20.0, 20.0, 20.0]);
    assert_eq!(result.coverage.unobserved_days, 4);
}

/// A mod at zero when the tracking starts is not a release: it may have waited for years.
#[tokio::test]
async fn a_first_download_on_the_first_day_is_not_spread_over_the_past() {
    let world = World::new("2026-03-08T08:00:00Z");
    world.api.remote().add_mod("a", 1_000);
    world.api.remote().add_mod("zero", 0);
    world.track_and_sync().await;
    world.api.remote().get("a").downloads += 60;
    world.api.remote().get("zero").downloads = 1;
    world.sync_at("2026-03-08T20:00:00Z").await;
    follow(&world, "a", &[(9, 100), (10, 100)]).await;

    let result = analytics(&world, last_days(7)).await;
    assert_bars_keep_the_total(&result);
    assert_eq!(result.summary.downloads.value, Some(261.0));
    assert_eq!(result.coverage.downloads_from, Some(day("2026-03-08")));
    assert_eq!(result.coverage.downloads_since, None);
    assert_eq!(result.summary.measured_days, 1);
    assert_eq!(result.summary.measured_since, None);
    let points = &result.series[0].points;
    assert!(
        points
            .iter()
            .all(|point| point.downloads.estimated.is_none())
    );
}

#[tokio::test]
async fn a_mod_discovered_meanwhile_does_not_restart_the_others() {
    let world = World::tracking("2026-02-28T12:00:00Z", 1_000).await;
    let steady: Vec<_> = (1..=7).map(|date| (date, 10)).collect();
    follow(&world, "a", &steady).await;
    world.api.remote().add_mod("old", 9_000);
    follow(&world, "old", &[(8, 0), (9, 40), (10, 40)]).await;
    let result = analytics(&world, last_days(10)).await;
    assert_bars_keep_the_total(&result);
    assert_eq!(result.summary.downloads.value, Some(150.0));
    assert_eq!(result.coverage.downloads_from, None);
    assert_eq!(result.summary.measured_days, 9);
    let known_from = |uid: &str| {
        let row = result.mods.iter().find(|row| row.reference.uid == uid);
        row.unwrap().known_from
    };
    assert_eq!(known_from("old"), Some(day("2026-03-08")));
    assert_eq!(known_from("a"), None);
}

#[tokio::test]
async fn an_average_counts_the_days_of_the_period_only() {
    let world = World::tracking("2026-02-01T12:00:00Z", 1_000).await;
    follow(&world, "a", &[(8, 350), (9, 10), (10, 10)]).await;
    let summary = analytics(&world, last_days(3)).await.summary;
    assert_eq!(summary.measured_days, 2);
    assert!(close(summary.downloads_per_day.value, 10.0));
    assert_eq!(summary.measured_since, Some(day("2026-02-01")));
}

#[tokio::test]
async fn catch_ups_of_a_single_mod_keep_the_total() {
    let world = World::tracking("2026-01-20T12:00:00Z", 1_000).await;
    for (date, gained) in [
        ("2026-01-28", 80),
        ("2026-02-03", 60),
        ("2026-02-04", 7),
        ("2026-02-27", 230),
        ("2026-03-02", 9),
        ("2026-03-10", 16),
    ] {
        world.api.remote().get("a").downloads += gained;
        world.sync_at(&format!("{date}T12:00:00Z")).await;
    }
    assert_bars_keep_the_total(&analytics(&world, last_days(49)).await);
    assert_bars_keep_the_total(&analytics(&world, last_days(60)).await);
}

#[tokio::test]
async fn a_release_on_the_first_day_does_not_date_the_tracking_back() {
    let world = World::new("2026-03-08T20:00:00Z");
    world.api.remote().add_mod("a", 1_000);
    release(&world, "new", 3, "2026-03-08T19:00:00Z");
    world.track_and_sync().await;

    let first_day = analytics(&world, last_days(7)).await;
    assert_eq!(first_day.coverage.downloads_from, Some(day("2026-03-08")));
    assert_eq!(first_day.coverage.unobserved_days, 0);

    follow(&world, "a", &[(9, 100)]).await;
    let result = analytics(&world, last_days(7)).await;
    assert_bars_keep_the_total(&result);
    assert_eq!(result.summary.downloads.value, Some(103.0));
    assert_eq!(result.coverage.downloads_from, Some(day("2026-03-08")));
    assert_eq!(result.coverage.unobserved_days, 0);
    assert_eq!(
        result.summary.downloads_per_day.value, None,
        "the 8th was not followed from its start, the 9th is not over"
    );

    follow(&world, "a", &[(10, 100)]).await;
    let result = analytics(&world, last_days(7)).await;
    assert_eq!(result.summary.downloads_per_day.value, Some(100.0));
    assert_eq!(result.summary.measured_days, 1);
}
