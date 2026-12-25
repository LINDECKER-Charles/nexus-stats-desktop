//! Mods, members, habits and updates behind the figures.

use super::analytics::{TODAY, analytics, follow, last_days, of_scope};
use super::support::{World, at, day};
use crate::domain::{
    AnalyticsPeriod, AnalyticsScope, Breakdown, BreakdownDimension, BreakdownMeasure, ModEventKind,
    UnknownReason, UpdateEffect,
};

fn breakdown(
    all: &[Breakdown],
    dimension: BreakdownDimension,
    measure: BreakdownMeasure,
) -> &Breakdown {
    all.iter()
        .find(|item| item.dimension == dimension && item.measure == measure)
        .unwrap()
}

/// Three mods of two games, followed for three days.
async fn three_mods() -> World {
    let world = World::new("2026-03-08T12:00:00Z");
    {
        let mut remote = world.api.remote();
        remote.add_mod("a", 600).category = Some("Armour".to_owned());
        remote.add_mod("b", 300);
        remote.add_mod("c", 100).game_name = "Other Game".to_owned();
    }
    world.track_and_sync().await;
    follow(&world, "a", &[(9, 30)]).await;
    follow(&world, "c", &[(10, 10)]).await;
    world
}

#[tokio::test]
async fn mods_can_be_compared_and_the_scope_narrowed() {
    let world = three_mods().await;
    let all = analytics(&world, last_days(2)).await;
    let gains: Vec<_> = all.mods.iter().map(|row| row.downloads_gained).collect();
    assert_eq!(gains, [Some(30), Some(0), Some(10)]);
    assert_eq!(all.mods[0].total_share, Some(630.0 / 1040.0));
    // Released on 1 January 2025.
    assert_eq!(all.mods[0].age_days, 433);
    assert!((all.mods[0].downloads_per_day - 630.0 / 433.5).abs() < 1e-9);

    let by_mod = breakdown(
        &all.breakdowns,
        BreakdownDimension::Mod,
        BreakdownMeasure::DownloadsGained,
    );
    let slices: Vec<_> = by_mod.slices.iter().map(|slice| slice.value).collect();
    assert_eq!(slices, [30, 10]);
    let by_category = breakdown(
        &all.breakdowns,
        BreakdownDimension::Category,
        BreakdownMeasure::DownloadsTotal,
    );
    assert_eq!(by_category.slices[0].label.as_deref(), Some("Armour"));
    assert_eq!(by_category.slices[1].label, None);
    assert_eq!(by_category.slices[1].value, 410);

    let game = AnalyticsScope::Game {
        name: "Other Game".to_owned(),
    };
    let game = of_scope(&world, last_days(2), game).await;
    assert_eq!(game.summary.downloads.value, Some(10.0));
    assert_eq!(game.mods.len(), 1);
    let mods = AnalyticsScope::Mods {
        uids: vec!["a".to_owned(), "b".to_owned(), "gone".to_owned()],
    };
    let mods = of_scope(&world, last_days(2), mods).await;
    assert_eq!(mods.summary.downloads.value, Some(30.0));
    assert_eq!(mods.mods.len(), 2);
}

#[tokio::test]
async fn a_long_breakdown_is_cut() {
    let world = World::new(TODAY);
    for index in 0..12 {
        world
            .api
            .remote()
            .add_mod(&format!("m{index}"), 100 - index);
    }
    world.track_and_sync().await;
    let result = analytics(&world, last_days(7)).await;
    let by_mod = breakdown(
        &result.breakdowns,
        BreakdownDimension::Mod,
        BreakdownMeasure::DownloadsTotal,
    );
    assert_eq!(by_mod.slices.len(), 8);
    let others = by_mod.others.as_ref().unwrap();
    assert_eq!((others.count, others.value), (4, 92 + 91 + 90 + 89));
    let shares: f64 = by_mod.slices.iter().map(|slice| slice.share).sum();
    assert!((shares + others.share - 1.0).abs() < 1e-9);
}

#[tokio::test]
async fn a_mod_counts_until_it_leaves_the_public_list() {
    let world = three_mods().await;
    world.api.remote().mods.remove(0);
    world.sync_at("2026-03-11T12:00:00Z").await;
    let result = analytics(&world, last_days(3)).await;
    assert_eq!(result.summary.downloads.value, Some(40.0));
    assert!(result.mods[0].archived);
    let result = analytics(&world, last_days(1)).await;
    let left: Vec<_> = result.mods.iter().map(|row| &row.reference.uid).collect();
    assert_eq!(left, ["b", "c"]);
}

#[tokio::test]
async fn a_mod_released_meanwhile_gained_all_of_its_downloads() {
    let world = World::tracking("2026-03-07T12:00:00Z", 100).await;
    follow(&world, "a", &[(8, 1)]).await;
    {
        let mut remote = world.api.remote();
        let released = remote.add_mod("new", 25);
        released.created_at = at("2026-03-09T09:00:00Z");
        released.updated_at = released.created_at;
    }
    follow(&world, "a", &[(9, 2), (10, 3)]).await;
    let result = analytics(&world, last_days(2)).await;
    assert_eq!(result.summary.downloads.value, Some(30.0));
    assert_eq!(result.summary.best_day.value, Some(27.0));
    let release = &result.events[0];
    assert_eq!(release.kind, ModEventKind::Published);
    assert_eq!(release.day, day("2026-03-09"));
    assert_eq!(result.events.len(), 1, "a release is not an update");
}

