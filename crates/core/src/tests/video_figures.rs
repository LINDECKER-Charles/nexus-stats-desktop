//! Figures typed for the videos.

use super::support::{World, day};
use super::videos::{FIRST, NOW, SECOND, add, draft, figures, two_mods, video};
use crate::domain::{TypedGain, TypedTotal, VideoCounts, VideoDay, VideoReading};
use crate::error::CoreError;

async fn type_at(world: &World, now: &str, video_id: i64, counts: VideoCounts) {
    world.clock.set(now);
    let readings = vec![VideoReading { video_id, counts }];
    world.service.record_video_stats(readings).await.unwrap();
}

#[tokio::test]
async fn each_counter_is_compared_with_its_own_previous_number() {
    let world = two_mods().await;
    let mut first = draft(FIRST, &["a"]);
    first.counts = figures(Some(100), Some(10), None);
    let id = add(&world, first).await.id;
    type_at(
        &world,
        "2026-03-12T12:00:00Z",
        id,
        figures(None, Some(9), Some(3)),
    )
    .await;
    type_at(
        &world,
        "2026-03-14T12:00:00Z",
        id,
        figures(Some(150), None, Some(4)),
    )
    .await;

    let known = video(&world, id).await.figures;
    let gain = |amount, since| {
        Some(TypedGain {
            amount,
            since: day(since),
        })
    };
    let (views, likes) = (known.views.unwrap(), known.likes.unwrap());
    assert_eq!((views.value, views.gain), (150, gain(50, "2026-03-10")));
    assert_eq!(likes.day, day("2026-03-12"), "not typed since");
    assert_eq!((likes.value, likes.gain), (9, gain(-1, "2026-03-10")));
    let comments = known.comments.unwrap();
    assert_eq!((comments.value, comments.gain), (4, gain(1, "2026-03-12")));
}

#[tokio::test]
async fn typing_again_on_the_same_day_only_replaces_what_is_typed() {
    let world = two_mods().await;
    let id = add(&world, draft(FIRST, &["a"])).await.id;
    type_at(&world, NOW, id, figures(Some(100), Some(10), None)).await;
    type_at(&world, NOW, id, figures(Some(120), None, Some(0))).await;
    type_at(&world, "2026-03-11T12:00:00Z", id, VideoCounts::default()).await;
    let of_mod = world.service.mod_videos("a").await.unwrap();
    let expected = VideoDay {
        day: day("2026-03-10"),
        counts: figures(Some(120), Some(10), Some(0)),
    };
    assert_eq!(
        of_mod.videos[0].days,
        [expected],
        "nothing typed, no reading"
    );
}

#[tokio::test]
async fn a_batch_is_recorded_entirely_or_not_at_all() {
    let world = two_mods().await;
    let id = add(&world, draft(FIRST, &["a"])).await.id;
    let reading = |video_id| VideoReading {
        video_id,
        counts: figures(Some(1), None, None),
    };
    let mut absurd = reading(id);
    absurd.counts.likes = Some((1 << 53) + 1);
    for refused in [reading(99), absurd] {
        let batch = vec![reading(id), refused];
        let refused = world.service.record_video_stats(batch).await;
        assert!(matches!(refused, Err(CoreError::InvalidInput(_))));
    }
    assert_eq!(video(&world, id).await.figures.views, None);
}

#[tokio::test]
async fn totals_count_a_video_once_and_tell_what_is_unknown() {
    let world = two_mods().await;
    let mut shared = draft(FIRST, &["a", "b"]);
    shared.counts = figures(Some(100), None, None);
    add(&world, shared).await;
    add(&world, draft(SECOND, &["a"])).await;

    let total = |value, unknown| TypedTotal { value, unknown };
    let of_a = world.service.mod_videos("a").await.unwrap().totals;
    assert_eq!((of_a.videos, of_a.views), (2, total(Some(100), 1)));
    assert_eq!(of_a.likes, total(None, 2), "unknown is not zero");
    let of_b = world.service.mod_videos("b").await.unwrap().totals;
    assert_eq!((of_b.videos, of_b.views), (1, total(Some(100), 0)));
    let overview = world.service.social_overview().await.unwrap();
    assert_eq!(overview.totals, of_a, "not the sum of the mods");

    let unknown = world.service.mod_videos("nope").await;
    assert!(matches!(unknown, Err(CoreError::ModNotFound(_))));
}

#[tokio::test]
async fn a_number_typed_later_is_unknown_when_the_clock_goes_back() {
    let world = two_mods().await;
    let id = add(&world, draft(FIRST, &["a"])).await.id;
    type_at(
        &world,
        "2026-03-11T12:00:00Z",
        id,
        figures(Some(9), None, None),
    )
    .await;
    world.clock.set(NOW);
    assert_eq!(video(&world, id).await.figures.views, None);
}
