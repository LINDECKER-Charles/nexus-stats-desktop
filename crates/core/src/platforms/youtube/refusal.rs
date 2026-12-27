//! What an error of the Google APIs means. The access is only said to be refused when it is for
//! sure: everything read with it is erased some time after.

use reqwest::StatusCode;
use serde::Deserialize;

use crate::error::CoreError;
use crate::platforms::transport::{Answer, failure};

const LIMITS: [&str; 5] = [
    "quotaExceeded",
    "rateLimitExceeded",
    "userRateLimitExceeded",
    "dailyLimitExceeded",
    "RATE_LIMIT_EXCEEDED",
];
/// The first one is the older way to say it.
const NOT_ENABLED: [&str; 2] = ["accessNotConfigured", "SERVICE_DISABLED"];
const PLAYLIST_NOT_FOUND: &str = "playlistNotFound";
/// Worth repeating in a message. The others are not: only a known word is sure to hold no secret.
const TELLING: [&str; 12] = [
    "forbidden",
    "insufficientPermissions",
    "authenticatedUserNotChannel",
    "authenticatedUserAccountClosed",
    "authenticatedUserAccountSuspended",
    "channelClosed",
    "channelSuspended",
    "playlistItemsNotAccessible",
    PLAYLIST_NOT_FOUND,
    "badRequest",
    "invalidPageToken",
    "backendError",
];

#[derive(Deserialize)]
struct Body {
    error: Failure,
}

#[derive(Deserialize)]
struct Failure {
    #[serde(default)]
    errors: Vec<Cause>,
    #[serde(default)]
    details: Vec<Cause>,
}

#[derive(Deserialize)]
struct Cause {
    reason: Option<String>,
}

/// `api` is the name to look for in the Google Cloud console.
pub fn refusal(answer: &Answer, api: &str) -> CoreError {
    let reasons = reasons(answer);
    let told = |known: &[&str]| {
        reasons
            .iter()
            .any(|reason| known.contains(&reason.as_str()))
    };
    if answer.status == StatusCode::UNAUTHORIZED {
        return CoreError::PlatformRefused("Google no longer accepts this access".to_owned());
    }
    if answer.status == StatusCode::TOO_MANY_REQUESTS || told(&LIMITS) {
        return CoreError::RateLimited {
            retry_after_secs: answer.retry_after_secs,
        };
    }
    if told(&NOT_ENABLED) {
        return CoreError::PlatformUnavailable(format!(
            "'{api}' is not enabled in the Google Cloud project of the client: enable it in the \
             API library, then wait a few minutes"
        ));
    }
    let reason = TELLING.into_iter().find(|known| told(&[*known]));
    failure(answer.status, reason)
}

pub fn is_missing_playlist(answer: &Answer) -> bool {
    answer.status == StatusCode::NOT_FOUND
        && reasons(answer)
            .iter()
            .any(|reason| reason == PLAYLIST_NOT_FOUND)
}

fn reasons(answer: &Answer) -> Vec<String> {
    answer.json::<Body>().map_or_else(
        |_| Vec::new(),
        |body| {
            let causes = body.error.errors.into_iter().chain(body.error.details);
            causes.filter_map(|cause| cause.reason).collect()
        },
    )
}
