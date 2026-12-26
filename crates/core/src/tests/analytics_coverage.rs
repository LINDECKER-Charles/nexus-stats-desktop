//! How far the figures are known on both ends, and what is left out of them.

use super::analytics::{TODAY, analytics, follow, last_days, of_scope};
use super::support::{World, at, day};
use crate::domain::{Analytics, AnalyticsPeriod, AnalyticsScope, UnknownReason};

fn only(uid: &str) -> AnalyticsScope {
    AnalyticsScope::Mods {
        uids: vec![uid.to_owned()],
    }
}

/// The headline is the sum of the mods that are not left out.
fn assert_endorsements_add_up(result: &Analytics) {
    let by_mod: u32 = result
        .mods
        .iter()
        .filter_map(|row| row.endorsements_gained)
        .sum();
    assert_eq!(result.summary.endorsements.value, Some(f64::from(by_mod)));
    let points = &result.series.last().unwrap().points;
    let by_step: i64 = points
        .iter()
        .filter_map(|point| point.endorsements.gained)
        .sum();
    assert_eq!(by_step, i64::from(by_mod));
}

/// Five endorsements a day at 10:00, synchronised at noon until the 5th.
async fn closed_since_the_fifth() -> World {
    let world = World::tracking("2026-02-28T12:00:00Z", 1_000).await;
    for date in 1..=10_u32 {
        for index in 0..5 {
            let when = format!("2026-03-{date:02}T10:00:00Z");
            world.api.remote().endorse("a", date * 10 + index, &when);
        }
        if date <= 5 {
            world.sync_at(&format!("2026-03-{date:02}T12:00:00Z")).await;
        }
    }
    world.clock.set(TODAY);
    world
}

/// Two mods with an older history. `b` leaves the public list before it is read.
async fn removed_before_its_history_is_read() -> World {
    let world = World::new(TODAY);
    {
        let mut remote = world.api.remote();
        remote.add_mod("a", 1_000);
        remote.add_mod("b", 10);
        for (uid, member, when) in [
            ("a", 1, "2025-02-01T10:00:00Z"),
            ("a", 2, "2026-03-02T10:00:00Z"),
            ("b", 1, "2025-03-01T10:00:00Z"),
            ("b", 2, "2026-03-02T10:00:00Z"),
        ] {
            remote.endorse(uid, member, when);
        }
    }
    world.track_and_sync().await;
    world.api.remote().mods.pop();
    world.sync_at("2026-03-10T13:00:00Z").await;
    while world.service.backfill(20).await.unwrap().recorded > 0 {}
    world
}

#[tokio::test]
async fn a_whole_history_still_being_read_says_so() {
    let world = World::new(TODAY);
    {
        let mut remote = world.api.remote();
        remote.add_mod("a", 100_000);
        for index in 0..100_u32 {
            let when = at(TODAY) - jiff::ToSpan::hours(i64::from(99 - index) * 24 + 1);
            remote.endorse("a", index + 1, &when.to_string());
        }
    }
    world.track_and_sync().await;
    let result = analytics(&world, AnalyticsPeriod::All).await;
    assert_eq!(result.summary.endorsements.value, Some(30.0));
    assert!(result.coverage.endorsements_loading);
    assert_eq!(result.coverage.endorsements_from, Some(result.range.first));
}

#[tokio::test]
async fn endorsements_are_unknown_after_the_last_synchronisation() {
    let world = closed_since_the_fifth().await;
    let result = analytics(&world, last_days(7)).await;
    let points = &result.series[0].points;
    let given: Vec<_> = points
        .iter()
        .map(|point| point.endorsements.gained)
        .collect();
    assert_eq!(given, [Some(5), Some(5), None, None, None, None, None]);
    assert!(points[1].endorsements.incomplete, "the 5th was not over");
    assert_eq!(result.summary.endorsements.value, Some(10.0));
    assert_eq!(result.summary.endorsements.change, None);
    assert_eq!(
        points[2].endorsements.unknown,
        Some(UnknownReason::NotCovered)
    );
    assert_eq!(result.coverage.read_until, Some(day("2026-03-05")));
    assert_eq!(result.coverage.unobserved_days, 0, "still to be read");
    assert_endorsements_add_up(&result);

    world.sync_at(TODAY).await;
    let result = analytics(&world, last_days(7)).await;
    assert_eq!(result.summary.endorsements.value, Some(35.0));
    assert_eq!(result.coverage.read_until, None);
    assert!(!result.series[0].points[1].endorsements.incomplete);
}

#[tokio::test]
async fn an_update_is_not_compared_beyond_the_last_synchronisation() {
    let world = World::tracking("2026-02-10T12:00:00Z", 1_000).await;
    {
        let mut remote = world.api.remote();
        remote.get("a").version = "2".to_owned();
        remote.get("a").updated_at = at("2026-03-01T09:00:00Z");
        remote.endorse("a", 1, "2026-02-25T10:00:00Z");
    }
    world.sync_at("2026-03-01T12:00:00Z").await;
    world.clock.set(TODAY);
    let update = &analytics(&world, last_days(20)).await.updates[0];
    assert_eq!(update.days, 7);
    assert_eq!(update.endorsements.unknown, Some(UnknownReason::NotCovered));
}

