//! What the analytics screen says of a period, and what it refuses to say.

use super::support::{World, account, at, day};
use crate::domain::{
    Analytics, AnalyticsPeriod, AnalyticsQuery, AnalyticsScope, Figure, Granularity, UnknownReason,
};
use crate::error::CoreError;

pub const TODAY: &str = "2026-03-10T12:00:00Z";

pub async fn analytics(world: &World, period: AnalyticsPeriod) -> Analytics {
    of_scope(world, period, AnalyticsScope::All).await
}

pub async fn of_scope(world: &World, period: AnalyticsPeriod, scope: AnalyticsScope) -> Analytics {
    let query = AnalyticsQuery { period, scope };
    world.service.analytics(query).await.unwrap()
}

pub const fn last_days(count: u32) -> AnalyticsPeriod {
    AnalyticsPeriod::Days { count }
}

/// Synchronises at noon on the given days of March 2026, after the downloads gained since the
/// previous one.
pub async fn follow(world: &World, uid: &str, days: &[(i8, u64)]) {
    for (day_of_march, gained) in days {
        world.api.remote().get(uid).downloads += gained;
        world
            .sync_at(&format!("2026-03-{day_of_march:02}T12:00:00Z"))
            .await;
    }
}

fn close_to(figure: Option<f64>, expected: f64) -> bool {
    figure.is_some_and(|value| (value - expected).abs() < 1e-9)
}

fn unknown(figure: Figure) -> Option<UnknownReason> {
    assert_eq!(figure.value.is_none(), figure.unknown.is_some());
    figure.unknown
}

#[tokio::test]
async fn the_first_day_of_tracking_measures_nothing() {
    let world = World::tracking(TODAY, 500).await;
    let result = analytics(&world, last_days(7)).await;
    let summary = &result.summary;
    assert_eq!(
        unknown(summary.downloads),
        Some(UnknownReason::FirstReading)
    );
    assert_eq!(unknown(summary.best_day), Some(UnknownReason::FirstReading));
    assert_eq!(
        unknown(summary.downloads_per_day),
        Some(UnknownReason::FirstReading)
    );
    assert_eq!(
        unknown(summary.endorsement_rate),
        Some(UnknownReason::FirstReading)
    );
    let points = &result.series[0].points;
    assert!(points.iter().all(|point| point.downloads.gained.is_none()));
    let reasons = [&points[5], &points[6]].map(|point| point.downloads.unknown);
    assert_eq!(
        reasons,
        [
            Some(UnknownReason::NotObserved),
            Some(UnknownReason::FirstReading)
        ]
    );
    assert_eq!(result.mods[0].downloads_gained, None);
    assert_eq!(result.mods[0].downloads_total, 500);
    assert_eq!(result.coverage.downloads_from, Some(day("2026-03-10")));
    // Endorsements are dated: the ones of the past are known at once.
    assert_eq!(summary.endorsements.value, Some(0.0));
}

#[tokio::test]
async fn a_period_is_compared_with_the_one_before() {
    let world = World::tracking("2026-02-24T12:00:00Z", 100).await;
    let mut downloads = 100;
    for index in 0..14 {
        downloads += if index < 7 { 10 } else { 20 };
        world.api.remote().get("a").downloads = downloads;
        let noon = at("2026-02-25T12:00:00Z") + jiff::ToSpan::hours(24 * index);
        world.sync_at(&noon.to_string()).await;
    }
    let result = analytics(&world, last_days(7)).await;
    let summary = &result.summary;
    assert_eq!(summary.downloads.value, Some(140.0));
    // Six days are over.
    assert_eq!(summary.downloads.compared, Some(120.0));
    assert_eq!(summary.downloads.previous, Some(60.0));
    assert_eq!(summary.downloads.change_ratio, Some(1.0));
    // Today is not over: it counts in the total, not in the average.
    assert_eq!(summary.downloads_per_day.value, Some(20.0));
    assert_eq!(summary.downloads_per_day.previous, Some(10.0));
    assert_eq!(summary.measured_days, 6);
    assert_eq!(summary.best_day.value, Some(20.0));
    assert_eq!(summary.best_day_on, Some(day("2026-03-04")));
    assert_eq!(result.coverage.unobserved_days, 0);

    // The previous period would start before the tracking.
    let summary = analytics(&world, last_days(10)).await.summary;
    assert_eq!(summary.downloads.value, Some(170.0));
    assert_eq!(summary.downloads.change, None);
    assert_eq!(
        summary.downloads.incomparable,
        Some(UnknownReason::Incomplete)
    );
}

