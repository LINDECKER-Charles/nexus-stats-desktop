//! What an error of the `TikTok` API v2 means. It may come with a success: only its code counts.

use reqwest::StatusCode;
use serde::Deserialize;

use crate::error::CoreError;
use crate::platforms::transport::{Answer, failure};

const SUCCESS: &str = "ok";
/// The user took the access back, or one of its scopes.
const REFUSALS: [&str; 2] = ["access_token_invalid", "scope_not_authorized"];
const LIMIT: &str = "rate_limit_exceeded";
/// Worth repeating in a message. The others are not: only a known word is sure to hold no secret.
const TELLING: [&str; 3] = [
    "invalid_params",
    "scope_permission_missed",
    "internal_error",
];

#[derive(Deserialize)]
struct Body {
    error: Option<Status>,
}

#[derive(Deserialize)]
struct Status {
    code: String,
}

pub fn accepted(answer: Answer) -> Result<Answer, CoreError> {
    let code = code(&answer);
    if answer.status.is_success() && code.as_deref().is_none_or(|code| code == SUCCESS) {
        Ok(answer)
    } else {
        Err(refusal(&answer, code.as_deref()))
    }
}

/// The access is only said to be refused when it is for sure: everything read with it is erased
/// some time after.
fn refusal(answer: &Answer, code: Option<&str>) -> CoreError {
    match code {
        Some(code) if REFUSALS.contains(&code) => refused(),
        _ if answer.status == StatusCode::UNAUTHORIZED => refused(),
        Some(LIMIT) => limited(answer),
        _ if answer.status == StatusCode::TOO_MANY_REQUESTS => limited(answer),
        code => failure(
            answer.status,
            code.and_then(|code| TELLING.into_iter().find(|known| *known == code)),
        ),
    }
}

fn code(answer: &Answer) -> Option<String> {
    let body: Body = answer.json().ok()?;
    body.error.map(|status| status.code)
}

const fn limited(answer: &Answer) -> CoreError {
    CoreError::RateLimited {
        retry_after_secs: answer.retry_after_secs,
    }
}

fn refused() -> CoreError {
    CoreError::PlatformRefused("TikTok no longer accepts this access".to_owned())
}
