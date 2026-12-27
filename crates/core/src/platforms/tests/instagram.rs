use serde_json::{Value, json};
use wiremock::matchers::{header, method, path, path_regex, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::support::{LONG_TOKEN, Stage, instagram_account, instagram_error, ok, secret};
use crate::domain::{Platform, VideoCounts, Visibility};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteVideo};
use crate::tests::support::{at, day};

const MEDIA: &str = "/instagram/v27.0/me/media";

async fn videos(stage: &Stage) -> CoreResult<Vec<RemoteVideo>> {
    let reader = stage.accesses.reader(Platform::Instagram);
    reader.videos(&secret(LONG_TOKEN)).await
}

fn reel(id: &str) -> Value {
    json!({
        "id": id, "media_type": "VIDEO", "timestamp": "2026-01-02T03:04:05+0000",
        "permalink": format!("https://www.instagram.com/reel/{id}/?hl=fr"),
        "caption": "Some reel", "like_count": 3, "comments_count": 0
    })
}

fn views(value: u64) -> ResponseTemplate {
    ok(&json!({ "data": [{ "name": "views", "period": "lifetime",
        "values": [{ "value": value }], "id": "1/insights/views/lifetime" }] }))
}

async fn insights(server: &MockServer, id: &str, answer: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path(format!("/instagram/v27.0/{id}/insights")))
        .and(query_param("metric", "views"))
        .and(header(
            "Authorization",
            format!("Bearer {LONG_TOKEN}").as_str(),
        ))
        .respond_with(answer)
        .mount(server)
        .await;
}

#[tokio::test]
async fn reads_the_account_in_both_documented_forms() {
    let alone = json!({ "user_id": "17841400000000001", "username": "some.author" });
    let listed = ok(&json!({ "data": [alone] }));
    for (answer, followers) in [(instagram_account(), Some(77)), (listed, None)] {
        let stage = Stage::new().await;
        stage.answers("GET", "/instagram/v27.0/me", answer).await;
        let reader = stage.accesses.reader(Platform::Instagram);
        let channel = reader.channel(&secret(LONG_TOKEN)).await.unwrap();
        assert_eq!(channel.external_id, "17841400000000001");
        assert_eq!(channel.name, "some.author");
        assert_eq!(channel.url, "https://www.instagram.com/some.author/");
        assert_eq!(channel.followers, followers);
    }
}

#[tokio::test]
async fn reads_the_videos_of_every_page_without_following_addresses() {
    let stage = Stage::new().await;
    Mock::given(method("GET"))
        .and(path(MEDIA))
        .respond_with(|request: &Request| {
            let mut pairs = request.url.query_pairs();
            if pairs.any(|(name, value)| name == "after" && value == "cursor") {
                return ok(&json!({ "data": [reel("3")], "paging": {
                    "cursors": { "before": "a", "after": "end" } } }));
            }
            let image = json!({ "id": "2", "media_type": "IMAGE",
                "timestamp": "2026-01-02T03:04:05+0000" });
            ok(&json!({ "data": [reel("1"), image], "paging": {
                "cursors": { "after": "cursor" }, "next": "https://example.com/?access_token=x"
            } }))
        })
        .mount(&stage.server)
        .await;
    insights(&stage.server, "1", views(40)).await;
    insights(&stage.server, "3", views(0)).await;
    let videos = videos(&stage).await.unwrap();
    let expected = RemoteVideo {
        external_id: "1".to_owned(),
        url: "https://www.instagram.com/reel/1/".to_owned(),
        title: "Some reel".to_owned(),
        description: "Some reel".to_owned(),
        thumbnail_url: None,
        visibility: Visibility::Public,
        published_at: at("2026-01-02T03:04:05Z"),
        counts: VideoCounts {
            views: Some(40),
            likes: Some(3),
            comments: Some(0),
        },
    };
    assert_eq!(videos[0], expected);
    assert_eq!(videos[1].external_id, "3");
    assert_eq!(videos[1].counts.views, Some(0));
    assert_eq!(videos.len(), 2);
}

#[tokio::test]
async fn leaves_views_out_when_they_are_refused() {
    let stage = Stage::new().await;
    let ids = ["1", "2", "3", "4", "5", "6"];
    let page = json!({ "data": ids.map(reel) });
    stage.answers("GET", MEDIA, ok(&page)).await;
    insights(&stage.server, "1", instagram_error(400, 100)).await;
    insights(&stage.server, "2", instagram_error(403, 10)).await;
    insights(&stage.server, "3", ok(&json!({ "data": [] }))).await;
    insights(&stage.server, "4", ResponseTemplate::new(500)).await;
    insights(&stage.server, "5", ok(&json!({ "odd": true }))).await;
    insights(&stage.server, "6", views(9)).await;
    let videos = videos(&stage).await.unwrap();
    let read: Vec<_> = videos.iter().map(|video| video.counts.views).collect();
    assert_eq!(read, [None, None, None, None, None, Some(9)]);
}

