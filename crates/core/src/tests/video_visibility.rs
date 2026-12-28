//! Which videos are read: never the private ones, the unlisted ones unless the user leaves them out.

use super::profile_support::NOW;
use super::support::AUTHOR;
use super::video_scheduling::Studios;
use super::video_support::{FIRST, Studio, counts, remote_video};
use crate::domain::{Platform, Video, Visibility};

const YOUTUBE: Platform = Platform::Youtube;

/// Sorted: videos published the same day come in any order.
fn titles(library: &[Video]) -> Vec<&str> {
    let mut titles: Vec<_> = library
        .iter()
        .map(|it| it.reference.title.as_str())
        .collect();
    titles.sort_unstable();
    titles
}

async fn with_visibilities() -> Studio {
    let studio = Studio::new().await;
    {
        let mut youtube = studio.youtube();
        youtube.get("v1").visibility = Visibility::Unlisted;
        let mut private = remote_video("v3", counts(3_000, 30, 3));
        private.visibility = Visibility::Private;
        youtube.videos.push(private);
    }
    studio
}

#[tokio::test]
async fn private_videos_are_never_read() {
    let studio = with_visibilities().await;
    studio.read_at(FIRST).await;
    assert_eq!(titles(&studio.library().await), ["Video v1", "Video v2"]);
}

#[tokio::test]
async fn unlisted_videos_are_read_unless_the_user_leaves_them_out() {
    let studio = with_visibilities().await;
    studio.world.clock.set(FIRST);
    studio.read_with(YOUTUBE, false).await.unwrap();
    assert_eq!(titles(&studio.library().await), ["Video v2"]);
    studio.read_with(YOUTUBE, true).await.unwrap();
    assert_eq!(titles(&studio.library().await), ["Video v1", "Video v2"]);
}

#[tokio::test]
async fn a_followed_video_made_private_goes_like_a_removed_one() {
    let studio = Studio::new().await;
    studio.follow("v1", &["a"]).await;
    studio.read_at(FIRST).await;
    studio.youtube().get("v1").visibility = Visibility::Private;
    studio.read_at("2026-03-11T13:00:00Z").await;
    studio.read_at("2026-03-17T23:00:00Z").await;
    assert!(
        studio.video("v1").await.followed,
        "its history is not lost yet"
    );
    assert_eq!(studio.world.rows("video_stats"), 1);

    studio.read_at("2026-03-18T00:00:00Z").await;
    assert_eq!(titles(&studio.library().await), ["Video v2"]);
    assert_eq!(studio.world.rows("video_stats"), 0);
}

#[tokio::test]
async fn the_readings_follow_the_setting() {
    let studios = Studios::new().await;
    studios
        .connections
        .on(YOUTUBE)
        .remote()
        .get("v1")
        .visibility = Visibility::Unlisted;
    let profiles = &studios.running.profiles;
    let mut settings = profiles.settings();
    settings.follow_unlisted_videos = false;
    profiles.update_settings(settings).await.unwrap();

    studios.readings_at(NOW, YOUTUBE).await;
    let service = profiles.service(AUTHOR).await.unwrap();
    assert!(service.video_library().await.unwrap().is_empty());
}
