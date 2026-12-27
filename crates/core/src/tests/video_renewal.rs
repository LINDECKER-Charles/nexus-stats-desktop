//! A refusal that is not the end of an access, and what is left of a channel that is erased.

use super::support::AUTHOR;
use super::video_scheduling::Studios;
use super::video_support::{FIRST, Studio, counts, link, remote_video};
use crate::domain::Platform;
use crate::error::{CoreError, ErrorCode};

const YOUTUBE: Platform = Platform::Youtube;
const REFUSED: fn() -> CoreError = || CoreError::PlatformRefused("invalid_grant".to_owned());

async fn error(studio: &Studio) -> Option<ErrorCode> {
    let channel = studio.world.service.channel(YOUTUBE).await.unwrap();
    channel.last_error.map(|error| error.code)
}

#[tokio::test]
async fn a_token_that_is_out_of_date_is_not_a_lost_access() {
    let studio = Studio::new().await;
    studio.youtube().refusals = 1;
    studio.read_at(FIRST).await;
    assert_eq!(error(&studio).await, None);

    studio.youtube().refusals = 2;
    let refused = studio.try_read_at("2026-03-12T12:00:00Z").await;
    assert!(matches!(refused, Err(CoreError::PlatformRefused(_))));
    assert_eq!(error(&studio).await, Some(ErrorCode::PlatformRefused));
}

#[tokio::test]
async fn an_access_that_works_again_is_not_erased_whatever_the_time() {
    let studio = Studio::new().await;
    studio.follow("v1", &["a"]).await;
    studio.read_at(FIRST).await;
    studio.youtube().token_error = Some(REFUSED);
    drop(studio.try_read_at("2026-03-12T12:00:00Z").await);
    assert_eq!(error(&studio).await, Some(ErrorCode::PlatformRefused));

    studio.youtube().token_error = None;
    studio.read_at("2026-06-01T12:00:00Z").await;
    assert_eq!(error(&studio).await, None);
    assert_eq!(studio.overview().await.videos.len(), 1);
    assert!(studio.youtube().forgotten.is_empty());
}

#[tokio::test]
async fn nothing_can_be_read_in_the_files_after_a_disconnection() {
    const TITLE: &str = "A title that only its author knows";
    let studio = Studio::new().await;
    let mut secret = remote_video("v9", counts(1, 1, 1));
    secret.title = TITLE.to_owned();
    studio.youtube().videos.push(secret);
    studio.read_at(FIRST).await;
    assert!(studio.world.files_contain(TITLE));
    let service = &studio.world.service;
    service.forget_channel(YOUTUBE).await.unwrap();
    assert!(!studio.world.files_contain(TITLE));
}

#[tokio::test]
async fn a_channel_that_fails_is_not_asked_again_at_each_change() {
    let studios = Studios::new().await;
    let service = studios.running.profiles.service(AUTHOR).await.unwrap();
    studios.videos.read_followed(AUTHOR).await;
    assert!(readings(&studios).is_empty(), "nothing is awaited");

    studios.videos.read(AUTHOR).await.unwrap();
    let id = service.video_library().await.unwrap()[0].reference.id;
    service.follow_videos(vec![link(id, &[])]).await.unwrap();
    readings(&studios);
    studios.connections.on(YOUTUBE).remote().videos_error =
        Some(|| CoreError::Network("timed out".to_owned()));
    studios.videos.read_followed(AUTHOR).await;
    studios.videos.read_followed(AUTHOR).await;
    assert_eq!(readings(&studios), [AUTHOR]);

    studios.connections.on(YOUTUBE).remote().videos_error = None;
    studios.installation.clock.set("2026-03-10T12:02:00Z");
    studios.videos.read_followed(AUTHOR).await;
    studios.videos.read_followed(AUTHOR).await;
    assert_eq!(readings(&studios), [AUTHOR], "then its figures are known");
}

fn readings(studios: &Studios) -> Vec<u32> {
    std::mem::take(&mut studios.connections.on(YOUTUBE).remote().readings)
}
