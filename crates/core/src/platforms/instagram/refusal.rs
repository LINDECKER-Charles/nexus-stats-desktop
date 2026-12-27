//! What an error of the Graph API means. Most of them come with HTTP 400: only their code counts.

use reqwest::StatusCode;
use serde::Deserialize;

use crate::error::CoreError;
use crate::platforms::transport::{Answer, failure};

const INVALID_TOKEN: i64 = 190;
const INVALID_PARAMETER: i64 = 100;

#[derive(Deserialize)]
struct Body {
    error: Failure,
}

#[derive(Deserialize)]
struct Failure {
    code: i64,
}

/// The access is only said to be refused when it is for sure: everything read with it is erased
/// some time after.
pub fn refusal(answer: &Answer) -> CoreError {
    match code(answer) {
        Some(INVALID_TOKEN) => refused(),
        _ if answer.status == StatusCode::UNAUTHORIZED => refused(),
        Some(code) if is_limit(code) => limited(answer),
        _ if answer.status == StatusCode::TOO_MANY_REQUESTS => limited(answer),
        Some(code) => failure(
            answer.status,
            Some(&format!("code_{}", code.unsigned_abs())),
        ),
        None => failure(answer.status, None),
    }
}

pub fn is_invalid_parameter(answer: &Answer) -> bool {
    !answer.status.is_success() && code(answer) == Some(INVALID_PARAMETER)
}

fn code(answer: &Answer) -> Option<i64> {
    answer.json::<Body>().ok().map(|body| body.error.code)
}

/// Limits of an application, of a user, of a page, and those of each kind of account.
const fn is_limit(code: i64) -> bool {
    matches!(code, 4 | 17 | 32 | 341 | 613 | 80_000..=80_014)
}

const fn limited(answer: &Answer) -> CoreError {
    CoreError::RateLimited {
        retry_after_secs: answer.retry_after_secs,
    }
}

fn refused() -> CoreError {
    CoreError::PlatformRefused("Instagram no longer accepts this token".to_owned())
}
