use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, Request, ResponseTemplate};

use super::support::{ACCESS_TOKEN, Stage, google_error, ok, secret, youtube_channel};
use crate::domain::{Platform, VideoCounts, Visibility};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteVideo};
use crate::tests::support::at;

async fn videos(stage: &Stage) -> CoreResult<Vec<RemoteVideo>> {
    let reader = stage.accesses.reader(Platform::Youtube);
    reader.videos(&secret(ACCESS_TOKEN)).await
}

fn parameter(request: &Request, name: &str) -> Option<String> {
    let mut pairs = request.url.query_pairs();
    pairs.find_map(|(key, value)| (key == name).then(|| value.into_owned()))
}

fn item(id: &str) -> Value {
    json!({ "contentDetails": { "videoId": id } })
}

fn video(id: &str) -> Value {
    json!({
        "id": id,
        "snippet": { "publishedAt": "2026-01-02T03:04:05Z", "title": id, "description": "" },
        "status": { "privacyStatus": "public" },
        "statistics": { "viewCount": "1", "likeCount": "0", "commentCount": "0" }
    })
}

/// Pages of 50 uploads, out of `count`, whose total changes on the first reading if `moves`.
async fn uploads(stage: &Stage, count: usize, moves: bool) {
    let calls = AtomicUsize::new(0);
    Mock::given(method("GET"))
        .and(path("/data/playlistItems"))
        .and(query_param("playlistId", "UUsome"))
        .and(query_param("maxResults", "50"))
        .respond_with(move |request: &Request| {
            let start: usize = parameter(request, "pageToken")
                .map_or(0, |token| token.trim_start_matches('p').parse().unwrap());
            let call = calls.fetch_add(1, Ordering::SeqCst);
            let end = (start + 50).min(count);
            let ids = (start..end).map(|index| item(&format!("v{index}")));
            let total = if moves && call == 0 { count + 1 } else { count };
            let mut page = json!({
                "items": ids.collect::<Vec<_>>(), "pageInfo": { "totalResults": total }
            });
            if end < count {
                page["nextPageToken"] = json!(format!("p{end}"));
            }
            ok(&page)
        })
        .mount(&stage.server)
        .await;
}

/// Knows every video but `lost`.
async fn details(stage: &Stage, lost: &'static str) {
    Mock::given(method("GET"))
        .and(path("/data/videos"))
        .respond_with(move |request: &Request| {
            let ids = parameter(request, "id").unwrap();
            let ids: Vec<_> = ids.split(',').filter(|id| *id != lost).collect();
            assert!(ids.len() <= 50);
            ok(&json!({ "items": ids.into_iter().map(video).collect::<Vec<_>>() }))
        })
        .mount(&stage.server)
        .await;
}

#[tokio::test]
async fn reads_the_channel_with_the_token_in_a_header() {
    let stage = Stage::new().await;
    Mock::given(method("GET"))
        .and(path("/data/channels"))
        .and(query_param("mine", "true"))
        .and(header(
            "Authorization",
            format!("Bearer {ACCESS_TOKEN}").as_str(),
        ))
        .respond_with(youtube_channel())
        .mount(&stage.server)
        .await;
    let reader = stage.accesses.reader(Platform::Youtube);
    let channel = reader.channel(&secret(ACCESS_TOKEN)).await.unwrap();
    assert_eq!(channel.external_id, "UCsome");
    assert_eq!(channel.name, "Some Channel");
    assert_eq!(channel.url, "https://www.youtube.com/channel/UCsome");
    assert_eq!(channel.followers, Some(1_230));
}

#[tokio::test]
async fn hides_a_number_of_subscribers_that_is_hidden() {
    let stage = Stage::new().await;
    let channel = json!({ "items": [{
        "id": "UCsome", "snippet": { "title": "Some Channel" },
        "statistics": { "subscriberCount": "1230", "hiddenSubscriberCount": true },
        "contentDetails": { "relatedPlaylists": { "uploads": "UUsome" } }
    }] });
    stage.answers("GET", "/data/channels", ok(&channel)).await;
    let reader = stage.accesses.reader(Platform::Youtube);
    let channel = reader.channel(&secret(ACCESS_TOKEN)).await.unwrap();
    assert_eq!(channel.followers, None);
}

#[tokio::test]
async fn reads_every_page_of_uploads() {
    let stage = Stage::new().await;
    stage
        .answers("GET", "/data/channels", youtube_channel())
        .await;
    uploads(&stage, 120, false).await;
    details(&stage, "").await;
    let videos = videos(&stage).await.unwrap();
    let expected: Vec<_> = (0..120).map(|index| format!("v{index}")).collect();
    let ids: Vec<_> = videos.into_iter().map(|video| video.external_id).collect();
    assert_eq!(ids, expected);
    assert_eq!(stage.requests("/data/playlistItems").await.len(), 3);
    assert_eq!(stage.requests("/data/videos").await.len(), 3);
}

#[tokio::test]
async fn reads_the_list_again_when_it_moves_meanwhile() {
    let stage = Stage::new().await;
    stage
        .answers("GET", "/data/channels", youtube_channel())
        .await;
    uploads(&stage, 60, true).await;
    details(&stage, "").await;
    assert_eq!(videos(&stage).await.unwrap().len(), 60);
    assert_eq!(stage.requests("/data/playlistItems").await.len(), 4);
}

