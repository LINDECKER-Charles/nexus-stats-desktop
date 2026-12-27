use std::sync::Arc;

use futures_util::future::join_all;
use serde_json::{Value, json};
use wiremock::ResponseTemplate;

use super::support::{
    ACCESS_TOKEN, ALL_SCOPES, CLIENT_ID, CLIENT_SECRET, LONG_TOKEN, MEMBER, NOW, OTHER_MEMBER,
    REFRESH_TOKEN, RENEWED_TOKEN, Stage, google_token, instagram_error, ok,
};
use crate::domain::{AccessKind, Platform, PlatformAccess};
use crate::error::{CoreError, CoreResult};
use crate::platforms::Connections;

const GOOGLE_ACCESS: &str = "access/101/youtube";
const INSTAGRAM_ACCESS: &str = "access/101/instagram";
const RENEWAL: &str = "/instagram/refresh_access_token";

async fn token(stage: &Stage, platform: Platform) -> CoreResult<String> {
    let token = stage.accesses.token(MEMBER, platform).await?;
    Ok(token.expose().to_owned())
}

fn stored_google(client_id: &str, client_secret: &str) -> Value {
    json!({ "clientId": client_id, "clientSecret": client_secret, "refreshToken": REFRESH_TOKEN })
}

fn stored_instagram(renewed_at: &str, expires_at: &str) -> Value {
    json!({ "token": LONG_TOKEN, "renewedAt": renewed_at, "expiresAt": expires_at })
}

fn renewal() -> ResponseTemplate {
    ok(&json!({ "access_token": RENEWED_TOKEN, "token_type": "bearer", "expires_in": 5_183_944 }))
}

#[tokio::test]
async fn lists_what_this_version_can_read() {
    let stage = Stage::new().await;
    stage.google().await;
    let expected = |client_known| {
        [
            PlatformAccess {
                platform: Platform::Youtube,
                kind: AccessKind::Consent,
                client_known,
            },
            PlatformAccess {
                platform: Platform::Instagram,
                kind: AccessKind::Token,
                client_known: false,
            },
        ]
    };
    assert_eq!(
        stage.accesses.platform_access().await.unwrap(),
        expected(false)
    );
    stage.connect_youtube(MEMBER).await;
    assert_eq!(
        stage.accesses.platform_access().await.unwrap(),
        expected(true)
    );
}

#[tokio::test]
async fn has_nothing_to_give_without_an_access() {
    let stage = Stage::new().await;
    for platform in [Platform::Youtube, Platform::Instagram, Platform::Tiktok] {
        assert_eq!(stage.accesses.reader(platform).platform(), platform);
        let error = token(&stage, platform).await;
        assert!(matches!(error, Err(CoreError::NotConnected)));
        stage.accesses.forget(MEMBER, platform).await.unwrap();
    }
}

#[tokio::test]
async fn renews_a_token_a_minute_early_and_only_once() {
    let stage = Stage::new().await;
    stage
        .store
        .put(GOOGLE_ACCESS, &stored_google(CLIENT_ID, CLIENT_SECRET));
    stage
        .answers("POST", "/token", google_token(ALL_SCOPES))
        .await;
    let all = (0..8).map(|_| token(&stage, Platform::Youtube));
    for token in join_all(all).await {
        assert_eq!(token.unwrap(), ACCESS_TOKEN);
    }
    // It lasts 3599 seconds. A clock put back tells nothing: it is asked again.
    for (now, requests) in [
        ("2026-03-10T12:58:58Z", 1),
        ("2026-03-10T12:59:00Z", 2),
        ("2026-03-10T11:00:00Z", 3),
    ] {
        stage.clock.set(now);
        token(&stage, Platform::Youtube).await.unwrap();
        assert_eq!(stage.requests("/token").await.len(), requests, "{now}");
    }
}

#[tokio::test]
async fn tells_a_lost_access_from_a_passing_failure() {
    let error = |status, error: &str| {
        ResponseTemplate::new(status).set_body_json(json!({ "error": error }))
    };
    let limited = ResponseTemplate::new(429).insert_header("Retry-After", "30");
    for (answer, code, message) in [
        (error(400, "invalid_grant"), "platformRefused", "withdrawn"),
        (error(401, "invalid_client"), "platformRefused", "client"),
        (error(401, "deleted_client"), "platformRefused", "client"),
        (
            error(400, "invalid_request"),
            "platformUnavailable",
            "invalid_request",
        ),
        (ResponseTemplate::new(503), "platformUnavailable", "503"),
        (limited, "rateLimited", ""),
    ] {
        let stage = Stage::new().await;
        stage
            .store
            .put(GOOGLE_ACCESS, &stored_google(CLIENT_ID, CLIENT_SECRET));
        stage.answers("POST", "/token", answer).await;
        let error = token(&stage, Platform::Youtube).await.unwrap_err();
        assert_eq!(json!(error.code()), code);
        assert!(error.to_string().contains(message), "{error}");
        assert!(stage.store.text(GOOGLE_ACCESS).is_some());
    }
}

