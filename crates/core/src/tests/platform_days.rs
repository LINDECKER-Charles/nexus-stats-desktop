//! What the videos of each platform did on a day, in the daily summary.

use super::support::{World, at, day};
use super::video_support::{FIRST, Studio, counts};
use crate::domain::{
    CounterOfDay, CounterReading, CounterTotal, DailyVideo, Platform, PlatformDay, VideoChanges,
};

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
async fn video_rows_keep_the_original_totals_and_platform_gains() {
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

async fn only_video(studio: &Studio, on: &str) -> DailyVideo {
    let summary = studio.world.service.daily_summary(day(on)).await.unwrap();
    let [video] = summary.videos.try_into().unwrap();
    video
}

#[tokio::test]
async fn daily_changes_are_signed_and_platform_reports_take_precedence_per_counter() {
    let studio = Studio::new().await;
    studio.follow("v1", &["a", "b"]).await;
    studio.read_at(FIRST).await;
    studio.see(NEXT_DAY, "v1", counts(1_100, 8, 1)).await;
    studio.youtube().gain("v1", "2026-03-11", 41);
    studio.read_at("2026-03-12T12:00:00Z").await;

    let first = only_video(&studio, "2026-03-10").await;
    assert_eq!(first.periods[0].gained, VideoChanges::default());
    assert!(!first.periods[0].observed);
    assert_eq!(
        first.periods[1].gained.views, None,
        "published before the week"
    );
    assert_eq!(
        first.periods[2].gained.views,
        Some(1_000),
        "published within the month"
    );

    let video = only_video(&studio, "2026-03-11").await;
    assert_eq!(video.mods.len(), 2);
    let [today, week, month] = video.periods.try_into().unwrap();
    assert_eq!([today.days, week.days, month.days], [1, 7, 30]);
    assert_eq!(
        today.gained,
        VideoChanges {
            views: Some(41),
            likes: Some(-2),
            comments: Some(0)
        }
    );
    assert!(today.observed);
    assert!(!today.partial.likes);
    assert_eq!(week.gained, today.gained);
    assert!(week.partial.views && week.partial.likes && week.partial.comments);
    assert_eq!(month.gained.views, Some(1_041));
    assert!(!month.partial.views);
}

#[tokio::test]
async fn an_interval_can_cover_a_week_but_cannot_be_attributed_to_its_last_day() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.read_at(FIRST).await;
    studio
        .see("2026-03-17T12:00:00Z", "v1", counts(1_060, 12, 0))
        .await;
    let video = only_video(&studio, "2026-03-17").await;
    let [today, week, _] = video.periods.try_into().unwrap();
    assert_eq!(today.gained, VideoChanges::default());
    assert!(!today.observed);
    assert_eq!(
        week.gained,
        VideoChanges {
            views: Some(60),
            likes: Some(2),
            comments: Some(-1)
        }
    );
    assert!(week.observed && !week.partial.views);

    studio.world.clock.set("2026-03-18T12:00:00Z");
    let later = only_video(&studio, "2026-03-18").await;
    assert_eq!(later.read_on, Some(day("2026-03-17")));
    assert_eq!(later.periods[0].gained.views, None);
    assert_eq!(
        later.periods[1].gained.views, None,
        "baseline is now outside the week"
    );
}

#[tokio::test]
async fn platform_days_before_mod_tracking_are_browsable_and_never_counted_twice() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.youtube().gain("v1", "2026-03-08", 12);
    studio.read_at(FIRST).await;

    let early = studio
        .world
        .service
        .daily_summary(day("2026-03-08"))
        .await
        .unwrap();
    assert_eq!(early.first_day, day("2026-03-08"));
    assert!(!early.observed, "mods were not read");
    let report = early.videos[0].periods[0];
    assert_eq!(report.gained.views, Some(12));
    assert!(!report.observed && !report.partial.views);
    assert_eq!(report.gained.likes, None);

    let video = only_video(&studio, "2026-03-10").await;
    let month = video.periods[2];
    assert_eq!(
        month.gained.views,
        Some(12),
        "do not add the first total to the report"
    );
    assert!(month.partial.views);
    assert_eq!(month.gained.likes, Some(10));
    assert!(!month.partial.likes);
}

#[tokio::test]
async fn local_publication_and_the_platform_calendar_can_differ() {
    let studio = Studio::in_zone("CET-1").await;
    studio.follow("v1", &[]).await;
    studio.youtube().get("v1").published_at = at("2026-03-09T23:30:00Z");
    studio.youtube().gain("v1", "2026-03-09", 32);
    studio.read_at(FIRST).await;

    let early = only_video(&studio, "2026-03-09").await;
    assert_eq!(early.published_on, day("2026-03-10"));
    assert_eq!(early.periods[0].gained.views, Some(32));
    assert_eq!(early.periods[0].gained.likes, None);
    assert!(!early.periods[0].observed);

    let video = only_video(&studio, "2026-03-10").await;
    assert_eq!(video.periods[0].gained.views, None);
    assert_eq!(video.periods[0].gained.likes, Some(10));
    assert!(video.periods[0].observed);
    assert_eq!(video.periods[1].gained.views, Some(32));
    assert!(video.periods[1].partial.views);
    assert!(!video.periods[1].partial.likes);
}

#[tokio::test]
async fn a_month_uses_exactly_thirty_days_and_the_preceding_reading() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.read_at(FIRST).await;
    studio
        .see("2026-04-09T12:00:00Z", "v1", counts(1_450, 8, 1))
        .await;
    let video = only_video(&studio, "2026-04-09").await;
    assert_eq!(video.periods[2].gained.views, Some(450));
    assert!(!video.periods[2].partial.views);
    studio.world.clock.set("2026-04-10T12:00:00Z");
    let later = only_video(&studio, "2026-04-10").await;
    assert_eq!(later.periods[2].gained.views, None);
}
