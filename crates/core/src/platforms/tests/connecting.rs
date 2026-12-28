use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use url::form_urlencoded;
use wiremock::{Request, ResponseTemplate};

use super::support::{
    ACCESS_TOKEN, ALL_SCOPES, CLIENT_ID, CLIENT_SECRET, CODE, LONG_TOKEN, MEMBER, OTHER_MEMBER,
    REFRESH_TOKEN, Stage, TIKTOK_KEY, Visitor, client_grant, google_error, google_token,
    instagram_account, instagram_error, token_grant, youtube_channel,
};
use crate::domain::{AccessGrant, Platform};
use crate::error::CoreError;
use crate::platforms::Connections;

const ACCESS: &str = "access/101/youtube";
const CLIENT: &str = "client/youtube";

fn form(request: &Request) -> Vec<(String, String)> {
    form_urlencoded::parse(&request.body).into_owned().collect()
}

#[tokio::test]
async fn connects_with_the_consent_of_the_user() {
    let stage = Stage::new().await;
    stage.google().await;
    let grant = AccessGrant::Client {
        client_id: format!("  {CLIENT_ID}\n"),
        client_secret: format!("\t{CLIENT_SECRET} "),
    };
    let channel = stage.accesses.grant(MEMBER, Platform::Youtube, grant).await;
    assert_eq!(channel.unwrap().external_id, "UCsome");

    let page = |name: &str| stage.browser.parameter(name).unwrap();
    assert_eq!(page("client_id"), CLIENT_ID);
    assert_eq!(page("response_type"), "code");
    assert_eq!(page("code_challenge_method"), "S256");
    assert_eq!(page("access_type"), "offline");
    assert_eq!(page("prompt"), "consent");
    assert_eq!(page("scope").split(' ').count(), 2);
    assert!(page("state").len() >= 43);

    let sent = form(&stage.requests("/token").await[0]);
    let sent = |name: &str| sent.iter().find(|(key, _)| key == name).unwrap().1.clone();
    assert_eq!(sent("grant_type"), "authorization_code");
    assert_eq!(sent("code"), CODE);
    assert_eq!(sent("client_id"), CLIENT_ID);
    assert_eq!(sent("client_secret"), CLIENT_SECRET);
    assert_eq!(sent("redirect_uri"), page("redirect_uri"));
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(sent("code_verifier")));
    assert_eq!(page("code_challenge"), challenge);
    assert_ne!(sent("code_verifier"), page("state"));

    let kept: Value = serde_json::from_str(&stage.store.text(ACCESS).unwrap()).unwrap();
    assert_eq!(kept["refreshToken"], REFRESH_TOKEN);
    assert!(!kept.to_string().contains(ACCESS_TOKEN));
    // Still in memory: nothing more is asked to Google.
    let token = stage.accesses.token(MEMBER, Platform::Youtube).await;
    assert_eq!(token.unwrap().expose(), ACCESS_TOKEN);
    assert_eq!(stage.requests("/token").await.len(), 1);
}

#[tokio::test]
async fn uses_the_known_client_for_another_profile() {
    let stage = Stage::new().await;
    stage.google().await;
    let known = |stage: &Stage| {
        let accesses = Arc::clone(&stage.accesses);
        async move {
            let grant = AccessGrant::KnownClient;
            accesses.grant(OTHER_MEMBER, Platform::Youtube, grant).await
        }
    };
    assert!(matches!(
        known(&stage).await,
        Err(CoreError::InvalidInput(_))
    ));
    stage.connect_youtube(MEMBER).await;
    known(&stage).await.unwrap();
    assert!(stage.store.text("access/202/youtube").is_some());
}

#[tokio::test]
async fn a_failure_leaves_the_former_access_untouched() {
    let invalid = ResponseTemplate::new(400).set_body_json(json!({ "error": "invalid_grant" }));
    let unknown = ResponseTemplate::new(401).set_body_json(json!({ "error": "invalid_client" }));
    let partial = google_token("https://www.googleapis.com/auth/youtube.readonly");
    let disabled = google_error(403, "accessNotConfigured");
    let cases = [
        (invalid, youtube_channel(), "platformRefused"),
        (unknown, youtube_channel(), "platformRefused"),
        (partial, youtube_channel(), "consentIncomplete"),
        (
            ResponseTemplate::new(500),
            youtube_channel(),
            "platformUnavailable",
        ),
        (google_token(ALL_SCOPES), disabled, "apiNotEnabled"),
    ];
    for (token, channel, code) in cases {
        let stage = Stage::new().await;
        stage.store.put(ACCESS, &json!("former"));
        stage.store.put(CLIENT, &json!("former"));
        stage.answers("POST", "/token", token).await;
        stage.answers("GET", "/data/channels", channel).await;
        let grant = stage
            .accesses
            .grant(MEMBER, Platform::Youtube, client_grant());
        assert_eq!(json!(grant.await.unwrap_err().code()), code);
        assert_eq!(stage.store.text(ACCESS).unwrap(), "\"former\"");
        assert_eq!(stage.store.text(CLIENT).unwrap(), "\"former\"");
        // It would withdraw the former access along with the new one.
        assert!(stage.requests("/revoke").await.is_empty());
    }
}

