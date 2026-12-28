use std::fmt::Write;

use serde_json::Value;
use sha2::{Digest, Sha256};
use url::form_urlencoded;
use wiremock::{Request, ResponseTemplate};

use super::support::{
    ACCESS_TOKEN, CLIENT_SECRET, CODE, MEMBER, REFRESH_TOKEN, ROTATED_TOKEN, Stage, TIKTOK_KEY,
    oauth_error, tiktok_grant, tiktok_token,
};
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::platforms::Connections;
use crate::secrets::Secret;

const ACCESS: &str = "access/101/tiktok";
const TOKEN: &str = "/tiktok/token";

fn sent(request: &Request, name: &str) -> Option<String> {
    let mut fields = form_urlencoded::parse(&request.body);
    fields.find_map(|(key, value)| (key == name).then(|| value.into_owned()))
}

fn kept_refresh_token(stage: &Stage) -> String {
    let kept: Value = serde_json::from_str(&stage.store.text(ACCESS).unwrap()).unwrap();
    kept["refreshToken"].as_str().unwrap().to_owned()
}

async fn connect(stage: &Stage) {
    let grant = stage
        .accesses
        .grant(MEMBER, Platform::Tiktok, tiktok_grant());
    grant.await.unwrap();
}

async fn token(stage: &Stage) -> CoreResult<Secret> {
    stage.accesses.token(MEMBER, Platform::Tiktok).await
}

#[tokio::test]
async fn connects_the_way_tiktok_asks_desktop_applications_to() {
    let stage = Stage::new().await;
    stage.tiktok().await;
    let grant = stage
        .accesses
        .grant(MEMBER, Platform::Tiktok, tiktok_grant());
    assert_eq!(grant.await.unwrap().external_id, "some-union-id");

    let page = |name: &str| stage.browser.parameter(name);
    assert_eq!(page("client_key").unwrap(), TIKTOK_KEY);
    assert_eq!(page("client_id"), None);
    assert_eq!(
        page("scope").unwrap(),
        "user.info.basic,user.info.profile,user.info.stats,video.list"
    );
    assert_eq!(page("code_challenge_method").unwrap(), "S256");
    assert_eq!(page("access_type"), None);
    let redirect_uri = page("redirect_uri").unwrap();
    assert!(
        redirect_uri.starts_with("http://127.0.0.1:"),
        "{redirect_uri}"
    );
    assert!(redirect_uri.ends_with("/callback/"), "{redirect_uri}");

    let exchange = &stage.requests(TOKEN).await[0];
    let field = |name: &str| sent(exchange, name).unwrap();
    assert_eq!(field("client_key"), TIKTOK_KEY);
    assert_eq!(field("client_secret"), CLIENT_SECRET);
    assert_eq!(field("grant_type"), "authorization_code");
    assert_eq!(field("code"), CODE);
    assert_eq!(field("redirect_uri"), redirect_uri);
    let digest = Sha256::digest(field("code_verifier"));
    let hex = digest.iter().fold(String::new(), |mut hex, byte| {
        write!(hex, "{byte:02x}").unwrap();
        hex
    });
    assert_eq!(page("code_challenge").unwrap(), hex);

    assert_eq!(kept_refresh_token(&stage), REFRESH_TOKEN);
    assert!(stage.store.text("client/tiktok").is_some());
    assert_eq!(token(&stage).await.unwrap().expose(), ACCESS_TOKEN);
    assert_eq!(stage.requests(TOKEN).await.len(), 1);
}

#[tokio::test]
async fn keeps_each_refresh_token_that_replaces_the_former_one() {
    let stage = Stage::new().await;
    stage.tiktok().await;
    connect(&stage).await;
    for (day, used) in [("2026-03-12", REFRESH_TOKEN), ("2026-03-14", ROTATED_TOKEN)] {
        stage.clock.set(&format!("{day}T12:00:00Z"));
        assert_eq!(token(&stage).await.unwrap().expose(), ACCESS_TOKEN);
        let last = stage.requests(TOKEN).await.pop().unwrap();
        assert_eq!(sent(&last, "refresh_token").unwrap(), used);
        assert_eq!(sent(&last, "client_key").unwrap(), TIKTOK_KEY);
        assert_eq!(kept_refresh_token(&stage), ROTATED_TOKEN);
    }
}

#[tokio::test]
async fn hands_out_no_token_whose_refresh_token_could_not_be_kept() {
    let stage = Stage::new().await;
    stage.tiktok().await;
    connect(&stage).await;
    *stage.store.refused.lock().unwrap() = Some(ACCESS.to_owned());
    stage.clock.set("2026-03-12T12:00:00Z");
    let error = token(&stage).await.unwrap_err();
    assert!(matches!(error, CoreError::System(_)), "{error}");
    assert_eq!(kept_refresh_token(&stage), REFRESH_TOKEN);
}

#[tokio::test]
async fn asks_again_for_a_consent_that_left_a_scope_out() {
    let stage = Stage::new().await;
    let partial = tiktok_token("user.info.basic,user.info.profile,user.info.stats", "r");
    stage.answers("POST", TOKEN, partial).await;
    let grant = stage
        .accesses
        .grant(MEMBER, Platform::Tiktok, tiktok_grant());
    assert!(matches!(grant.await, Err(CoreError::ConsentIncomplete)));
    assert!(stage.store.entries.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_refusal_said_with_a_success_is_a_refusal() {
    for (status, error) in [(200, "invalid_grant"), (400, "invalid_grant")] {
        let stage = Stage::new().await;
        stage.tiktok().await;
        connect(&stage).await;
        stage.server.reset().await;
        stage
            .answers("POST", TOKEN, oauth_error(status, error))
            .await;
        stage.clock.set("2026-03-12T12:00:00Z");
        let refused = token(&stage).await.unwrap_err();
        assert!(
            matches!(refused, CoreError::PlatformRefused(_)),
            "{refused}"
        );
    }
}

#[tokio::test]
async fn takes_back_the_access_with_an_access_token_and_the_client() {
    let stage = Stage::new().await;
    stage.tiktok().await;
    stage
        .answers("POST", "/tiktok/revoke", ResponseTemplate::new(200))
        .await;
    connect(&stage).await;
    stage.part(MEMBER, Platform::Tiktok).await;

    let refresh = stage.requests(TOKEN).await.pop().unwrap();
    assert_eq!(sent(&refresh, "refresh_token").unwrap(), REFRESH_TOKEN);
    let revoke = &stage.requests("/tiktok/revoke").await[0];
    assert_eq!(sent(revoke, "token").unwrap(), ACCESS_TOKEN);
    assert_eq!(sent(revoke, "client_key").unwrap(), TIKTOK_KEY);
    assert_eq!(sent(revoke, "client_secret").unwrap(), CLIENT_SECRET);
    assert_eq!(stage.store.text(ACCESS), None);
}

#[tokio::test]
async fn reads_the_account_again_before_keeping_another_access() {
    let stage = Stage::new().await;
    stage.tiktok().await;
    connect(&stage).await;
    stage.server.reset().await;
    let token = tiktok_token(
        "video.list,user.info.stats,user.info.profile,user.info.basic",
        "x",
    );
    stage.answers("POST", TOKEN, token).await;
    stage
        .answers("GET", "/tiktok/v2/user/info/", ResponseTemplate::new(503))
        .await;
    let grant = stage
        .accesses
        .grant(MEMBER, Platform::Tiktok, tiktok_grant());
    assert!(matches!(
        grant.await,
        Err(CoreError::PlatformUnavailable(_))
    ));
    assert_eq!(kept_refresh_token(&stage), REFRESH_TOKEN);
}
