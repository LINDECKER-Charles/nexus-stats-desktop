//! What the platforms answer.

use serde_json::{Value, json};
use wiremock::ResponseTemplate;

use super::support::{ACCESS_TOKEN, REFRESH_TOKEN};

pub fn ok(body: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

pub fn google_token(scopes: &str) -> ResponseTemplate {
    ok(&json!({
        "access_token": ACCESS_TOKEN, "expires_in": 3599, "refresh_token": REFRESH_TOKEN,
        "scope": scopes, "token_type": "Bearer"
    }))
}

pub fn google_error(status: u16, reason: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({ "error": {
        "code": status, "message": "some text",
        "errors": [{ "message": "some text", "domain": "global", "reason": reason }]
    } }))
}

pub fn instagram_error(status: u16, code: i64) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({ "error": {
        "message": "some text", "type": "OAuthException", "code": code, "fbtrace_id": "abc"
    } }))
}

pub fn youtube_channel() -> ResponseTemplate {
    ok(&json!({ "items": [{
        "id": "UCsome", "snippet": { "title": "Some Channel" },
        "statistics": { "subscriberCount": "1230", "videoCount": "3", "viewCount": "9" },
        "contentDetails": { "relatedPlaylists": { "likes": "LL", "uploads": "UUsome" } }
    }] }))
}

pub fn instagram_account() -> ResponseTemplate {
    ok(
        &json!({ "user_id": "17841400000000001", "username": "some.author", "id": "42",
        "followers_count": 77 }),
    )
}

pub fn tiktok_token(scopes: &str, refresh_token: &str) -> ResponseTemplate {
    ok(&json!({
        "access_token": ACCESS_TOKEN, "expires_in": 86_400, "open_id": "some-open-id",
        "refresh_expires_in": 31_536_000, "refresh_token": refresh_token, "scope": scopes,
        "token_type": "Bearer"
    }))
}

/// Errors of the authority may come with a success.
pub fn oauth_error(status: u16, error: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({
        "error": error, "error_description": "some text", "log_id": "202601010000"
    }))
}

pub fn tiktok_user() -> ResponseTemplate {
    ok(&json!({
        "data": { "user": { "open_id": "some-open-id", "union_id": "some-union-id",
            "display_name": "Some Author",
            "username": "some.author", "follower_count": 321 } },
        "error": { "code": "ok", "message": "", "log_id": "202601010000" }
    }))
}

pub fn tiktok_error(status: u16, code: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({
        "error": { "code": code, "message": "some text", "log_id": "202601010000" }
    }))
}
