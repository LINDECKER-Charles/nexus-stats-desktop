//! Drives whole connections and looks for the secrets in everything that comes out of them. Every
//! secret of the tests holds the same word.

use std::fmt::{Debug, Write};
use std::sync::{Mutex, Once};
use std::time::Duration;

use log::{LevelFilter, Log, Metadata, Record};
use serde_json::json;
use wiremock::ResponseTemplate;

use super::support::{
    ACCESS_TOKEN, ALL_SCOPES, CLIENT_ID, CLIENT_SECRET, CODE, LONG_TOKEN, MEMBER, MemoryStore,
    REFRESH_TOKEN, Stage, client_grant, google_token, instagram_account, ok, secret, services,
    tiktok_grant, token_grant, youtube_channel,
};
use crate::domain::{AccessGrant, Platform};
use crate::error::CoreError;
use crate::platforms::Connections;
use crate::platforms::oauth::Client;
use crate::secrets::SecretStore;

const MARK: &str = "SECRET";

/// Keeps everything that is logged, dependencies included.
struct Journal(Mutex<String>);

static JOURNAL: Journal = Journal(Mutex::new(String::new()));
static STARTED: Once = Once::new();

impl Log for Journal {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        // The server of the tests tells what it receives.
        if !record.target().starts_with("wiremock") {
            let mut journal = self.0.lock().unwrap();
            writeln!(journal, "{} {}", record.target(), record.args()).unwrap();
        }
    }

    fn flush(&self) {}
}

fn listen() {
    STARTED.call_once(|| {
        log::set_logger(&JOURNAL).unwrap();
        log::set_max_level(LevelFilter::Trace);
    });
}

fn assert_journal(wanted: &str) {
    let journal = JOURNAL.0.lock().unwrap();
    assert!(journal.contains(wanted), "nothing about '{wanted}'");
    assert!(!journal.contains(MARK), "a secret was logged");
}

fn assert_silent(error: &CoreError) {
    let told = format!("{error} {error:?} {:?}", error.to_ipc());
    assert!(!told.contains(MARK), "{told}");
}

fn assert_hidden(value: &impl Debug) {
    let told = format!("{value:?} {value:#?}");
    assert!(!told.contains(MARK), "{told}");
}

/// What a platform may answer, repeating what it was sent.
fn indiscreet(status: u16) -> [ResponseTemplate; 6] {
    let words = format!("{CODE} {CLIENT_SECRET} {REFRESH_TOKEN} {ACCESS_TOKEN} {LONG_TOKEN}");
    let answer = || ResponseTemplate::new(status);
    [
        // A secret alone looks like the name of an error.
        answer().set_body_json(json!({ "error": REFRESH_TOKEN })),
        answer().set_body_json(json!({ "error": { "code": 1,
            "errors": [{ "reason": ACCESS_TOKEN }], "details": [{ "reason": LONG_TOKEN }] } })),
        answer().set_body_string(words.clone()),
        answer().set_body_json(json!({ "error": words, "error_description": words })),
        answer().set_body_json(json!({ "error": {
            "code": 1, "message": words, "errors": [{ "reason": words, "message": words }]
        } })),
        answer().set_body_json(json!({
            "access_token": 1, "expires_in": words, "refresh_token": words, "items": words,
            "data": words, "user_id": [words]
        })),
    ]
}

#[tokio::test]
async fn a_whole_connection_tells_no_secret() {
    listen();
    let stage = Stage::new().await;
    stage.google().await;
    stage
        .answers("POST", "/revoke", ResponseTemplate::new(503))
        .await;
    let grant = client_grant();
    assert_hidden(&grant);
    let channel = stage.accesses.grant(MEMBER, Platform::Youtube, grant).await;
    assert_hidden(&channel);
    stage.clock.set("2026-03-10T14:00:00Z");
    let token = stage.accesses.token(MEMBER, Platform::Youtube).await;
    assert_hidden(&token);
    assert_eq!(stage.requests("/token").await.len(), 2);
    assert_hidden(&stage.store.read("access/101/youtube"));
    stage.part(MEMBER, Platform::Youtube).await;
    assert_journal("Google was not told");
}

#[tokio::test]
async fn a_whole_connection_to_tiktok_tells_no_secret() {
    listen();
    let stage = Stage::new().await;
    stage.tiktok().await;
    stage
        .answers("POST", "/tiktok/revoke", ResponseTemplate::new(500))
        .await;
    let channel = stage
        .accesses
        .grant(MEMBER, Platform::Tiktok, tiktok_grant());
    assert_hidden(&channel.await);
    stage.clock.set("2026-03-12T12:00:00Z");
    assert_hidden(&stage.accesses.token(MEMBER, Platform::Tiktok).await);
    assert_hidden(&stage.store.read("access/101/tiktok"));
    stage.part(MEMBER, Platform::Tiktok).await;
    assert_journal("TikTok was not told");
}

#[tokio::test]
async fn an_indiscreet_platform_is_not_repeated() {
    listen();
    for status in [200, 302, 400, 401, 403, 404, 429, 500] {
        for answer in indiscreet(status) {
            let stage = Stage::new().await;
            for (verb, route) in [
                ("POST", "/token"),
                ("POST", "/revoke"),
                ("GET", "/data/channels"),
                ("GET", "/analytics/reports"),
                ("GET", "/instagram/v27.0/me"),
                ("GET", "/instagram/v27.0/me/media"),
                ("GET", "/instagram/refresh_access_token"),
                ("POST", "/tiktok/token"),
                ("POST", "/tiktok/revoke"),
                ("GET", "/tiktok/v2/user/info/"),
                ("POST", "/tiktok/v2/video/list/"),
            ] {
                stage.answers(verb, route, answer.clone()).await;
            }
            assert_everything_fails_silently(&stage).await;
        }
    }
}