#[tokio::test]
async fn a_mod_that_is_not_up_to_date_is_left_out() {
    let world = World::tracking("2026-03-01T12:00:00Z", 1_000).await;
    world.api.remote().add_mod("b", 100);
    world.api.remote().endorse("a", 1, "2026-03-07T10:00:00Z");
    world.api.remote().endorse("b", 1, "2026-03-07T10:00:00Z");
    follow(&world, "a", &[(7, 10)]).await;
    world.api.remote().endorser_errors.insert("a".to_owned());
    world.api.remote().endorse("a", 2, "2026-03-08T10:00:00Z");
    world.api.remote().endorse("b", 2, "2026-03-08T10:00:00Z");
    follow(&world, "a", &[(8, 10), (9, 10), (10, 10)]).await;

    let result = analytics(&world, last_days(4)).await;
    assert_eq!(result.coverage.unread_mods, 1);
    assert_eq!(result.summary.endorsements.value, Some(2.0));
    assert_eq!(result.mods[0].endorsements_gained, None);
    assert_eq!(result.endorsers.members, Some(2));
    assert_endorsements_add_up(&result);
    let alone = of_scope(&world, last_days(4), only("a")).await;
    assert_eq!(
        alone.summary.endorsements.unknown,
        Some(UnknownReason::NotCovered)
    );

    world.api.remote().endorser_errors.clear();
    world.sync_at("2026-03-10T13:00:00Z").await;
    let result = analytics(&world, last_days(4)).await;
    assert_eq!(result.coverage.unread_mods, 0);
    assert_eq!(result.summary.endorsements.value, Some(4.0));
}

#[tokio::test]
async fn a_mod_removed_before_its_history_is_read_does_not_limit_the_others() {
    let world = removed_before_its_history_is_read().await;
    let all = analytics(&world, AnalyticsPeriod::All).await;
    assert_eq!(all.range.first, day("2025-02-01"));
    assert_eq!(all.summary.endorsements.value, Some(2.0));
    assert_eq!(all.coverage.unread_mods, 1);
    assert_eq!(all.coverage.endorsements_from, None);
    assert_endorsements_add_up(&all);

    // What is known of it covers a recent period.
    let recent = AnalyticsPeriod::Custom {
        first: day("2026-03-01"),
        last: day("2026-03-09"),
    };
    let recent = analytics(&world, recent).await;
    assert_eq!(recent.summary.endorsements.value, Some(2.0));
    assert_eq!(recent.coverage.unread_mods, 0);

    // On its own, it is known from the day it was.
    let alone = of_scope(&world, AnalyticsPeriod::All, only("b")).await;
    assert_eq!(alone.summary.endorsements.value, Some(1.0));
    assert_eq!(alone.coverage.unread_mods, 0);
    assert!(alone.coverage.endorsements_from.is_some());
}

#[tokio::test]
async fn a_removed_mod_is_known_until_the_eve_of_its_removal() {
    let world = World::tracking("2026-03-01T12:00:00Z", 1_000).await;
    world.api.remote().add_mod("b", 10);
    follow(&world, "a", &[(2, 10), (3, 10), (4, 10)]).await;
    world.api.remote().mods.remove(0);
    let rest: Vec<_> = (5..=10).map(|date| (date, 1)).collect();
    follow(&world, "b", &rest).await;
    let result = of_scope(&world, last_days(9), only("a")).await;
    assert_eq!(result.summary.downloads.value, Some(30.0));
    assert_eq!(result.coverage.unobserved_days, 0);
    let points = &result.series[0].points;
    assert!(!points[2].downloads.incomplete);
    assert_eq!(points[3].endorsements.gained, None);
    assert_eq!(
        points[3].endorsements.unknown,
        Some(UnknownReason::Withdrawn)
    );
    assert_eq!(points[3].downloads.unknown, Some(UnknownReason::Withdrawn));
    assert_eq!(result.coverage.withdrawn_on, Some(day("2026-03-05")));
    assert_eq!(result.coverage.read_until, None);
    assert_eq!(
        result.summary.downloads.incomparable,
        Some(UnknownReason::Withdrawn)
    );
}

#[tokio::test]
async fn days_before_the_release_were_not_missed() {
    let world = World::tracking("2026-02-20T12:00:00Z", 1_000).await;
    follow(&world, "a", &[(1, 1), (2, 1), (3, 1), (4, 1)]).await;
    {
        let mut remote = world.api.remote();
        let released = remote.add_mod("new", 25);
        released.created_at = at("2026-03-05T09:00:00Z");
        released.updated_at = released.created_at;
    }
    follow(&world, "new", &[(5, 0), (6, 4), (8, 4), (9, 4), (10, 4)]).await;
    let result = of_scope(&world, last_days(30), only("new")).await;
    assert_eq!(result.summary.downloads.value, Some(41.0));
    assert_eq!(result.coverage.unobserved_days, 1, "the 7th");
    assert_eq!(result.coverage.downloads_from, None);
    let unpublished = &result.series[0].points[0];
    for gain in [unpublished.downloads, unpublished.endorsements] {
        assert_eq!(gain.unknown, Some(UnknownReason::NotPublished));
    }
    assert_eq!(
        result.summary.downloads.incomparable,
        Some(UnknownReason::NotPublished)
    );
    // The account was followed all along.
    assert_eq!(
        result.account.kudos.gained.incomparable,
        Some(UnknownReason::NotObserved)
    );
}

#[tokio::test]
async fn a_rate_tells_the_days_it_rests_on() {
    let world = World::tracking("2026-03-05T12:00:00Z", 1_000).await;
    follow(&world, "a", &[(6, 50), (7, 50), (8, 50), (9, 50), (10, 50)]).await;
    let summary = analytics(&world, last_days(30)).await.summary;
    let days = summary.endorsement_rate_range.unwrap();
    assert_eq!(days.first, day("2026-03-06"), "after the first day");
    assert_eq!(days.last, day("2026-03-10"));
}