#[tokio::test]
async fn puts_everything_back_when_the_store_refuses() {
    for former in [None, Some(json!("former"))] {
        let stage = Stage::new().await;
        stage.google().await;
        if let Some(former) = &former {
            stage.store.put(CLIENT, former);
        }
        *stage.store.refused.lock().unwrap() = Some(ACCESS.to_owned());
        let grant = stage
            .accesses
            .grant(MEMBER, Platform::Youtube, client_grant());
        assert!(matches!(grant.await, Err(CoreError::System(_))));
        let kept = stage.store.text(CLIENT);
        assert_eq!(kept, former.map(|former| former.to_string()));
        let token = stage.accesses.token(MEMBER, Platform::Youtube).await;
        assert!(matches!(token, Err(CoreError::NotConnected)));
    }
}

#[tokio::test]
async fn ends_when_the_user_declines_or_never_answers() {
    for visitor in [Visitor::Declines, Visitor::Leaves] {
        let stage = Stage::with_patience(Duration::from_millis(300)).await;
        *stage.browser.visitor.lock().unwrap() = visitor;
        let grant = stage
            .accesses
            .grant(MEMBER, Platform::Youtube, client_grant());
        assert!(matches!(grant.await, Err(CoreError::ConnectionInterrupted)));
        assert!(stage.requests("/token").await.is_empty());
    }
}

/// A connection that waits for a user who does not come.
async fn abandoned(stage: &Stage) -> tokio::task::JoinHandle<bool> {
    *stage.browser.visitor.lock().unwrap() = Visitor::Leaves;
    let accesses = Arc::clone(&stage.accesses);
    let waiting = tokio::spawn(async move {
        let grant = accesses.grant(MEMBER, Platform::Youtube, client_grant());
        matches!(grant.await, Err(CoreError::ConnectionInterrupted))
    });
    while stage.browser.pages.lock().unwrap().is_empty() {
        tokio::task::yield_now().await;
    }
    waiting
}

#[tokio::test]
async fn can_be_cancelled() {
    let stage = Stage::new().await;
    stage.accesses.cancel();
    let waiting = abandoned(&stage).await;
    stage.accesses.cancel();
    assert!(waiting.await.unwrap());
}

#[tokio::test]
async fn a_new_connection_interrupts_the_former_one() {
    let stage = Stage::new().await;
    stage.google().await;
    let waiting = abandoned(&stage).await;
    *stage.browser.visitor.lock().unwrap() = Visitor::Agrees;
    stage.connect_youtube(OTHER_MEMBER).await;
    assert!(waiting.await.unwrap());
}

#[tokio::test]
async fn refuses_what_cannot_be_an_access() {
    let client = |client_id: &str, client_secret: &str| AccessGrant::Client {
        client_id: client_id.to_owned(),
        client_secret: client_secret.to_owned(),
    };
    let long = "a".repeat(5_000);
    let cases = [
        (Platform::Youtube, client(" ", CLIENT_SECRET)),
        (Platform::Youtube, client(CLIENT_ID, "\n")),
        (Platform::Youtube, client(CLIENT_ID, &long)),
        (Platform::Youtube, client(CLIENT_SECRET, CLIENT_ID)),
        (Platform::Youtube, token_grant(LONG_TOKEN)),
        (Platform::Instagram, token_grant("")),
        (Platform::Instagram, token_grant(&long)),
        (Platform::Instagram, token_grant("two words")),
        (Platform::Instagram, client_grant()),
        (Platform::Tiktok, client(TIKTOK_KEY, TIKTOK_KEY)),
        (Platform::Tiktok, client(TIKTOK_KEY, " ")),
        (Platform::Tiktok, token_grant(LONG_TOKEN)),
        // Would be accepted if it was offered.
        (Platform::Instagram, token_grant(LONG_TOKEN)),
    ];
    let stage = Stage::new().await;
    let me = "/instagram/v27.0/me";
    stage.answers("GET", me, instagram_account()).await;
    for (platform, grant) in cases {
        let error = stage.accesses.grant(MEMBER, platform, grant).await;
        assert!(matches!(error, Err(CoreError::InvalidInput(_))));
    }
    // The pasted token is checked too, although no one can offer it yet.
    for token in ["", "two words", long.as_str()] {
        let grant = token_grant(token);
        let error = stage.accesses.replace(MEMBER, Platform::Instagram, grant);
        assert!(matches!(error.await, Err(CoreError::InvalidInput(_))));
    }
    assert!(stage.browser.pages.lock().unwrap().is_empty());
    assert!(stage.store.entries.lock().unwrap().is_empty());
}

#[tokio::test]
async fn checks_a_token_before_keeping_it() {
    let stage = Stage::new().await;
    let me = "/instagram/v27.0/me";
    stage.expects("GET", me, instagram_account(), 1).await;
    let grant = token_grant(&format!(" {LONG_TOKEN}\r\n"));
    let channel = stage
        .accesses
        .replace(MEMBER, Platform::Instagram, grant)
        .await;
    assert_eq!(channel.unwrap().name, "some.author");
    let kept = stage.store.text("access/101/instagram").unwrap();
    stage.server.verify().await;

    stage.server.reset().await;
    stage.answers("GET", me, instagram_error(400, 190)).await;
    let grant = stage
        .accesses
        .replace(MEMBER, Platform::Instagram, token_grant("other"));
    assert!(matches!(grant.await, Err(CoreError::PlatformRefused(_))));
    assert_eq!(stage.store.text("access/101/instagram").unwrap(), kept);
    let token = stage.accesses.token(MEMBER, Platform::Instagram).await;
    assert_eq!(token.unwrap().expose(), LONG_TOKEN);
}