#[tokio::test]
async fn asks_twice_before_leaving_a_video_out() {
    let stage = Stage::new().await;
    stage
        .answers("GET", "/data/channels", youtube_channel())
        .await;
    uploads(&stage, 3, false).await;
    details(&stage, "v1").await;
    let ids: Vec<_> = videos(&stage).await.unwrap();
    let ids: Vec<_> = ids.iter().map(|video| video.external_id.as_str()).collect();
    assert_eq!(ids, ["v0", "v2"]);
    let asked = stage.requests("/data/videos").await;
    assert_eq!(parameter(&asked[1], "id").as_deref(), Some("v1"));
}

#[tokio::test]
async fn keeps_unknown_counters_apart_from_zero() {
    let stage = Stage::new().await;
    stage
        .answers("GET", "/data/channels", youtube_channel())
        .await;
    uploads(&stage, 1, false).await;
    let answer = json!({ "items": [{
        "id": "v0",
        "snippet": {
            "publishedAt": "2026-01-02T03:04:05Z", "title": "Some video", "description": "About",
            "thumbnails": {
                "default": { "url": "https://i.ytimg.com/vi/v0/default.jpg", "width": 120 },
                "high": { "url": "https://i.ytimg.com/vi/v0/hqdefault.jpg", "width": 480 },
                "maxres": { "url": "https://example.com/v0.jpg", "width": 1280 },
                "standard": { "url": "http://i.ytimg.com/vi/v0/sd.jpg", "width": 640 }
            }
        },
        "status": { "privacyStatus": "unlisted" },
        "statistics": { "viewCount": "5000000000", "favoriteCount": "0" }
    }] });
    stage.answers("GET", "/data/videos", ok(&answer)).await;
    let video = videos(&stage).await.unwrap().remove(0);
    let expected = RemoteVideo {
        external_id: "v0".to_owned(),
        url: "https://www.youtube.com/watch?v=v0".to_owned(),
        title: "Some video".to_owned(),
        description: "About".to_owned(),
        thumbnail_url: Some("https://i.ytimg.com/vi/v0/hqdefault.jpg".to_owned()),
        visibility: Visibility::Unlisted,
        published_at: at("2026-01-02T03:04:05Z"),
        counts: VideoCounts {
            views: Some(5_000_000_000),
            likes: None,
            comments: None,
        },
    };
    assert_eq!(video, expected);
}

#[tokio::test]
async fn fails_rather_than_returning_an_incomplete_list() {
    let stage = Stage::new().await;
    stage
        .answers("GET", "/data/channels", youtube_channel())
        .await;
    let page = json!({ "items": [item("v0")], "nextPageToken": "same" });
    stage.answers("GET", "/data/playlistItems", ok(&page)).await;
    let error = videos(&stage).await.unwrap_err();
    assert!(
        matches!(error, CoreError::PlatformUnavailable(_)),
        "{error}"
    );
}

#[tokio::test]
async fn takes_a_missing_playlist_for_empty_only_without_a_public_video() {
    for (public, empty) in [("0", true), ("3", false)] {
        let stage = Stage::new().await;
        let channel = json!({ "items": [{
            "id": "UCsome", "snippet": { "title": "Some Channel" },
            "statistics": { "videoCount": public },
            "contentDetails": { "relatedPlaylists": { "uploads": "UUsome" } }
        }] });
        stage.answers("GET", "/data/channels", ok(&channel)).await;
        let missing = google_error(404, "playlistNotFound");
        stage.answers("GET", "/data/playlistItems", missing).await;
        let list = videos(&stage).await.ok();
        assert_eq!(list, empty.then(Vec::new), "{public}");
    }
}

/// Each answer, the code it becomes, and what its message says.
fn failures() -> Vec<(ResponseTemplate, &'static str, &'static str)> {
    let disabled = json!({ "error": { "code": 403, "details": [
        { "@type": "type.googleapis.com/google.rpc.ErrorInfo", "reason": "SERVICE_DISABLED" }
    ] } });
    let disabled = ResponseTemplate::new(403).set_body_json(disabled);
    let limited = google_error(429, "other").insert_header("Retry-After", "30");
    vec![
        (google_error(401, "authError"), "platformRefused", ""),
        (google_error(403, "quotaExceeded"), "rateLimited", ""),
        (google_error(403, "rateLimitExceeded"), "rateLimited", ""),
        (limited, "rateLimited", ""),
        (
            google_error(403, "accessNotConfigured"),
            "platformUnavailable",
            "'YouTube Data API v3'",
        ),
        (disabled, "platformUnavailable", "'YouTube Data API v3'"),
        (
            google_error(403, "forbidden"),
            "platformUnavailable",
            "(forbidden)",
        ),
        (
            google_error(403, "a reason: 'odd'"),
            "platformUnavailable",
            "HTTP 403 Forbidden",
        ),
        (
            google_error(503, "backendError"),
            "platformUnavailable",
            "(backendError)",
        ),
        (ResponseTemplate::new(502), "platformUnavailable", "502"),
        (ResponseTemplate::new(302), "platformUnavailable", "302"),
        (
            ResponseTemplate::new(200).set_body_string("<html>"),
            "platformUnavailable",
            "",
        ),
        (ok(&json!({})), "platformUnavailable", "no channel"),
    ]
}

#[tokio::test]
async fn tells_a_refusal_from_a_passing_failure() {
    for (answer, code, message) in failures() {
        let stage = Stage::new().await;
        stage.answers("GET", "/data/channels", answer).await;
        let error = videos(&stage).await.unwrap_err();
        assert_eq!(json!(error.code()), code, "{error}");
        assert!(error.to_string().contains(message), "{error}");
        assert!(!error.to_string().contains("odd"), "{error}");
    }
}