#[tokio::test]
async fn habits_follow_the_local_clock() {
    // Clocks went forward at 02:00 on Sunday 29 March.
    let world = World::in_zone("2026-03-30T12:00:00Z", "CET-1CEST,M3.5.0,M10.5.0/3");
    {
        let mut remote = world.api.remote();
        remote.add_mod("a", 100);
        remote.endorse("a", 1, "2026-03-28T23:30:00Z");
        remote.endorse("a", 2, "2026-03-29T00:30:00Z");
        remote.endorse("a", 3, "2026-03-29T01:30:00Z");
        remote.endorse("a", 4, "2026-03-29T22:30:00Z");
    }
    world.track_and_sync().await;
    let result = analytics(&world, last_days(7)).await;
    let points = &result.series[0].points;
    assert_eq!(points[5].endorsements.gained, Some(3));
    assert_eq!(points[6].endorsements.gained, Some(1));
    let weekdays = result.timing.weekdays.unwrap();
    assert_eq!(weekdays, [1, 0, 0, 0, 0, 0, 3]);
    let hours = result.timing.hours.unwrap();
    assert_eq!(hours[..4], [2, 1, 0, 1]);
    assert_eq!(hours.iter().sum::<u32>(), 4);
    assert!(!result.timing.significant);
}

#[tokio::test]
async fn loyal_members_endorsed_several_mods() {
    let world = World::new(TODAY);
    {
        let mut remote = world.api.remote();
        for uid in ["a", "b", "c"] {
            remote.add_mod(uid, 100);
        }
        for (uid, member, when) in [
            ("a", 1, "2026-03-08T10:00:00Z"),
            ("b", 1, "2026-03-09T10:00:00Z"),
            ("c", 1, "2026-03-09T11:00:00Z"),
            ("a", 2, "2026-03-08T10:00:00Z"),
            ("b", 2, "2026-03-10T10:00:00Z"),
            ("a", 3, "2026-03-08T10:00:00Z"),
        ] {
            remote.endorse(uid, member, when);
        }
    }
    world.track_and_sync().await;
    let endorsers = analytics(&world, last_days(7)).await.endorsers;
    assert_eq!(endorsers.members, Some(3));
    assert_eq!(endorsers.loyal_members, Some(2));
    let top: Vec<_> = endorsers
        .top
        .iter()
        .map(|member| (member.member_name.as_str(), member.mods))
        .collect();
    assert_eq!(top, [("Member 1", 3), ("Member 2", 2)]);
    assert_eq!(
        endorsers.top[1].last_endorsed_at,
        at("2026-03-10T10:00:00Z")
    );
    // Within a narrower period, two mods became one.
    let endorsers = analytics(&world, last_days(1)).await.endorsers;
    assert_eq!(endorsers.members, Some(1));
    assert_eq!(endorsers.loyal_members, Some(0));
}

/// Followed since 1 March, 10 downloads a day, 30 from the update of the 6th on.
async fn updated_mod(today: i8) -> World {
    let world = World::tracking("2026-03-01T12:00:00Z", 100).await;
    for date in 2..=today {
        if date == 6 {
            let mut remote = world.api.remote();
            remote.get("a").version = "2.0".to_owned();
            remote.get("a").updated_at = at("2026-03-06T08:00:00Z");
        }
        follow(&world, "a", &[(date, if date < 6 { 10 } else { 30 })]).await;
    }
    world
}

async fn effect(world: &World) -> UpdateEffect {
    let updates = analytics(world, last_days(30)).await.updates;
    assert_eq!(updates.len(), 1);
    updates.into_iter().next().unwrap()
}

#[tokio::test]
async fn an_update_is_compared_with_the_days_before_it() {
    let effect = effect(&updated_mod(10).await).await;
    assert_eq!(effect.day, day("2026-03-06"));
    assert_eq!(effect.version.as_deref(), Some("2.0"));
    // Four complete days since: from the 2nd to the 5th, then from the 6th to the 9th.
    assert_eq!(effect.days, 4);
    assert_eq!(effect.downloads.previous, Some(10.0));
    assert_eq!(effect.downloads.value, Some(30.0));
    assert_eq!(effect.downloads.change_ratio, Some(2.0));
    assert_eq!(effect.endorsements.value, Some(0.0));
    assert!(!effect.overlapping);
}

#[tokio::test]
async fn an_update_is_not_judged_too_early_nor_on_partial_days() {
    let recent = effect(&updated_mod(8).await).await;
    assert_eq!(recent.days, 0);
    assert_eq!(recent.downloads.unknown, Some(UnknownReason::TooRecent));
    // Seven days before the update, the mod was not followed yet.
    let later = effect(&updated_mod(14).await).await;
    assert_eq!(later.days, 7);
    assert_eq!(later.downloads.value, Some(30.0));
    assert_eq!(later.downloads.change, None);
    assert_eq!(
        later.downloads.incomparable,
        Some(UnknownReason::Incomplete)
    );
}

#[tokio::test]
async fn an_update_older_than_the_tracking_is_dated_without_a_version() {
    let world = World::new(TODAY);
    world.api.remote().add_mod("a", 100).updated_at = at("2026-03-02T10:00:00Z");
    world.track_and_sync().await;
    let result = analytics(&world, last_days(30)).await;
    assert_eq!(result.events.len(), 1);
    assert_eq!(result.events[0].version, None);
    assert_eq!(
        result.updates[0].downloads.unknown,
        Some(UnknownReason::Incomplete)
    );
    let january = AnalyticsPeriod::Custom {
        first: day("2026-01-01"),
        last: day("2026-01-31"),
    };
    assert!(analytics(&world, january).await.updates.is_empty());
}
