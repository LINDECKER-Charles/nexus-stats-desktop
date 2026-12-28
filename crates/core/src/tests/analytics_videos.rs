//! Gains of the videos in the analytics screen: those the platform gave, never computed.

use super::analytics::{last_days, of_scope};
use super::support::day;
use super::video_support::{Studio, counts, remote_video};
use crate::domain::{
    AnalyticsPeriod, AnalyticsScope, Granularity, Platform, VideoCounts, VideoGainPoint, VideoGains,
};

const LATER: &str = "2026-03-12T12:00:00Z";

/// `v1` about `a`, `v2` about `b`, `v3` about no mod; the platform gave days until the ninth.
async fn studio() -> Studio {
    let studio = Studio::new().await;
    studio
        .youtube()
        .videos
        .push(remote_video("v3", counts(300, 3, 0)));
    studio.read_at("2026-03-10T13:00:00Z").await;
    for (video, mods) in [("v1", &["a"][..]), ("v2", &["b"]), ("v3", &[])] {
        studio.follow(video, mods).await;
    }
    {
        let mut youtube = studio.youtube();
        youtube.gain("v1", "2026-03-08", 40);
        youtube.gain("v1", "2026-03-09", 10);
        youtube.gain("v2", "2026-03-09", 5);
        youtube.gain("v3", "2026-03-09", 7);
    }
    studio.read_at(LATER).await;
    studio
}

async fn youtube(studio: &Studio, period: AnalyticsPeriod, scope: AnalyticsScope) -> VideoGains {
    let analytics = of_scope(&studio.world, period, scope).await;
    let [youtube] = analytics.videos.as_slice() else {
        panic!("{:?}", analytics.videos);
    };
    youtube.clone()
}

fn points(gains: &VideoGains, granularity: Granularity) -> Vec<VideoGainPoint> {
    let series = gains.series.iter().find(|it| it.granularity == granularity);
    series.map(|it| it.points.clone()).unwrap_or_default()
}

fn views(points: &[VideoGainPoint]) -> Vec<(String, Option<u64>, bool)> {
    points
        .iter()
        .map(|point| {
            (
                point.range.first.to_string(),
                point.gained.views,
                point.incomplete,
            )
        })
        .collect()
}

#[tokio::test]
async fn there_is_no_video_without_a_channel() {
    let studio = Studio::new().await;
    studio
        .world
        .service
        .forget_channel(Platform::Youtube)
        .await
        .unwrap();
    let analytics = of_scope(&studio.world, last_days(7), AnalyticsScope::All).await;
    assert!(analytics.videos.is_empty());
}

#[tokio::test]
async fn days_add_up_the_gains_the_platform_gave_from_the_first_one() {
    let studio = studio().await;
    let all = youtube(&studio, last_days(7), AnalyticsScope::All).await;
    assert_eq!((all.platform, all.videos), (Platform::Youtube, 3));
    assert_eq!(all.given_until, Some(day("2026-03-09")));
    assert_eq!(
        views(&points(&all, Granularity::Day)),
        [
            ("2026-03-08".to_owned(), Some(40), false),
            ("2026-03-09".to_owned(), Some(22), false),
            ("2026-03-10".to_owned(), None, true),
            ("2026-03-11".to_owned(), None, true),
            ("2026-03-12".to_owned(), None, true),
        ],
        "nothing before the first gain, and the days to come are not zero"
    );
    let likes = points(&all, Granularity::Day)
        .first()
        .map(|it| it.gained.likes);
    assert_eq!(likes, Some(None), "the platform gave no likes");
}

#[tokio::test]
async fn a_scope_keeps_the_videos_about_its_mods() {
    let studio = studio().await;
    let scope = AnalyticsScope::Mods {
        uids: vec!["b".to_owned()],
    };
    let of_b = youtube(&studio, last_days(7), scope).await;
    assert_eq!(of_b.videos, 1);
    assert_eq!(
        views(&points(&of_b, Granularity::Day))[0],
        ("2026-03-09".to_owned(), Some(5), false)
    );
}

#[tokio::test]
async fn a_week_adds_up_its_days_and_says_when_some_are_still_to_come() {
    let studio = studio().await;
    let all = youtube(&studio, last_days(28), AnalyticsScope::All).await;
    assert_eq!(
        views(&points(&all, Granularity::Week)),
        [
            ("2026-03-02".to_owned(), Some(40), false),
            ("2026-03-09".to_owned(), Some(22), true),
        ]
    );
}

#[tokio::test]
async fn videos_no_longer_followed_are_left_out() {
    let studio = studio().await;
    let id = studio.id("v3").await;
    let service = &studio.world.service;
    service.unfollow_videos(vec![id]).await.unwrap();
    let all = youtube(&studio, last_days(7), AnalyticsScope::All).await;
    assert_eq!(all.videos, 2);
    let ninth = points(&all, Granularity::Day)[1];
    assert_eq!(
        ninth.gained,
        VideoCounts {
            views: Some(15),
            ..VideoCounts::default()
        }
    );
}

#[tokio::test]
async fn nothing_is_drawn_before_the_platform_gives_a_day() {
    let studio = Studio::new().await;
    studio.follow("v1", &["a"]).await;
    studio.read_at(LATER).await;
    let all = youtube(&studio, last_days(7), AnalyticsScope::All).await;
    assert_eq!((all.videos, all.given_until), (1, None));
    assert!(all.series.is_empty());
}
