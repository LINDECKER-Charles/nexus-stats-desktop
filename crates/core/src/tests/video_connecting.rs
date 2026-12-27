//! What happens once an access was given, and when it is taken back.

use std::sync::Arc;

use super::profile_support::{NOW, Told};
use super::support::{AUTHOR, Gate, OTHER_AUTHOR};
use super::video_scheduling::Studios;
use super::video_support::{counts, remote_channel, remote_video};
use crate::domain::Platform;
use crate::error::{CoreError, ErrorCode};

const YOUTUBE: Platform = Platform::Youtube;
const TIKTOK: Platform = Platform::Tiktok;
const DOWN: fn() -> CoreError = || CoreError::Network("timed out".to_owned());

#[tokio::test]
async fn a_new_channel_is_read_at_once() {
    let studios = Studios::new().await;
    let listed = vec![remote_video("t1", counts(1, 1, 1))];
    studios.connections.on(TIKTOK).remote().videos = listed;
    let remote = remote_channel("mine");
    let channel = studios.videos.connect(AUTHOR, TIKTOK, &remote).await;
    let channel = channel.unwrap();
    assert_eq!(channel.name, "Channel mine");
    assert!(channel.last_read_at.is_some());
    assert_eq!(studios.told(), [Told::Data(AUTHOR)]);
    let service = studios.running.profiles.service(AUTHOR).await.unwrap();
    assert_eq!(service.video_library().await.unwrap().len(), 1);
    assert_eq!(
        studios.readings_at(NOW, TIKTOK).await,
        [AUTHOR],
        "not due again"
    );
}

#[tokio::test]
async fn an_access_outlives_a_first_reading_that_fails() {
    let studios = Studios::new().await;
    studios.connections.on(TIKTOK).remote().videos_error = Some(DOWN);
    let remote = remote_channel("mine");
    let channel = studios.videos.connect(AUTHOR, TIKTOK, &remote).await;
    let error = channel.unwrap().last_error.unwrap();
    assert_eq!(error.code, ErrorCode::Network);
    assert!(studios.connections.on(TIKTOK).remote().forgotten.is_empty());
}

#[tokio::test]
async fn a_profile_removed_meanwhile_keeps_no_access() {
    let studios = Studios::new().await;
    studios.running.profiles.remove(AUTHOR).await.unwrap();
    let remote = remote_channel("mine");
    let connected = studios.videos.connect(AUTHOR, YOUTUBE, &remote).await;
    assert!(matches!(connected, Err(CoreError::NotTracking)));
    assert_eq!(studios.connections.on(YOUTUBE).remote().forgotten, [AUTHOR]);
}

#[tokio::test]
async fn disconnecting_erases_everything_of_that_profile_only() {
    let studios = Studios::new().await;
    studios.videos.read_due().await;
    studios.told();
    studios.videos.disconnect(AUTHOR, YOUTUBE).await.unwrap();
    assert_eq!(studios.told(), [Told::Data(AUTHOR)]);
    assert_eq!(studios.connections.on(YOUTUBE).remote().forgotten, [AUTHOR]);
    for (member_id, videos) in [(AUTHOR, 0), (OTHER_AUTHOR, 1)] {
        let service = studios.running.profiles.service(member_id).await.unwrap();
        assert_eq!(service.video_library().await.unwrap().len(), videos);
        let channels = service.connected_platforms().await.unwrap();
        assert_eq!(channels.len(), videos);
    }
}

#[tokio::test]
async fn a_disconnection_that_fails_can_be_tried_again() {
    let studios = Studios::new().await;
    studios.connections.on(YOUTUBE).remote().forget_error = Some(DOWN);
    let failed = studios.videos.disconnect(AUTHOR, YOUTUBE).await;
    assert!(matches!(failed, Err(CoreError::Network(_))));
    let service = studios.running.profiles.service(AUTHOR).await.unwrap();
    assert_eq!(service.connected_platforms().await.unwrap(), [YOUTUBE]);
    studios.connections.on(YOUTUBE).remote().forget_error = None;
    studios.videos.disconnect(AUTHOR, YOUTUBE).await.unwrap();
    assert!(service.connected_platforms().await.unwrap().is_empty());
}

