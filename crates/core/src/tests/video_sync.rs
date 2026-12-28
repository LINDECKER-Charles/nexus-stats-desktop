//! Synchronisation between separate profile databases, with independent video IDs.

use serde_json::{Value, json};

use super::support::{AUTHOR, OTHER_AUTHOR};
use super::video_support::{FIRST, Studio, counts, remote_channel, remote_video};
use crate::domain::{ActivityFilter, ActivitySubject, Platform, Visibility};
use crate::error::CoreError;

const YOUTUBE: Platform = Platform::Youtube;
const NEXT: &str = "2026-03-11T12:00:00Z";

async fn export(studio: &Studio) -> Vec<u8> {
    studio
        .world
        .service
        .export_videos_sync(AUTHOR, YOUTUBE)
        .await
        .unwrap()
}

async fn merge(studio: &Studio, bytes: &[u8], base: Option<&[u8]>) {
    studio
        .world
        .service
        .import_videos_sync(AUTHOR, YOUTUBE, bytes, base)
        .await
        .unwrap();
}

async fn populated() -> Studio {
    let source = Studio::new().await;
    source.follow("v1", &["a"]).await;
    source.youtube().gain("v1", "2026-03-08", 42);
    source.read_at(FIRST).await;
    source.youtube().channel.followers = Some(170);
    source.see(NEXT, "v1", counts(2_000, 15, 3)).await;
    source
}

#[tokio::test]
async fn maps_every_figure_and_event_to_the_local_id_without_duplicating_it() {
    let source = populated().await;
    let bytes = export(&source).await;
    let target = Studio::new().await;
    let service = &target.world.service;
    service.forget_channel(YOUTUBE).await.unwrap();
    service
        .replace_channel(YOUTUBE, &remote_channel("mine"))
        .await
        .unwrap();
    target.world.clock.set(NEXT);
    merge(&target, &bytes, None).await;
    merge(&target, &bytes, Some(&bytes)).await;
    assert_eq!(export(&target).await, bytes);
    let id = target.id("v1").await;
    assert_ne!(id, source.id("v1").await);
    let history = service.video_history(id).await.unwrap();
    assert_eq!(history.days[0].gained.unwrap().views, Some(42));
    assert_eq!(history.days.last().unwrap().totals, counts(2_000, 15, 3));
    let video = target.video("v1").await;
    assert_eq!(video.mods[0].uid, "a");
    let channel = service.channel(YOUTUBE).await.unwrap();
    assert_eq!(channel.followers.unwrap().value, 170);
    let events = target.world.feed(ActivityFilter::Videos).await;
    assert_eq!(events.len(), 2);
    assert!(
        events
            .iter()
            .all(|e| e.subject == ActivitySubject::Video(video.reference.clone()))
    );
    service.mark_activity_read().await.unwrap();
    merge(&source, &export(&target).await, Some(&bytes)).await;
    assert_eq!(source.world.service.unread_activity().await.unwrap(), 0);
    assert_eq!(export(&source).await, export(&target).await);
}

#[tokio::test]
async fn initial_union_then_removing_a_link_and_unfollowing_are_preserved() {
    let first = populated().await;
    let second = Studio::new().await;
    second.follow("v1", &["b"]).await;
    second.follow("v2", &["b"]).await;
    second.read_at(FIRST).await;
    second.world.clock.set(NEXT);
    let left = export(&first).await;
    let right = export(&second).await;
    merge(&first, &right, None).await;
    merge(&second, &left, None).await;
    let base = export(&first).await;
    assert_eq!(export(&second).await, base);
    assert_eq!(first.video("v1").await.mods.len(), 2);
    assert!(first.video("v2").await.followed);
    second.follow("v1", &["b"]).await;
    let service = &second.world.service;
    service
        .unfollow_videos(vec![second.id("v2").await])
        .await
        .unwrap();
    let changed = export(&second).await;
    merge(&first, &changed, Some(&base)).await;
    assert_eq!(first.video("v1").await.mods.len(), 1);
    assert!(!first.video("v2").await.followed);
    assert_eq!(first.world.rows("video_stats"), 2);
    assert_eq!(export(&first).await, changed);
}

#[tokio::test]
async fn another_channel_or_a_disconnected_one_cannot_be_restored_by_import() {
    let source = populated().await;
    let bytes = export(&source).await;
    let service = &source.world.service;
    assert!(
        service
            .export_videos_sync(OTHER_AUTHOR, YOUTUBE)
            .await
            .is_err()
    );
    service.forget_channel(YOUTUBE).await.unwrap();
    assert!(matches!(
        service.export_videos_sync(AUTHOR, YOUTUBE).await,
        Err(CoreError::NotConnected)
    ));
    assert!(matches!(
        service
            .import_videos_sync(AUTHOR, YOUTUBE, &bytes, None)
            .await,
        Err(CoreError::NotConnected)
    ));
    service
        .replace_channel(YOUTUBE, &remote_channel("elsewhere"))
        .await
        .unwrap();
    assert!(
        service
            .import_videos_sync(AUTHOR, YOUTUBE, &bytes, None)
            .await
            .is_err()
    );
    assert!(source.library().await.is_empty());
}