async fn assert_everything_fails_silently(stage: &Stage) {
    let accesses = &stage.accesses;
    for (platform, grant) in [
        (Platform::Youtube, client_grant()),
        (Platform::Instagram, token_grant(LONG_TOKEN)),
        (Platform::Tiktok, tiktok_grant()),
    ] {
        let granted = accesses.replace(MEMBER, platform, grant).await;
        assert_silent(&granted.unwrap_err());
        let reader = accesses.reader(platform);
        let token = secret(ACCESS_TOKEN);
        assert_silent(&reader.channel(&token).await.unwrap_err());
        assert_silent(&reader.videos(&token).await.unwrap_err());
        let day = "2026-03-01".parse().unwrap();
        let ids = ["v0".to_owned()];
        if let Err(error) = reader.gains(&token, &ids, day, day).await {
            assert_silent(&error);
        }
    }
    let access = json!({ "clientId": CLIENT_ID, "clientSecret": CLIENT_SECRET,
        "refreshToken": REFRESH_TOKEN });
    for platform in [Platform::Youtube, Platform::Tiktok] {
        stage
            .store
            .put(&format!("access/101/{}", name(platform)), &access);
        let refreshed = accesses.token(MEMBER, platform).await;
        assert_silent(&refreshed.unwrap_err());
    }
    stage.store.put("access/101/instagram", &old_token());
    if let Err(error) = accesses.token(MEMBER, Platform::Instagram).await {
        assert_silent(&error);
    }
    for platform in Platform::ALL {
        stage.part(MEMBER, platform).await;
    }
    assert!(!JOURNAL.0.lock().unwrap().contains(MARK));
}

const fn name(platform: Platform) -> &'static str {
    match platform {
        Platform::Youtube => "youtube",
        Platform::Instagram => "instagram",
        Platform::Tiktok => "tiktok",
    }
}

fn old_token() -> serde_json::Value {
    json!({ "token": LONG_TOKEN, "renewedAt": "2026-03-01T00:00:00Z",
        "expiresAt": "2026-05-01T00:00:00Z" })
}

/// The address of a renewal holds the token, and `reqwest` repeats addresses.
#[tokio::test]
async fn an_unreachable_platform_is_told_without_its_address() {
    listen();
    // Nothing listens there any more.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let services = services(&format!("http://127.0.0.1:{port}"), Duration::from_secs(5));
    let token = secret(LONG_TOKEN);
    let error = services.instagram.renew(&token).await.err().unwrap();
    assert!(matches!(error, CoreError::Network(_)), "{error}");
    assert_silent(&error);
    assert!(
        !error.to_string().contains("refresh_access_token"),
        "{error}"
    );
    let client = Client {
        id: CLIENT_ID.to_owned(),
        secret: secret(CLIENT_SECRET),
    };
    for authority in [&services.google, &services.tiktok_login] {
        let error = authority.withdraw(&client, &token).await.unwrap_err();
        assert!(matches!(error, CoreError::Network(_)), "{error}");
        assert_silent(&error);
    }
}

#[tokio::test]
async fn a_damaged_or_locked_store_is_not_repeated() {
    listen();
    let stage = Stage::new().await;
    for entry in [
        json!(LONG_TOKEN),
        json!({ "token": [LONG_TOKEN], "refreshToken": 1 }),
    ] {
        for platform in [Platform::Youtube, Platform::Instagram] {
            stage.store.put("access/101/youtube", &entry);
            stage.store.put("access/101/instagram", &entry);
            let error = stage.accesses.token(MEMBER, platform).await.unwrap_err();
            assert!(matches!(error, CoreError::System(_)));
            assert_silent(&error);
        }
    }
    stage.store.put("access/101/instagram", &old_token());
    *stage.store.refused.lock().unwrap() = Some("access/101/instagram".to_owned());
    let renewal = json!({ "access_token": LONG_TOKEN, "expires_in": 5_183_944 });
    let route = "/instagram/refresh_access_token";
    stage.answers("GET", route, ok(&renewal)).await;
    let token = stage.accesses.token(MEMBER, Platform::Instagram).await;
    assert_eq!(token.unwrap().expose(), LONG_TOKEN);
    assert_journal("could not be kept");
}

#[tokio::test]
async fn a_refused_grant_is_not_repeated() {
    let stage = Stage::new().await;
    stage
        .answers("POST", "/token", google_token(ALL_SCOPES))
        .await;
    stage
        .answers("GET", "/data/channels", youtube_channel())
        .await;
    stage
        .answers("GET", "/instagram/v27.0/me", instagram_account())
        .await;
    let swapped = AccessGrant::Client {
        client_id: CLIENT_SECRET.to_owned(),
        client_secret: CLIENT_ID.to_owned(),
    };
    let broken = token_grant(&format!("{LONG_TOKEN} {LONG_TOKEN}"));
    for (platform, grant) in [
        (Platform::Youtube, swapped),
        (Platform::Youtube, token_grant(LONG_TOKEN)),
        (Platform::Instagram, broken),
    ] {
        assert_hidden(&grant);
        let error = stage.accesses.replace(MEMBER, platform, grant).await;
        assert_silent(&error.unwrap_err());
    }
    // The secret never went to the browser.
    assert!(stage.browser.pages.lock().unwrap().is_empty());
    assert_hidden(&MemoryStore::default().read("nothing"));
}