#[tokio::test]
async fn the_client_goes_with_the_last_channel_that_uses_it() {
    let studios = Studios::new().await;
    let kept = || !studios.connections.on(YOUTUBE).remote().client_forgotten;
    studios.videos.disconnect(AUTHOR, YOUTUBE).await.unwrap();
    assert!(kept(), "the other profile uses it");
    studios.videos.forget(OTHER_AUTHOR).await.unwrap();
    let profiles = &studios.running.profiles;
    profiles.remove(OTHER_AUTHOR).await.unwrap();
    assert!(kept(), "only once the profile is gone");
    studios.videos.removed(OTHER_AUTHOR).await;
    assert!(!kept());
}

#[tokio::test]
async fn a_client_goes_with_a_channel_that_is_erased() {
    let studios = Studios::new().await;
    studios
        .videos
        .disconnect(OTHER_AUTHOR, YOUTUBE)
        .await
        .unwrap();
    let refused = || CoreError::PlatformRefused("invalid_grant".to_owned());
    studios.connections.on(YOUTUBE).remote().token_error = Some(refused);
    studios.readings_at("2026-03-20T12:00:00Z", YOUTUBE).await;
    assert!(!studios.connections.on(YOUTUBE).remote().client_forgotten);
    studios.readings_at("2026-04-20T12:00:00Z", YOUTUBE).await;
    assert!(studios.connections.on(YOUTUBE).remote().client_forgotten);
}

#[tokio::test]
async fn a_profile_whose_access_stays_is_not_to_be_removed() {
    let studios = Studios::new().await;
    studios.connections.on(YOUTUBE).remote().forget_error = Some(DOWN);
    assert!(studios.videos.forget(AUTHOR).await.is_err());

    // Without any access, a store that is out of order is in nobody's way.
    studios.connections.on(TIKTOK).remote().forget_error = Some(DOWN);
    studios.connections.on(YOUTUBE).remote().forget_error = None;
    studios.videos.forget(AUTHOR).await.unwrap();
}

#[tokio::test]
async fn nothing_waits_for_a_platform_that_is_slow_to_part() {
    let studios = Studios::new().await;
    let gate = Arc::new(Gate::default());
    studios.connections.on(YOUTUBE).remote().farewell = Some(Arc::clone(&gate));
    let videos = Arc::clone(&studios.videos);
    let leaving = tokio::spawn(async move { videos.disconnect(AUTHOR, YOUTUBE).await });
    gate.entered.notified().await;
    let service = studios.running.profiles.service(AUTHOR).await.unwrap();
    assert!(service.connected_platforms().await.unwrap().is_empty());
    assert_eq!(studios.told(), [Told::Data(AUTHOR)]);
    gate.leave.notify_one();
    leaving.await.unwrap().unwrap();
    assert_eq!(studios.connections.on(YOUTUBE).remote().withdrawn, 1);
}

#[tokio::test]
async fn a_connection_that_ends_after_the_removal_leaves_nothing() {
    let studios = Studios::new().await;
    studios
        .videos
        .disconnect(OTHER_AUTHOR, YOUTUBE)
        .await
        .unwrap();
    let profiles = &studios.running.profiles;
    profiles.remove(AUTHOR).await.unwrap();
    let mine = remote_channel("mine");
    let late = studios.videos.connect(AUTHOR, YOUTUBE, &mine).await;
    assert!(late.is_err());
    let youtube = studios.connections.on(YOUTUBE).remote();
    assert_eq!(youtube.forgotten.last(), Some(&AUTHOR));
    assert!(youtube.client_forgotten);
}