#[tokio::test]
async fn a_catch_up_is_neither_a_peak_nor_a_day() {
    let world = World::tracking("2026-03-01T12:00:00Z", 1_000).await;
    // Closed from the 4th to the 7th.
    follow(&world, "a", &[(2, 4), (3, 6), (8, 500), (9, 5), (10, 1)]).await;

    let result = analytics(&world, last_days(9)).await;
    assert_eq!(result.summary.downloads.value, Some(516.0));
    assert_eq!(result.summary.best_day.value, Some(6.0));
    assert_eq!(result.summary.best_day_on, Some(day("2026-03-03")));
    // From the 2nd to the 9th.
    assert_eq!(result.summary.measured_days, 8);
    assert!(close_to(
        result.summary.downloads_per_day.value,
        515.0 / 8.0
    ));
    assert_eq!(result.coverage.unobserved_days, 4);
    assert_eq!(result.coverage.downloads_since, None);
    let points = &result.series[0].points;
    // The five days are drawn alike, and what was read stays available.
    for point in &points[2..=6] {
        assert_eq!(point.downloads.estimated, Some(100.0));
    }
    assert_eq!(points[2].downloads.gained, None);
    assert_eq!(points[1].downloads.estimated, None);
    assert_eq!(points[6].downloads.gained, Some(500));
    assert_eq!(points[6].downloads.since, Some(day("2026-03-03")));
    assert_eq!(points[8].downloads.cumulative, Some(516));

    // The catch-up now spills over from before the period.
    let result = analytics(&world, last_days(4)).await;
    assert_eq!(result.summary.downloads.value, Some(506.0));
    assert_eq!(result.coverage.downloads_since, Some(day("2026-03-03")));
    assert_eq!(result.mods[0].downloads_since, Some(day("2026-03-03")));
    assert_eq!(
        result.summary.downloads.incomparable,
        Some(UnknownReason::NotObserved),
        "nobody looked from the 4th to the 6th"
    );
    assert_eq!(
        unknown(result.summary.endorsement_rate),
        Some(UnknownReason::Incomplete)
    );
    assert_eq!(result.summary.best_day.value, Some(5.0));
    assert_eq!(result.series[0].points[0].downloads.estimated, Some(100.0));
}

#[tokio::test]
async fn a_period_with_only_a_catch_up_has_no_best_day() {
    let world = World::tracking("2026-03-01T12:00:00Z", 100).await;
    follow(&world, "a", &[(9, 40)]).await;
    world.clock.set(TODAY);
    let summary = analytics(&world, last_days(4)).await.summary;
    assert_eq!(unknown(summary.best_day), Some(UnknownReason::Incomplete));

    let world = World::tracking("2026-03-08T12:00:00Z", 100).await;
    follow(&world, "a", &[(9, 0), (10, 0)]).await;
    let summary = analytics(&world, last_days(2)).await.summary;
    assert_eq!(summary.downloads.value, Some(0.0));
    assert_eq!(unknown(summary.best_day), Some(UnknownReason::NoGain));
}

