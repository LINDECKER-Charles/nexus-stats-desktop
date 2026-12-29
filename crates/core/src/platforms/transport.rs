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
        let http = crate::http::http_client_builder()?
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

    /// For the platforms that are read with a body.
    pub async fn post_json(
        &self,
        address: &str,
        parameters: &[(&str, &str)],
        body: &serde_json::Value,
        token: &Secret,
    ) -> CoreResult<Answer> {
        let url = with_parameters(address, parameters)?;
        let request = self
            .http
            .post(url)
            .bearer_auth(token.expose())
            .header(CONTENT_TYPE, "application/json")
            .body(body.to_string());
        send(request).await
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

/// `reason` never is a text of the platform, which could repeat what it was sent.
pub(super) fn failure(status: StatusCode, reason: Option<&str>) -> CoreError {
    CoreError::PlatformUnavailable(match reason {
        Some(reason) => format!("HTTP {status} ({reason})"),
        None => format!("HTTP {status}"),
    })
}
