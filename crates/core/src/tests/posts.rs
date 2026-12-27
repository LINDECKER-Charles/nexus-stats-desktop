//! Posts under the mods, typed by the user.

use super::support::{World, at, day};
use crate::domain::{CounterTotal, ModPostsReading, PostsSummary, TypedCounter, TypedGain};
use crate::error::CoreError;

const NOW: &str = "2026-03-10T12:00:00Z";

fn reading(uid: &str, posts: u64) -> ModPostsReading {
    ModPostsReading {
        mod_uid: uid.to_owned(),
        posts,
    }
}

async fn type_at(world: &World, now: &str, readings: &[(&str, u64)]) {
    world.clock.set(now);
    let readings = readings
        .iter()
        .map(|(uid, posts)| reading(uid, *posts))
        .collect();
    world.service.record_mod_posts(readings).await.unwrap();
}

async fn posts_of(world: &World, uid: &str) -> Option<TypedCounter> {
    let mods = world.service.mods().await.unwrap();
    mods.iter()
        .find(|item| item.reference.uid == uid)
        .unwrap()
        .posts
}

fn gain(amount: i64, since: &str) -> TypedGain {
    TypedGain {
        amount,
        since: day(since),
    }
}

/// Mods `a`, `b` and `c`.
async fn three_mods() -> World {
    let world = World::new(NOW);
    for uid in ["a", "b", "c"] {
        world.api.remote().add_mod(uid, 100);
    }
    world.track_and_sync().await;
    world
}

#[tokio::test]
async fn a_mod_has_no_posts_until_a_number_is_typed() {
    let world = three_mods().await;
    assert_eq!(posts_of(&world, "a").await, None);
    let detail = world.service.mod_detail("a").await.unwrap();
    assert_eq!(detail.overview.posts, None);
    assert_eq!(detail.posts_history.len(), detail.history.len());
    assert!(
        detail
            .posts_history
            .iter()
            .all(|point| point.gain.is_none())
    );
    assert_eq!(world.service.dashboard().await.unwrap().today.posts, None);
}

#[tokio::test]
async fn gains_say_since_when_and_can_be_negative() {
    let world = three_mods().await;
    type_at(&world, NOW, &[("a", 40)]).await;
    let first = TypedCounter {
        value: 40,
        day: day("2026-03-10"),
        gain: None,
    };
    assert_eq!(posts_of(&world, "a").await, Some(first));

    type_at(&world, "2026-03-14T12:00:00Z", &[("a", 52)]).await;
    let after_four_days = posts_of(&world, "a").await.unwrap();
    assert_eq!(after_four_days.gain, Some(gain(12, "2026-03-10")));

    type_at(&world, "2026-03-15T12:00:00Z", &[("a", 50)]).await;
    let removed = posts_of(&world, "a").await.unwrap();
    assert_eq!(
        (removed.value, removed.gain),
        (50, Some(gain(-2, "2026-03-14")))
    );

    let history = world.service.mod_detail("a").await.unwrap().posts_history;
    let gains: Vec<_> = history
        .iter()
        .filter_map(|point| Some((point.day, point.gain?)))
        .collect();
    assert_eq!(
        gains,
        [
            (day("2026-03-14"), gain(12, "2026-03-10")),
            (day("2026-03-15"), gain(-2, "2026-03-14")),
        ]
    );
}

#[tokio::test]
async fn the_history_starts_from_a_reading_older_than_its_first_day() {
    let world = three_mods().await;
    type_at(&world, "2025-11-01T12:00:00Z", &[("a", 5)]).await;
    type_at(&world, "2025-11-02T12:00:00Z", &[("a", 7)]).await;
    type_at(&world, NOW, &[("a", 17)]).await;
    let history = world.service.mod_detail("a").await.unwrap().posts_history;
    assert_eq!(history.last().unwrap().gain, Some(gain(10, "2025-11-02")));
    assert_eq!(
        history.iter().filter(|point| point.gain.is_some()).count(),
        1
    );
}

#[tokio::test]
async fn typing_again_on_the_same_day_replaces_the_number() {
    let world = three_mods().await;
    type_at(&world, "2026-03-09T12:00:00Z", &[("a", 40)]).await;
    type_at(&world, "2026-03-10T08:00:00Z", &[("a", 400)]).await;
    type_at(&world, "2026-03-10T20:00:00Z", &[("a", 44), ("b", 0)]).await;
    let posts = posts_of(&world, "a").await.unwrap();
    assert_eq!((posts.value, posts.gain), (44, Some(gain(4, "2026-03-09"))));
    assert_eq!(posts_of(&world, "b").await.unwrap().value, 0);
}

#[tokio::test]
async fn the_total_tells_how_many_mods_are_unknown_and_leaves_out_archived_ones() {
    let world = three_mods().await;
    type_at(&world, "2026-03-08T12:00:00Z", &[("a", 10), ("c", 1_000)]).await;
    type_at(&world, "2026-03-09T12:00:00Z", &[("b", 5)]).await;
    world.sync_at("2026-03-10T12:00:00Z").await;
    type_at(&world, "2026-03-10T12:00:00Z", &[("a", 13), ("b", 4)]).await;
    let today = world.service.dashboard().await.unwrap().today;
    let known = PostsSummary {
        total: CounterTotal {
            value: Some(1_017),
            unknown: 0,
        },
        gain: Some(gain(2, "2026-03-08")),
    };
    assert_eq!(today.posts, Some(known));

    world.api.remote().mods.retain(|item| item.uid != "c");
    world.api.remote().add_mod("d", 1);
    world.api.remote().get("d").created_at = at("2026-03-11T00:00:00Z");
    world.sync_at("2026-03-11T12:00:00Z").await;
    let today = world.service.dashboard().await.unwrap().today;
    let without_archived = PostsSummary {
        total: CounterTotal {
            value: Some(17),
            unknown: 1,
        },
        gain: None,
    };
    assert_eq!(today.posts, Some(without_archived));

    let past = world
        .service
        .daily_summary(day("2026-03-10"))
        .await
        .unwrap();
    assert_eq!(past.posts, Some(known), "a past day does not change");
}

#[tokio::test]
async fn a_day_ignores_what_was_typed_after_it() {
    let world = three_mods().await;
    type_at(&world, NOW, &[("a", 40)]).await;
    world.sync_at("2026-03-11T12:00:00Z").await;
    type_at(&world, "2026-03-11T12:00:00Z", &[("a", 60)]).await;
    let past = world
        .service
        .daily_summary(day("2026-03-10"))
        .await
        .unwrap();
    assert_eq!(past.posts.unwrap().total.value, Some(40));

    world.clock.set(NOW);
    let after_the_clock_went_back = posts_of(&world, "a").await.unwrap();
    assert_eq!(after_the_clock_went_back.value, 40);
}

#[tokio::test]
async fn records_everything_or_nothing() {
    let world = three_mods().await;
    let unknown_mod = vec![reading("a", 1), reading("nope", 2)];
    let refused = world.service.record_mod_posts(unknown_mod).await;
    assert!(matches!(refused, Err(CoreError::ModNotFound(_))));
    let too_many = vec![reading("a", 1), reading("b", (1 << 53) + 1)];
    let refused = world.service.record_mod_posts(too_many).await;
    assert!(matches!(refused, Err(CoreError::InvalidInput(_))));
    assert_eq!(posts_of(&world, "a").await, None);
}