#[tokio::test]
async fn endorsements_are_said_to_be_known_from_the_day_they_are() {
    let world = World::new(TODAY);
    {
        let mut remote = world.api.remote();
        remote.add_mod("a", 1_000);
        for (member, when) in [
            (1, "2025-12-01T10:00:00Z"),
            (2, "2026-01-05T10:00:00Z"),
            (3, "2026-03-02T10:00:00Z"),
        ] {
            remote.endorse("a", member, when);
        }
    }
    world.track_and_sync().await;
    let result = analytics(&world, last_days(90)).await;
    assert_eq!(result.coverage.endorsements_from, Some(day("2026-02-09")));
    assert!(result.coverage.endorsements_loading);
    assert_eq!(result.summary.endorsements.value, Some(1.0));
    assert_eq!(
        result.summary.endorsements.incomparable,
        Some(UnknownReason::NotCovered)
    );
    let custom = AnalyticsPeriod::Custom {
        first: day("2026-01-01"),
        last: day("2026-01-31"),
    };
    let january = analytics(&world, custom).await;
    assert_eq!(
        unknown(january.summary.endorsements),
        Some(UnknownReason::NotCovered)
    );
    assert_eq!(january.timing.weekdays, None);
    assert_eq!(january.endorsers.members, None);
    assert_eq!(january.mods[0].endorsements_gained, None);

    while world.service.backfill(20).await.unwrap().recorded > 0 {}
    let january = analytics(&world, custom).await;
    assert_eq!(january.summary.endorsements.value, Some(1.0));
    assert_eq!(january.summary.endorsements.previous, Some(1.0));
    assert_eq!(january.summary.endorsements.change_ratio, None);
    let all = analytics(&world, AnalyticsPeriod::All).await;
    assert_eq!(all.range.first, day("2025-12-01"));
    assert_eq!(all.summary.endorsements.value, Some(3.0));
    assert!(!all.coverage.endorsements_loading);
    assert_eq!(all.coverage.downloads_from, Some(day("2026-03-10")));
    assert_eq!(
        all.summary.endorsements.incomparable,
        Some(UnknownReason::NoPreviousPeriod)
    );
}

#[tokio::test]
async fn an_endorsement_rate_needs_enough_downloads() {
    let world = World::tracking("2026-03-07T12:00:00Z", 100).await;
    follow(&world, "a", &[(8, 30)]).await;
    world.api.remote().endorse("a", 1, "2026-03-08T18:00:00Z");
    follow(&world, "a", &[(9, 5), (10, 5)]).await;
    let rate = analytics(&world, last_days(3))
        .await
        .summary
        .endorsement_rate;
    assert_eq!(unknown(rate), Some(UnknownReason::TooFew));

    world.api.remote().get("a").downloads += 60;
    world.sync_at("2026-03-10T13:00:00Z").await;
    let rate = analytics(&world, last_days(3))
        .await
        .summary
        .endorsement_rate;
    assert!(close_to(rate.value, 0.01));
}

#[tokio::test]
async fn the_counters_of_the_account_are_followed_from_the_first_day() {
    let world = World::tracking("2026-03-08T12:00:00Z", 100).await;
    let result = analytics(&world, last_days(3)).await.account;
    assert_eq!(result.kudos.total, 0);
    assert_eq!(
        unknown(result.kudos.gained),
        Some(UnknownReason::FirstReading)
    );

    for (now, kudos, views) in [(9, 2, 40), (10, 5, 41)] {
        let updated = crate::domain::Account {
            kudos,
            profile_views: views,
            unique_downloads: 70,
            ..account(101, "Some Author")
        };
        world.api.remote().accounts.insert(101, updated);
        world.sync_at(&format!("2026-03-{now:02}T12:00:00Z")).await;
    }
    let result = analytics(&world, last_days(7)).await;
    assert_eq!(result.account.kudos.total, 5);
    assert_eq!(result.account.kudos.gained.value, Some(5.0));
    assert_eq!(result.account.kudos.from, Some(day("2026-03-08")));
    assert_eq!(result.account.unique_downloads.gained.value, Some(63.0));
    let views: Vec<_> = result.series[0].points[4..]
        .iter()
        .map(|point| point.profile_views.gained)
        .collect();
    assert_eq!(views, [None, Some(40), Some(1)]);
}

#[tokio::test]
async fn an_empty_account_and_a_bad_period_are_handled() {
    let world = World::new(TODAY);
    world.track_and_sync().await;
    let result = analytics(&world, AnalyticsPeriod::All).await;
    assert_eq!(result.range.length(), 1);
    assert!(result.mods.is_empty());
    assert_eq!(result.series[0].granularity, Granularity::Day);
    assert_eq!(
        unknown(result.summary.endorsements),
        Some(UnknownReason::NotCovered)
    );
    let query = AnalyticsQuery {
        period: last_days(0),
        scope: AnalyticsScope::All,
    };
    let error = world.service.analytics(query).await.unwrap_err();
    assert!(matches!(error, CoreError::InvalidInput(_)));
}