#[tokio::test]
async fn bad_packets_and_missing_mods_are_rejected_atomically() {
    let source = populated().await;
    let data: Value = serde_json::from_slice(&export(&source).await).unwrap();
    let target = Studio::new().await;
    target.world.clock.set(NEXT);
    let before = export(&target).await;
    for (field, value) in [
        ("/version", json!(5)),
        ("/member", json!(OTHER_AUTHOR)),
        ("/scope", json!("tiktok")),
        ("/videos/0/visibility", json!("private")),
        (
            "/videos/0/thumbnailUrl",
            json!("https://example.com/image.jpg"),
        ),
        ("/videos/0/stats/0/day", json!("2026-02-29")),
        ("/videos/0/stats/0/likes", json!(u64::MAX)),
        ("/videos/0/activity/0/kind/type", json!("alertTriggered")),
        ("/videos/0/modUids/0", json!("missing")),
        ("/videos/1", data["videos"][0].clone()),
    ] {
        let mut bad = data.clone();
        *bad.pointer_mut(field).unwrap() = value;
        let bytes = serde_json::to_vec(&bad).unwrap();
        let result = target
            .world
            .service
            .import_videos_sync(AUTHOR, YOUTUBE, &bytes, None)
            .await;
        assert!(result.is_err(), "{field}");
        assert_eq!(export(&target).await, before);
    }
}

#[tokio::test]
async fn a_video_removed_after_the_grace_period_cannot_be_resurrected_by_a_stale_peer() {
    let source = populated().await;
    let base = export(&source).await;
    let target = Studio::new().await;
    target.world.clock.set(NEXT);
    merge(&target, &base, None).await;
    source.youtube().get("v1").visibility = Visibility::Private;
    source.read_at("2026-03-12T12:00:00Z").await;
    source.read_at("2026-03-19T13:00:00Z").await;
    target.world.clock.set("2026-03-19T13:00:00Z");
    let updated = export(&source).await;
    merge(&source, &base, Some(&base)).await;
    merge(&target, &updated, Some(&base)).await;
    for pc in [&source, &target] {
        assert_eq!(pc.library().await.len(), 1);
        assert_eq!(pc.world.rows("video_stats"), 0);
        assert_eq!(pc.world.rows("video_gains"), 0);
        assert!(pc.world.feed(ActivityFilter::Videos).await.is_empty());
    }
}

#[tokio::test]
async fn tiktok_and_youtube_are_isolated_even_with_the_same_video_id() {
    let source = Studio::new().await;
    let tiktok = Platform::Tiktok;
    let channel = setup_tiktok(&source, tiktok).await;
    let data = source
        .world
        .service
        .export_videos_sync(AUTHOR, tiktok)
        .await
        .unwrap();
    let target = Studio::new().await;
    let before = export(&target).await;
    target
        .world
        .service
        .replace_channel(tiktok, &channel)
        .await
        .unwrap();
    target
        .world
        .service
        .import_videos_sync(AUTHOR, tiktok, &data, None)
        .await
        .unwrap();
    assert_eq!(
        target.video("tiktok").await.figures.views.unwrap().value,
        90
    );
    assert_eq!(export(&target).await, before);
}

async fn setup_tiktok(source: &Studio, tiktok: Platform) -> crate::platforms::RemoteChannel {
    let mut channel = remote_channel("owner");
    channel.url = "https://www.tiktok.com/@author".to_owned();
    {
        let mut remote = source.connections.on(tiktok).remote();
        remote.channel = channel.clone();
        let mut video = remote_video("v1", counts(90, 8, 1));
        video.url = "https://www.tiktok.com/@author/video/v1".to_owned();
        video.title = "Video tiktok".to_owned();
        remote.videos.push(video);
    }
    source.connect(tiktok).await;
    source.follow("tiktok", &["b"]).await;
    source.read(tiktok).await.unwrap();
    channel
}

#[tokio::test]
async fn revoked_access_cannot_be_extended_by_a_stale_snapshot() {
    let source = populated().await;
    let bytes = export(&source).await;
    source.youtube().token_error = Some(|| CoreError::PlatformRefused("offline".to_owned()));
    assert!(source.try_read_at(NEXT).await.is_err());
    let service = &source.world.service;
    assert!(matches!(
        service.export_videos_sync(AUTHOR, YOUTUBE).await,
        Err(CoreError::NotConnected)
    ));
    assert!(matches!(
        service
            .import_videos_sync(AUTHOR, YOUTUBE, &bytes, None)
            .await,
        Err(CoreError::NotConnected)
    ));
    assert!(service.channel(YOUTUBE).await.unwrap().erased_on.is_some());
}
