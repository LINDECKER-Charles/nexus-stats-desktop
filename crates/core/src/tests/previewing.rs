//! Looking up a link before the video is saved: the title is a help, never a condition.

use std::sync::Arc;

use super::profile_support::{Installation, NOW, Running};
use super::support::{AUTHOR, day};
use super::videos::draft;
use crate::domain::Platform;
use crate::error::CoreError;
use crate::nexus::RemoteVideo;

const LINK: &str = "https://youtu.be/a-b_C123456?si=tracking";
const CANONICAL: &str = "https://www.youtube.com/watch?v=a-b_C123456";

async fn started() -> (Installation, Running) {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    let running = Running::start(&installation, profiles).await;
    (installation, running)
}

fn found(title: &str, thumbnail: &str) -> RemoteVideo {
    RemoteVideo {
        title: title.to_owned(),
        thumbnail_url: Some(thumbnail.to_owned()),
    }
}

#[tokio::test]
async fn finds_the_title_of_a_youtube_video() {
    let (installation, running) = started().await;
    let picture = "https://i.ytimg.com/vi/a-b_C123456/hqdefault.jpg";
    installation.api.remote().video = Some(Ok(found(" Some title ", picture)));
    let preview = running.coordinator.preview_video(AUTHOR, LINK).await;
    let preview = preview.unwrap();
    assert_eq!(
        (preview.platform, preview.url.as_str()),
        (Platform::Youtube, CANONICAL)
    );
    assert_eq!(preview.title.as_deref(), Some("Some title"));
    assert_eq!(preview.thumbnail_url.as_deref(), Some(picture));
    assert_eq!(preview.known, None);
    let sent = std::mem::take(&mut installation.api.remote().video_requests);
    assert_eq!(sent, [CANONICAL], "nothing of what follows the link leaves");

    installation.api.remote().video = Some(Ok(found("x", "https://example.com/x.jpg")));
    let preview = running.coordinator.preview_video(AUTHOR, LINK).await;
    assert_eq!(preview.unwrap().thumbnail_url, None);
}

#[tokio::test]
async fn without_an_answer_the_title_is_left_to_the_user() {
    let (installation, running) = started().await;
    running.coordinator.sync_due().await;
    let failures: [fn() -> CoreError; 3] = [
        || CoreError::Network("offline".to_owned()),
        || CoreError::NexusUnavailable("invalid video".to_owned()),
        || CoreError::RateLimited {
            retry_after_secs: Some(3_600),
        },
    ];
    for failure in failures {
        installation.api.remote().video = Some(Err(failure));
        let preview = running.coordinator.preview_video(AUTHOR, LINK).await;
        let preview = preview.unwrap();
        assert_eq!((preview.url.as_str(), preview.title), (CANONICAL, None));
    }
    assert_eq!(installation.api.remote().video_requests.len(), 3);
    let next = running.coordinator.status(AUTHOR).next_sync_at.unwrap();
    assert!(
        next >= super::support::at("2026-03-10T13:00:00Z"),
        "the limit counts for the synchronisations too: {next}"
    );

    installation.clock.set("2026-03-10T12:30:00Z");
    let preview = running.coordinator.preview_video(AUTHOR, LINK).await;
    assert_eq!(preview.unwrap().title, None);
    let requests = installation.api.remote().video_requests.len();
    assert_eq!(requests, 3, "nothing is asked while the limit lasts");
    assert_eq!(running.coordinator.status(AUTHOR).next_sync_at, Some(next));
}

#[tokio::test]
async fn does_not_wait_forever_for_a_title() {
    let (installation, running) = started().await;
    *installation.api.video_gate.lock().unwrap() = Some(Arc::default());
    tokio::time::pause();
    let asked_at = tokio::time::Instant::now();
    let preview = running.coordinator.preview_video(AUTHOR, LINK).await;
    let preview = preview.unwrap();
    assert_eq!((preview.url.as_str(), preview.title), (CANONICAL, None));
    assert!(asked_at.elapsed().as_secs() < 10);
}

#[tokio::test]
async fn asks_nothing_when_there_is_nothing_to_learn() {
    let (installation, running) = started().await;
    let links = [
        (
            "tiktok.com/@some/video/7300000000000000001",
            Platform::Tiktok,
        ),
        ("instagram.com/reel/Cx-1_yZ", Platform::Instagram),
    ];
    for (link, platform) in links {
        let preview = running.coordinator.preview_video(AUTHOR, link).await;
        let preview = preview.unwrap();
        assert_eq!((preview.platform, preview.title), (platform, None));
    }
    let service = running.profiles.service(AUTHOR).await.unwrap();
    let mut known = draft("a-b_C123456", &[]);
    known.published_on = Some(day("2026-01-05"));
    let known = service.save_video(None, known).await.unwrap();
    let preview = running.coordinator.preview_video(AUTHOR, LINK).await;
    let preview = preview.unwrap();
    assert_eq!(preview.title.as_ref(), Some(&known.title));
    assert_eq!(preview.known, Some(known));

    for link in ["https://example.com/", "https://vm.tiktok.com/abc"] {
        assert!(
            running
                .coordinator
                .preview_video(AUTHOR, link)
                .await
                .is_err()
        );
    }
    assert!(installation.api.remote().video_requests.is_empty());
}
