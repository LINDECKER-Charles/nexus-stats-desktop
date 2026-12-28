//! What the videos of each platform did on a day, in the daily summary.

use super::support::{World, day};
use super::video_support::{FIRST, Studio, counts};
use crate::domain::{CounterOfDay, CounterReading, CounterTotal, Platform, PlatformDay};

const NEXT_DAY: &str = "2026-03-11T12:00:00Z";

fn total(value: u64, unknown: u32) -> CounterTotal {
    CounterTotal {
        value: Some(value),
        unknown,
    }
}

async fn of_day(studio: &Studio, on: &str) -> PlatformDay {
    let summary = studio.world.service.daily_summary(day(on)).await.unwrap();
    let [youtube] = summary.platforms.as_slice() else {
        panic!("{:?}", summary.platforms);
    };
    youtube.clone()
}

/// `v1` and `v2` followed, read on the tenth then on the eleventh of March.
async fn read_two_days() -> Studio {
    let studio = Studio::new().await;
    for external_id in ["v1", "v2"] {
        studio.follow(external_id, &["a"]).await;
    }
    studio.read_at(FIRST).await;
    studio.youtube().channel.followers = Some(120);
    studio.see(NEXT_DAY, "v1", counts(1_100, 12, 1)).await;
    studio
}

#[tokio::test]
async fn there_is_no_platform_without_a_channel() {
    let world = World::new(FIRST);
    world.api.remote().add_mod("a", 1);
    world.track_and_sync().await;
    let summary = world.service.dashboard().await.unwrap().today;
    assert!(summary.platforms.is_empty());
}

#[tokio::test]
async fn a_channel_without_a_followed_video_has_no_figure() {
    let studio = Studio::new().await;
    let youtube = of_day(&studio, "2026-03-10").await;
    assert_eq!((youtube.platform, youtube.videos), (Platform::Youtube, 0));
    assert_eq!(youtube.views, CounterOfDay::default());
    assert_eq!((youtube.read_on, youtube.previous_on), (None, None));
}

#[tokio::test]
async fn totals_of_a_day_stand_next_to_those_of_the_day_before() {
    let studio = read_two_days().await;

    let first = of_day(&studio, "2026-03-10").await;
    assert_eq!(first.videos, 2);
    assert_eq!(first.views.total, total(3_000, 0));
    assert_eq!(first.views.previous, None, "nothing was read before");
    assert_eq!(
        (first.read_on, first.previous_on),
        (Some(day("2026-03-10")), None)
    );

    let next = of_day(&studio, "2026-03-11").await;
    let views = CounterOfDay {
        total: total(3_100, 0),
        previous: Some(total(3_000, 0)),
        gained: None,
    };
    assert_eq!(next.views, views, "no gain is computed from the totals");
    assert_eq!(next.likes.total, total(32, 0));
    assert_eq!(next.likes.previous, Some(total(30, 0)));
    assert_eq!(
        (next.read_on, next.previous_on),
        (Some(day("2026-03-11")), Some(day("2026-03-10")))
    );
}

#[tokio::test]
async fn a_day_without_a_reading_keeps_the_latest_totals() {
    let studio = read_two_days().await;
    studio.world.clock.set("2026-03-13T12:00:00Z");
    let later = of_day(&studio, "2026-03-13").await;
    assert_eq!(later.views.total, total(3_100, 0));
    assert_eq!(later.views.previous, Some(total(3_100, 0)));
    assert_eq!(
        (later.read_on, later.previous_on),
        (Some(day("2026-03-11")), Some(day("2026-03-11")))
    );
}

#[tokio::test]
async fn gains_of_a_day_are_those_the_platform_gives() {
    let studio = read_two_days().await;
    studio.youtube().gain("v1", "2026-03-10", 40);
    studio.youtube().gain("v2", "2026-03-10", 5);
    studio.read_at("2026-03-12T12:00:00Z").await;

    let tenth = of_day(&studio, "2026-03-10").await;
    assert_eq!(tenth.views.gained, Some(45), "added within the platform");
    assert_eq!(tenth.likes.gained, None, "it gave no likes");
    let eleventh = of_day(&studio, "2026-03-11").await;
    assert_eq!(eleventh.views.gained, None, "not given yet");
}

#[tokio::test]
async fn a_video_read_for_the_first_time_is_unknown_the_day_before() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.read_at(FIRST).await;
    studio.follow("v2", &[]).await;
    studio.read_at(NEXT_DAY).await;

    let next = of_day(&studio, "2026-03-11").await;
    assert_eq!(next.views.total, total(3_000, 0));
    assert_eq!(next.views.previous, Some(total(1_000, 1)));
}

#[tokio::test]
async fn videos_no_longer_followed_are_left_out() {
    let studio = read_two_days().await;
    let id = studio.id("v2").await;
    studio
        .world
        .service
        .unfollow_videos(vec![id])
        .await
        .unwrap();
    let next = of_day(&studio, "2026-03-11").await;
    assert_eq!(next.videos, 1);
    assert_eq!(next.views.total, total(1_100, 0));
}

#[tokio::test]
async fn followers_are_those_known_at_the_end_of_the_day() {
    let studio = read_two_days().await;
    let reading = |value, on: &str| CounterReading {
        value,
        day: day(on),
        previous: None,
    };
    let first = of_day(&studio, "2026-03-10").await;
    assert_eq!(first.followers, Some(reading(100, "2026-03-10")));
    let next = of_day(&studio, "2026-03-11").await.followers.unwrap();
    assert_eq!((next.value, next.day), (120, day("2026-03-11")));
    assert_eq!(next.previous.map(|it| it.value), Some(100));
}

#[tokio::test]
async fn video_rows_respect_the_selected_day_and_never_subtract_totals() {
    let studio = read_two_days().await;
    studio.youtube().gain("v1", "2026-03-10", 40);
    studio.read_at("2026-03-12T12:00:00Z").await;
    let service = &studio.world.service;
    let first = service.daily_summary(day("2026-03-10")).await.unwrap();
    let next = service.daily_summary(day("2026-03-11")).await.unwrap();
    assert_eq!(first.videos.len(), 2);
    let row = first
        .videos
        .iter()
        .find(|row| row.gained.views == Some(40))
        .unwrap();
    assert_eq!(row.totals.views, Some(1_000));
    assert_eq!(row.mods[0].uid, "a");
    let later = next
        .videos
        .iter()
        .find(|item| item.video.id == row.video.id)
        .unwrap();
    assert_eq!(later.totals.views, Some(1_100));
    assert_eq!(later.gained.views, None);
}
