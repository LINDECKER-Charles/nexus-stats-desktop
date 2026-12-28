use serde_json::{Value, json};
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

use super::support::{ACCESS_TOKEN, Stage, ok, secret, tiktok_error, tiktok_user};
use crate::domain::{Platform, VideoCounts, Visibility};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteVideo};
use crate::tests::support::at;

const LIST: &str = "/tiktok/v2/video/list/";
type Kind = fn(&CoreError) -> bool;
const USER: &str = "/tiktok/v2/user/info/";

async fn videos(stage: &Stage) -> CoreResult<Vec<RemoteVideo>> {
    let reader = stage.accesses.reader(Platform::Tiktok);
    reader.videos(&secret(ACCESS_TOKEN)).await
}

fn video(id: &str, title: &str, description: &str) -> Value {
    json!({
        "id": id, "title": title, "video_description": description, "create_time": 1_767_323_045,
        "share_url": format!("https://www.tiktok.com/@some.author/video/{id}?utm_source=x&_r=1"),
        "cover_image_url": cover(&format!("p16-sign-va.tiktokcdn.com/obj/{id}.jpeg")),
        "view_count": 1_200, "like_count": 30, "comment_count": 4
    })
}

fn cover(place: &str) -> String {
    format!("https://{place}?x-expires=1767344645&x-signature=s")
}

fn page(videos: &[Value], cursor: Option<i64>, has_more: bool) -> ResponseTemplate {
    ok(&json!({
        "data": { "videos": videos, "cursor": cursor, "has_more": has_more },
        "error": { "code": "ok", "message": "", "log_id": "1" }
    }))
}

/// Answers `answer` to a page asked from `cursor`.
async fn lists(stage: &Stage, cursor: Option<i64>, answer: ResponseTemplate) {
    let mut body = json!({ "max_count": 20 });
    if let Some(cursor) = cursor {
        body["cursor"] = cursor.into();
    }
    Mock::given(method("POST"))
        .and(path(LIST))
        .and(body_json(body))
        .and(header(
            "Authorization",
            format!("Bearer {ACCESS_TOKEN}").as_str(),
        ))
        .and(query_param(
            "fields",
            "id,title,video_description,create_time,share_url,cover_image_url,view_count,like_count,comment_count",
        ))
        .respond_with(answer)
        .expect(1..)
        .mount(&stage.server)
        .await;
}

#[tokio::test]
async fn reads_the_account_of_the_access() {
    let stage = Stage::new().await;
    stage.answers("GET", USER, tiktok_user()).await;
    let reader = stage.accesses.reader(Platform::Tiktok);
    let channel = reader.channel(&secret(ACCESS_TOKEN)).await.unwrap();
    assert_eq!(channel.external_id, "some-union-id");
    assert_eq!(channel.name, "Some Author");
    assert_eq!(channel.url, "https://www.tiktok.com/@some.author");
    assert_eq!(channel.followers, Some(321));
    let asked = &stage.requests(USER).await[0];
    let fields = asked.url.query_pairs().find(|(name, _)| name == "fields");
    assert_eq!(
        fields.unwrap().1,
        "open_id,union_id,display_name,username,follower_count"
    );

    stage.server.reset().await;
    let nameless = json!({ "data": { "user": { "open_id": "o", "username": "some.author" } },
        "error": { "code": "ok" } });
    stage.answers("GET", USER, ok(&nameless)).await;
    let channel = reader.channel(&secret(ACCESS_TOKEN)).await.unwrap();
    assert_eq!(channel.name, "some.author");
    assert_eq!(channel.external_id, "o");
    assert_eq!(channel.followers, None);
}

#[tokio::test]
async fn reads_every_page_back_in_time() {
    let stage = Stage::new().await;
    let first = [
        video("v2", "", "\n  Some caption\nmore"),
        video("v1", "Titled", ""),
    ];
    lists(&stage, None, page(&first, Some(1_767_000_000_000), true)).await;
    let last = [video("v1", "Titled", ""), video("v0", "", "")];
    lists(&stage, Some(1_767_000_000_000), page(&last, Some(1), false)).await;

    let videos = videos(&stage).await.unwrap();
    let titles: Vec<_> = videos.iter().map(|video| video.title.as_str()).collect();
    assert_eq!(titles, ["Some caption", "Titled", "TikTok, 2026-01-02"]);
    let first = &videos[0];
    assert_eq!(first.external_id, "v2");
    assert_eq!(first.url, "https://www.tiktok.com/@some.author/video/v2");
    assert_eq!(first.description, "\n  Some caption\nmore");
    let thumbnail = cover("p16-sign-va.tiktokcdn.com/obj/v2.jpeg");
    assert_eq!(first.thumbnail_url, Some(thumbnail));
    assert_eq!(first.visibility, Visibility::Public);
    assert_eq!(first.published_at, at("2026-01-02T03:04:05Z"));
    let counts = VideoCounts {
        views: Some(1_200),
        likes: Some(30),
        comments: Some(4),
    };
    assert_eq!(first.counts, counts);
    stage.server.verify().await;
}