#[tokio::test]
async fn fails_when_views_are_out_of_reach() {
    for (answer, code) in [
        (instagram_error(400, 190), "platformRefused"),
        (instagram_error(400, 4), "rateLimited"),
        (instagram_error(400, 80_002), "rateLimited"),
    ] {
        let stage = Stage::new().await;
        stage
            .answers("GET", MEDIA, ok(&json!({ "data": [reel("1")] })))
            .await;
        insights(&stage.server, "1", answer).await;
        let error = videos(&stage).await.unwrap_err();
        assert_eq!(json!(error.code()), code);
    }
}

#[tokio::test]
async fn does_without_captions_and_hidden_likes() {
    let stage = Stage::new().await;
    let bare = json!({ "data": [{ "id": "1", "media_type": "VIDEO",
        "timestamp": "2026-01-02T03:04:05+0000",
        "permalink": "https://example.com/reel/1/", "comments_count": 2 }] });
    Mock::given(method("GET"))
        .and(path(MEDIA))
        .respond_with(move |request: &Request| {
            let mut pairs = request.url.query_pairs();
            if pairs.any(|(name, value)| name == "fields" && value.contains("caption")) {
                return instagram_error(400, 100);
            }
            ok(&bare)
        })
        .mount(&stage.server)
        .await;
    insights(&stage.server, "1", views(1)).await;
    let video = videos(&stage).await.unwrap().remove(0);
    assert_eq!(video.title, "Instagram, 2026-01-02");
    assert_eq!(video.description, "");
    assert_eq!(video.counts.likes, None);
    assert_eq!(video.url, "https://www.instagram.com/");
}

#[tokio::test]
async fn takes_the_first_line_of_the_caption_for_a_title() {
    let long = "é".repeat(150);
    let cut = format!("{}…", "é".repeat(99));
    for (caption, title) in [
        ("\n  My new mod \nhttps://example.com", "My new mod"),
        (&long, &cut),
    ] {
        let stage = Stage::new().await;
        let mut media = reel("1");
        media["caption"] = json!(caption);
        stage
            .answers("GET", MEDIA, ok(&json!({ "data": [media] })))
            .await;
        insights(&stage.server, "1", views(1)).await;
        let video = videos(&stage).await.unwrap().remove(0);
        assert_eq!(video.title, title);
        assert_eq!(video.description, caption);
    }
}

#[tokio::test]
async fn fails_rather_than_returning_an_incomplete_list() {
    let endless = json!({ "data": [reel("1")], "paging": {
        "cursors": { "after": "same" }, "next": "https://example.com/" } });
    let lost = json!({ "data": [reel("1")], "paging": { "next": "https://example.com/" } });
    let crowd: Vec<_> = (0..10_000).map(|id| reel(&id.to_string())).collect();
    for page in [endless, lost, json!({ "data": crowd })] {
        let stage = Stage::new().await;
        stage.answers("GET", MEDIA, ok(&page)).await;
        let error = videos(&stage).await.unwrap_err();
        assert!(
            matches!(error, CoreError::PlatformUnavailable(_)),
            "{error}"
        );
    }
}

#[tokio::test]
async fn limits_the_requests_made_at_once() {
    const DELAY_MS: u64 = 40;
    let stage = Stage::new().await;
    let page: Vec<_> = (0..12).map(|id| reel(&id.to_string())).collect();
    stage
        .answers("GET", MEDIA, ok(&json!({ "data": page })))
        .await;
    Mock::given(method("GET"))
        .and(path_regex("/insights$"))
        .respond_with(views(1).set_delay(std::time::Duration::from_millis(DELAY_MS)))
        .mount(&stage.server)
        .await;
    let started = std::time::Instant::now();
    assert_eq!(videos(&stage).await.unwrap().len(), 12);
    // Four at once make three rounds.
    assert!(started.elapsed().as_millis() >= u128::from(3 * DELAY_MS));
}

#[tokio::test]
async fn has_no_gains() {
    let stage = Stage::new().await;
    let reader = stage.accesses.reader(Platform::Instagram);
    let (from, to) = (day("2026-03-01"), day("2026-03-02"));
    let (token, ids) = (secret(LONG_TOKEN), ["1".to_owned()]);
    assert_eq!(reader.gains(&token, &ids, from, to).await.unwrap(), None);
}
