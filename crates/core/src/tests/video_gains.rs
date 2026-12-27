//! Gains of each day, as the platform gives them.

use super::support::{at, day};
use super::video_access::meanwhile;
use super::video_support::{FIRST, Studio, counts, remote_video};
use crate::domain::{Platform, VideoDay};
use crate::error::CoreError;

async fn days(studio: &Studio, external_id: &str) -> Vec<VideoDay> {
    let id = studio.id(external_id).await;
    studio.world.service.video_history(id).await.unwrap().days
}

/// Videos and first day of the requests made since the last call.
fn requests(studio: &Studio) -> Vec<(Vec<String>, String)> {
    let requests = std::mem::take(&mut studio.youtube().gains_requests);
    let shortened = requests.into_iter().map(|(mut videos, from, _)| {
        videos.sort();
        (videos, from.to_string())
    });
    shortened.collect()
}

fn request(videos: &[&str], from: &str) -> (Vec<String>, String) {
    let videos = videos.iter().map(ToString::to_string).collect();
    (videos, from.to_owned())
}

#[tokio::test]
async fn only_followed_videos_are_asked_from_their_publication() {
    let studio = Studio::new().await;
    assert!(requests(&studio).is_empty(), "nothing is followed");
    studio.youtube().get("v2").published_at = at("2025-06-15T12:00:00Z");
    studio
        .youtube()
        .videos
        .push(remote_video("v3", counts(1, 1, 1)));
    for external_id in ["v1", "v2"] {
        studio.follow(external_id, &[]).await;
    }
    studio.read_at(FIRST).await;
    // The day before: at that time, it was still the fourteenth for some platforms.
    assert_eq!(requests(&studio), [request(&["v1", "v2"], "2025-06-14")]);
}

#[tokio::test]
async fn gains_are_asked_once_a_day_and_the_latest_days_again() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.youtube().gain("v1", "2026-03-07", 40);
    studio.read_at(FIRST).await;
    studio.read_at("2026-03-10T23:00:00Z").await;
    assert_eq!(requests(&studio), [request(&["v1"], "2026-02-28")]);

    studio.youtube().gains = None;
    studio.youtube().gain("v1", "2026-03-07", 44);
    studio.youtube().gain("v1", "2026-03-08", 9);
    studio.follow("v2", &[]).await;
    studio.read_at("2026-03-11T00:10:00Z").await;
    let expected = [
        request(&["v2"], "2026-02-28"),
        request(&["v1"], "2026-03-03"),
    ];
    assert_eq!(requests(&studio), expected);
    let gained: Vec<_> = days(&studio, "v1")
        .await
        .into_iter()
        .filter_map(|it| Some((it.day.to_string(), it.gained?.views?)))
        .collect();
    let revised = [("2026-03-07".to_owned(), 44), ("2026-03-08".to_owned(), 9)];
    assert_eq!(gained, revised, "corrected, and never added");

    // After two weeks without the application, nothing is missing.
    studio.read_at("2026-03-25T12:00:00Z").await;
    assert_eq!(requests(&studio), [request(&["v1", "v2"], "2026-03-04")]);
}

#[tokio::test]
async fn a_video_followed_again_during_a_reading_gets_all_its_past() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.read_at(FIRST).await;
    let id = studio.id("v1").await;
    studio.world.clock.set("2026-03-11T12:00:00Z");
    let service = &studio.world.service;
    let outcome = meanwhile(&studio, async {
        service.unfollow_videos(vec![id]).await.unwrap();
        studio.follow("v1", &[]).await;
    });
    outcome.await.unwrap();
    requests(&studio);
    studio.read_at("2026-03-11T12:30:00Z").await;
    assert_eq!(requests(&studio), [request(&["v1"], "2026-02-28")]);
}

#[tokio::test]
async fn a_clock_that_goes_back_does_not_stop_the_gains() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.read_at("2031-01-01T12:00:00Z").await;
    requests(&studio);
    studio.read_at("2026-03-20T12:00:00Z").await;
    assert_eq!(requests(&studio), [request(&["v1"], "2026-03-13")]);
}

#[tokio::test]
async fn a_platform_without_gains_is_not_an_error() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.read_at(FIRST).await;
    let days = days(&studio, "v1").await;
    assert_eq!(days.len(), 1);
    assert_eq!(days[0].gained, None);
}

#[tokio::test]
async fn gains_that_fail_do_not_cost_the_counters_and_are_asked_again() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.youtube().gain("v1", "2026-03-07", 40);
    studio.youtube().gains_error = Some(|| CoreError::RateLimited {
        retry_after_secs: Some(90),
    });
    let outcome = studio.read_at(FIRST).await;
    assert_eq!(outcome.retry_after_secs, Some(90));
    assert_eq!(studio.overview().await.channels[0].last_error, None);
    assert_eq!(days(&studio, "v1").await.len(), 1);

    studio.youtube().gains_error = None;
    studio.read_at("2026-03-10T12:30:00Z").await;
    assert_eq!(days(&studio, "v1").await[0].day, day("2026-03-07"));
    assert_eq!(requests(&studio).len(), 2);
}

#[tokio::test]
async fn an_access_refused_for_the_gains_is_refused_altogether() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    studio.youtube().gains_error = Some(|| CoreError::PlatformRefused("scope".to_owned()));
    let refused = studio.read(Platform::Youtube).await;
    assert!(matches!(refused, Err(CoreError::PlatformRefused(_))));
    assert_eq!(studio.world.rows("video_stats"), 0, "all or nothing");
}
