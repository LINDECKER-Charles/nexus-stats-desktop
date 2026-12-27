use std::time::Duration;

use serde_json::json;
use wiremock::ResponseTemplate;

use super::support::{CLIENT_ID, CLIENT_SECRET, REFRESH_TOKEN, Stage, secret, services};
use crate::error::{CoreError, CoreResult};
use crate::platforms::oauth::Client;

async fn check(error: &str) -> CoreResult<(String, &'static str)> {
    let stage = Stage::new().await;
    let answer = ResponseTemplate::new(400).set_body_json(json!({ "error": error }));
    stage.expects("POST", "/token", answer, 1).await;
    let client = Client {
        id: CLIENT_ID.to_owned(),
        secret: secret(CLIENT_SECRET),
    };
    let google = services(&stage.server.uri(), Duration::from_secs(5)).google;
    let checked = google.check(&client, "http://127.0.0.1:47811".to_owned());
    let checked = checked.await;
    let body = stage.requests("/token").await.remove(0).body;
    let body = String::from_utf8(body).unwrap();
    assert!(body.contains(&format!("client_secret={CLIENT_SECRET}")));
    checked
}

#[tokio::test]
async fn tells_what_google_says_of_a_client() {
    for expected in ["invalid_grant", "invalid_client"] {
        let (page, error) = check(expected).await.unwrap();
        assert_eq!(error, expected);
        assert!(page.contains(&format!("client_id={CLIENT_ID}")), "{page}");
        assert!(page.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A47811"));
        assert!(!page.contains(CLIENT_SECRET));
    }
}

#[tokio::test]
async fn does_not_repeat_an_unknown_error() {
    let error = check(REFRESH_TOKEN).await.unwrap_err();
    assert!(matches!(error, CoreError::PlatformUnavailable(_)));
    assert!(!error.to_string().contains(REFRESH_TOKEN));
}
