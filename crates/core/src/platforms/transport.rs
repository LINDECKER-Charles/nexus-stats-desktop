//! Requests to the platforms. No error made here repeats an address, a header or a body: each may
//! hold a token.

use std::time::Duration;

use jiff::Timestamp;
use reqwest::header::CONTENT_TYPE;
use reqwest::redirect::Policy;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use url::Url;
use url::form_urlencoded;

use crate::error::{CoreError, CoreResult};
use crate::http::{APPLICATION, describe, retry_after};
use crate::secrets::Secret;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone)]
pub(super) struct Transport {
    http: Client,
}

/// Any answer, accepted or not: each platform has its own way to refuse.
pub(super) struct Answer {
    pub status: StatusCode,
    pub retry_after_secs: Option<u64>,
    body: Vec<u8>,
}

impl Transport {
    pub fn new(app_version: &str) -> CoreResult<Self> {
        let http = Client::builder()
            .user_agent(format!("{APPLICATION}/{app_version}"))
            // No address read here moves: a redirection could only take a token elsewhere.
            .redirect(Policy::none())
            .https_only(!cfg!(test))
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|error| CoreError::Internal(describe(error)))?;
        Ok(Self { http })
    }

    pub async fn get(
        &self,
        address: &str,
        parameters: &[(&str, &str)],
        token: &Secret,
    ) -> CoreResult<Answer> {
        let url = with_parameters(address, parameters)?;
        send(self.http.get(url).bearer_auth(token.expose())).await
    }

    /// For the only address that takes the token as a parameter.
    pub async fn get_without_header(
        &self,
        address: &str,
        parameters: &[(&str, &str)],
    ) -> CoreResult<Answer> {
        let url = with_parameters(address, parameters)?;
        send(self.http.get(url)).await
    }

    pub async fn post_form(&self, address: &str, fields: &[(&str, &str)]) -> CoreResult<Answer> {
        let body = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields)
            .finish();
        let request = self
            .http
            .post(address)
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(body);
        send(request).await
    }
}

impl Answer {
    /// The cause is not told: `serde` quotes the values it does not expect.
    pub fn json<T: DeserializeOwned>(&self) -> CoreResult<T> {
        serde_json::from_slice(&self.body)
            .map_err(|_| CoreError::PlatformUnavailable("unexpected answer".to_owned()))
    }
}

async fn send(request: RequestBuilder) -> CoreResult<Answer> {
    let network = |error| CoreError::Network(describe(error));
    let response = request.send().await.map_err(network)?;
    Ok(Answer {
        status: response.status(),
        retry_after_secs: retry_after(response.headers(), Timestamp::now()),
        body: response.bytes().await.map_err(network)?.into(),
    })
}

pub(super) fn with_parameters(address: &str, parameters: &[(&str, &str)]) -> CoreResult<Url> {
    Url::parse_with_params(address, parameters)
        .map_err(|_| CoreError::Internal("invalid address of a platform".to_owned()))
}

/// What a platform calls a failure, unless it could be anything else than a name.
pub(super) fn failure(status: StatusCode, reason: Option<&str>) -> CoreError {
    const MAX_LENGTH: usize = 64;
    let named = reason.filter(|reason| {
        reason.len() <= MAX_LENGTH
            && reason
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
    });
    CoreError::PlatformUnavailable(match named {
        Some(reason) => format!("HTTP {status} ({reason})"),
        None => format!("HTTP {status}"),
    })
}