#[tokio::test]
async fn opens_no_other_site_than_tiktok() {
    let stage = Stage::new().await;
    let mut elsewhere = video("v1", "a", "");
    elsewhere["share_url"] = json!("https://evil.example/@some.author/video/v1");
    let mut plain = video("v2", "b", "");
    plain["share_url"] = json!("http://www.tiktok.com/@some.author/video/v2");
    let mut missing = video("v3", "c", "");
    missing.as_object_mut().unwrap().remove("share_url");
    lists(
        &stage,
        None,
        page(&[elsewhere, plain, missing], None, false),
    )
    .await;
    let videos = videos(&stage).await.unwrap();
    assert!(
        videos
            .iter()
            .all(|video| video.url == "https://www.tiktok.com/")
    );
}

#[tokio::test]
async fn shows_covers_from_the_image_servers_of_tiktok_only() {
    let stage = Stage::new().await;
    let places = [
        ("v1", Some(cover("p19-common-sign.tiktokcdn-eu.com/a.jpeg"))),
        ("v2", Some(cover("p16-sign.tiktokcdn-us.com/a.jpeg"))),
        ("v3", Some(cover("evil.example/a.jpeg"))),
        ("v4", Some(cover("eviltiktokcdn.com/a.jpeg"))),
        (
            "v5",
            Some("http://p16-sign.tiktokcdn.com/a.jpeg".to_owned()),
        ),
        ("v6", None),
    ];
    let listed: Vec<_> = places
        .iter()
        .map(|(id, place)| {
            let mut listed = video(id, "a", "");
            listed["cover_image_url"] = json!(place);
            listed
        })
        .collect();
    lists(&stage, None, page(&listed, None, false)).await;
    let videos = videos(&stage).await.unwrap();
    let shown: Vec<_> = videos
        .iter()
        .map(|video| video.thumbnail_url.is_some())
        .collect();
    assert_eq!(shown, [true, true, false, false, false, false]);
}

#[tokio::test]
async fn a_list_that_would_never_end_is_incomplete() {
    for (cursor, has_more) in [(Some(5), true), (None, true)] {
        let stage = Stage::new().await;
        let answer = page(&[video("v1", "a", "")], cursor, has_more);
        stage.answers("POST", LIST, answer).await;
        let error = videos(&stage).await.unwrap_err();
        assert!(
            matches!(error, CoreError::PlatformUnavailable(_)),
            "{error}"
        );
    }
}

#[tokio::test]
async fn tells_a_refusal_from_a_failure() {
    let refused: Kind = |error| matches!(error, CoreError::PlatformRefused(_));
    let limited: Kind = |error| matches!(error, CoreError::RateLimited { .. });
    let failed: Kind = |error| matches!(error, CoreError::PlatformUnavailable(_));
    let cases = [
        (tiktok_error(401, "access_token_invalid"), refused, ""),
        (tiktok_error(401, "scope_not_authorized"), refused, ""),
        // A refusal with a success is still one.
        (tiktok_error(200, "access_token_invalid"), refused, ""),
        (tiktok_error(429, "rate_limit_exceeded"), limited, ""),
        (
            tiktok_error(400, "invalid_params"),
            failed,
            "invalid_params",
        ),
        (
            tiktok_error(500, "internal_error"),
            failed,
            "internal_error",
        ),
        (tiktok_error(400, "some_new_code"), failed, "HTTP 400"),
    ];
    for (answer, expected, told) in cases {
        let stage = Stage::new().await;
        stage.answers("GET", USER, answer.clone()).await;
        stage.answers("POST", LIST, answer).await;
        let reader = stage.accesses.reader(Platform::Tiktok);
        let channel = reader.channel(&secret(ACCESS_TOKEN)).await.unwrap_err();
        let listed = videos(&stage).await.unwrap_err();
        for error in [channel, listed] {
            assert!(expected(&error), "{error}");
            assert!(error.to_string().contains(told), "{error}");
            assert!(!error.to_string().contains("some_new_code"), "{error}");
        }
    }
}

#[tokio::test]
async fn gives_no_gains() {
    let stage = Stage::new().await;
    let reader = stage.accesses.reader(Platform::Tiktok);
    let day = "2026-03-01".parse().unwrap();
    let (token, ids) = (secret(ACCESS_TOKEN), ["v1".to_owned()]);
    let gains = reader.gains(&token, &ids, day, day).await;
    assert_eq!(gains.unwrap(), None);
    assert!(stage.server.received_requests().await.unwrap().is_empty());
}
