use std::time::Duration;

use jiff::Timestamp;
use jiff::fmt::rfc2822;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, RETRY_AFTER};
use reqwest::{Client, Response, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::dto::Envelope;
use crate::error::{CoreError, CoreResult};

const APPLICATION: &str = "nexus-stats-desktop";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Monthly analytics of large accounts take several seconds.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Sends GraphQL queries and turns every kind of failure into a `CoreError`.
pub struct Transport {
    http: Client,
    endpoint: String,
}

impl Transport {
    pub fn new(app_version: &str, endpoint: &str) -> CoreResult<Self> {
        let version = HeaderValue::from_str(app_version)
            .map_err(|_| CoreError::Internal("invalid application version".to_owned()))?;
        let headers = HeaderMap::from_iter([
            (
                HeaderName::from_static("application-name"),
                HeaderValue::from_static(APPLICATION),
            ),
            (HeaderName::from_static("application-version"), version),
        ]);
        let http = Client::builder()
            .user_agent(format!("{APPLICATION}/{app_version}"))
            .default_headers(headers)
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|error| CoreError::Internal(describe(&error)))?;
        Ok(Self {
            http,
            endpoint: endpoint.to_owned(),
        })
    }

    pub async fn query<T: DeserializeOwned>(
        &self,
        document: &str,
        variables: Value,
    ) -> CoreResult<T> {
        let response = self
            .http
            .post(&self.endpoint)
            .json(&json!({ "query": document, "variables": variables }))
            .send()
            .await
            .map_err(|error| CoreError::Network(describe(&error)))?;
        let response = accept(response)?;
        let body = response
            .bytes()
            .await
            .map_err(|error| CoreError::Network(describe(&error)))?;
        unwrap_envelope(&body)
    }
}

fn accept(response: Response) -> CoreResult<Response> {
    match response.status() {
        StatusCode::TOO_MANY_REQUESTS => Err(CoreError::RateLimited {
            retry_after_secs: retry_after(response.headers(), Timestamp::now()),
        }),
        status if status.is_success() => Ok(response),
        status => Err(CoreError::NexusUnavailable(format!("HTTP {status}"))),
    }
}

/// Errors come with HTTP 200 and sometimes with partial data. Partial data is refused: a missing
/// mod would look like a mod that was taken down.
fn unwrap_envelope<T: DeserializeOwned>(body: &[u8]) -> CoreResult<T> {
    let envelope: Envelope<Value> = serde_json::from_slice(body)
        .map_err(|error| CoreError::NexusUnavailable(format!("unexpected answer: {error}")))?;
    if let Some(errors) = envelope.errors.filter(|errors| !errors.is_empty()) {
        let messages: Vec<_> = errors.into_iter().map(|error| error.message).collect();
        return Err(CoreError::NexusUnavailable(messages.join("; ")));
    }
    let data = envelope
        .data
        .ok_or_else(|| CoreError::NexusUnavailable("the answer holds no data".to_owned()))?;
    serde_json::from_value(data)
        .map_err(|error| CoreError::NexusUnavailable(format!("unexpected answer: {error}")))
}

/// `Retry-After` holds either a number of seconds or an HTTP date.
fn retry_after(headers: &HeaderMap, now: Timestamp) -> Option<u64> {
    let value = headers.get(RETRY_AFTER)?.to_str().ok()?.trim();
    value.parse().ok().or_else(|| {
        let at = rfc2822::parse(value).ok()?.timestamp();
        u64::try_from(at.duration_since(now).as_secs().max(0)).ok()
    })
}

/// `reqwest` keeps the useful part of a failure in the source chain.
fn describe(error: &reqwest::Error) -> String {
    let mut message = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        message = format!("{message}: {cause}");
        source = cause.source();
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_forms_of_retry_after() {
        let now = "2026-03-10T12:00:00Z".parse().unwrap();
        let cases = [
            ("120", Some(120)),
            ("Tue, 10 Mar 2026 12:01:30 GMT", Some(90)),
            ("Tue, 10 Mar 2026 11:00:00 GMT", Some(0)),
            ("soon", None),
        ];
        for (value, expected) in cases {
            let headers = HeaderMap::from_iter([(RETRY_AFTER, value.parse().unwrap())]);
            assert_eq!(retry_after(&headers, now), expected, "{value}");
        }
        assert_eq!(retry_after(&HeaderMap::new(), now), None);
    }
}