/// Another profile may have been connected with the client of another Google account.
#[tokio::test]
async fn renews_each_access_with_its_own_client() {
    for (known, expected) in [
        ("other.apps.googleusercontent.com", "own"),
        (CLIENT_ID, "new"),
    ] {
        let stage = Stage::new().await;
        stage
            .store
            .put(GOOGLE_ACCESS, &stored_google(CLIENT_ID, "own"));
        let client = json!({ "clientId": known, "clientSecret": "new" });
        stage.store.put("client/youtube", &client);
        stage
            .answers("POST", "/token", google_token(ALL_SCOPES))
            .await;
        token(&stage, Platform::Youtube).await.unwrap();
        let body = stage.requests("/token").await.remove(0).body;
        let body = String::from_utf8(body).unwrap();
        assert!(
            body.contains(&format!("client_secret={expected}")),
            "{body}"
        );
        assert!(body.contains(&format!("client_id={CLIENT_ID}")), "{body}");
    }
}

#[tokio::test]
async fn renews_the_token_of_instagram_once_a_day() {
    let stage = Stage::new().await;
    let young = stored_instagram("2026-03-09T12:00:01Z", "2026-05-01T00:00:00Z");
    stage.store.put(INSTAGRAM_ACCESS, &young);
    stage.expects("GET", RENEWAL, renewal(), 1).await;
    assert_eq!(
        token(&stage, Platform::Instagram).await.unwrap(),
        LONG_TOKEN
    );
    assert!(stage.requests(RENEWAL).await.is_empty());

    stage.clock.set("2026-03-10T12:00:01Z");
    assert_eq!(
        token(&stage, Platform::Instagram).await.unwrap(),
        RENEWED_TOKEN
    );
    let kept: Value = serde_json::from_str(&stage.store.text(INSTAGRAM_ACCESS).unwrap()).unwrap();
    assert_eq!(kept["token"], RENEWED_TOKEN);
    assert_eq!(kept["renewedAt"], "2026-03-10T12:00:01Z");
    assert_eq!(kept["expiresAt"], "2026-05-09T11:59:05Z");
    stage.clock.set("2026-03-11T11:00:00Z");
    assert_eq!(
        token(&stage, Platform::Instagram).await.unwrap(),
        RENEWED_TOKEN
    );
}

#[tokio::test]
async fn keeps_using_a_token_that_cannot_be_renewed_today() {
    let stage = Stage::new().await;
    let old = stored_instagram("2026-03-01T00:00:00Z", "2026-03-11T06:00:00Z");
    stage.store.put(INSTAGRAM_ACCESS, &old);
    stage
        .answers("GET", RENEWAL, ResponseTemplate::new(500))
        .await;
    for now in [NOW, "2026-03-10T20:00:00Z"] {
        stage.clock.set(now);
        assert_eq!(
            token(&stage, Platform::Instagram).await.unwrap(),
            LONG_TOKEN
        );
    }
    assert_eq!(stage.requests(RENEWAL).await.len(), 1);
    // Expired: there is nothing left to ask.
    stage.clock.set("2026-03-11T06:00:00Z");
    let error = token(&stage, Platform::Instagram).await;
    assert!(matches!(error, Err(CoreError::PlatformRefused(_))));
    assert_eq!(stage.requests(RENEWAL).await.len(), 1);
}

#[tokio::test]
async fn tells_a_token_that_instagram_took_back() {
    let stage = Stage::new().await;
    let old = stored_instagram("2026-03-01T00:00:00Z", "2026-05-01T00:00:00Z");
    stage.store.put(INSTAGRAM_ACCESS, &old);
    stage
        .answers("GET", RENEWAL, instagram_error(400, 190))
        .await;
    let error = token(&stage, Platform::Instagram).await;
    assert!(matches!(error, Err(CoreError::PlatformRefused(_))));
}

#[tokio::test]
async fn forgets_an_access_whatever_google_answers() {
    for status in [200, 400, 503] {
        let stage = Stage::new().await;
        stage.google().await;
        stage
            .expects("POST", "/revoke", ResponseTemplate::new(status), 1)
            .await;
        stage.connect_youtube(MEMBER).await;
        stage
            .accesses
            .forget(MEMBER, Platform::Youtube)
            .await
            .unwrap();
        assert_eq!(stage.store.text(GOOGLE_ACCESS), None);
        assert!(stage.store.text("client/youtube").is_some());
        let sent = stage.requests("/revoke").await.remove(0);
        assert_eq!(sent.url.query(), None);
        assert_eq!(sent.body, format!("token={REFRESH_TOKEN}").into_bytes());
        let error = token(&stage, Platform::Youtube).await;
        assert!(matches!(error, Err(CoreError::NotConnected)));
    }
}

#[tokio::test]
async fn forgets_every_access_of_a_profile_and_no_other() {
    let stage = Stage::new().await;
    stage.google().await;
    stage.connect_youtube(MEMBER).await;
    stage.connect_youtube(OTHER_MEMBER).await;
    let instagram = stored_instagram(NOW, "2026-05-01T00:00:00Z");
    stage.store.put(INSTAGRAM_ACCESS, &instagram);
    Arc::clone(&stage.accesses)
        .forget_profile(MEMBER)
        .await
        .unwrap();
    let mut left: Vec<_> = stage
        .store
        .entries
        .lock()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    left.sort();
    assert_eq!(left, ["access/202/youtube", "client/youtube"]);
}
