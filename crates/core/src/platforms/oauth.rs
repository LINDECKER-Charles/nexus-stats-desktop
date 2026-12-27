//! OAuth 2.0 for installed applications: consent in the browser, PKCE and a loopback address.
//!
//! <https://developers.google.com/identity/protocols/oauth2/native-app>

use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::SignedDuration;
use reqwest::StatusCode;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::time::timeout;

use super::Browser;
use super::loopback::{Loopback, Reply};
use super::transport::{Answer, Transport, failure, with_parameters};
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

const SCOPES: [&str; 2] = [
    "https://www.googleapis.com/auth/youtube.readonly",
    "https://www.googleapis.com/auth/yt-analytics.readonly",
];
/// Errors worth telling. The others are not: only a known word is sure to hold no secret.
const KNOWN_ERRORS: [&str; 8] = [
    "invalid_grant",
    "invalid_client",
    "unauthorized_client",
    "deleted_client",
    "invalid_request",
    "invalid_scope",
    "redirect_uri_mismatch",
    "unsupported_grant_type",
];
/// 43 characters once written, the least that PKCE accepts.
const RANDOM_BYTES: usize = 32;

/// Client that the user created in a project of their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Client {
    pub id: String,
    pub secret: Secret,
}

#[derive(Debug)]
pub(super) struct AccessToken {
    pub token: Secret,
    pub lasts: SignedDuration,
}

#[derive(Debug)]
pub(super) struct Consent {
    pub access: AccessToken,
    pub refresh: Secret,
}

#[derive(Clone)]
pub(super) struct Endpoints {
    pub authorize: String,
    pub token: String,
    pub revoke: String,
}

impl Endpoints {
    pub fn google() -> Self {
        Self {
            authorize: "https://accounts.google.com/o/oauth2/v2/auth".to_owned(),
            token: "https://oauth2.googleapis.com/token".to_owned(),
            revoke: "https://oauth2.googleapis.com/revoke".to_owned(),
        }
    }
}

pub(super) struct Authority {
    transport: Transport,
    endpoints: Endpoints,
    /// How long the user has to answer.
    patience: Duration,
}

/// What ties the answer of the browser to the question.
struct Attempt {
    state: Secret,
    verifier: Secret,
    redirect_uri: String,
}

#[derive(Deserialize)]
struct TokenAnswer {
    access_token: String,
    expires_in: i64,
    refresh_token: Option<String>,
    #[serde(default)]
    scope: String,
}

#[derive(Deserialize)]
struct TokenError {
    error: String,
}

impl Authority {
    pub fn new(transport: Transport, endpoints: Endpoints, patience: Duration) -> Self {
        Self {
            transport,
            endpoints,
            patience,
        }
    }

    /// Opens the consent page and waits for the answer of the user.
    pub async fn consent(
        &self,
        client: &Client,
        browser: &Arc<dyn Browser>,
    ) -> CoreResult<Consent> {
        let loopback = Loopback::open().await?;
        let attempt = Attempt::new(loopback.address())?;
        let url = self.consent_page(client, &attempt)?;
        open(browser, url).await?;
        match timeout(self.patience, loopback.reply(&attempt.state)).await {
            Ok(Reply::Code(code)) => self.exchange(client, &attempt, &code).await,
            Ok(Reply::Declined) | Err(_) => Err(CoreError::ConnectionInterrupted),
        }
    }

    fn consent_page(&self, client: &Client, attempt: &Attempt) -> CoreResult<String> {
        let parameters = [
            ("client_id", client.id.as_str()),
            ("redirect_uri", attempt.redirect_uri.as_str()),
            ("response_type", "code"),
            ("scope", &SCOPES.join(" ")),
            ("code_challenge", &attempt.challenge()),
            ("code_challenge_method", "S256"),
            ("state", attempt.state.expose()),
            ("access_type", "offline"),
            // Google only gives a refresh token at the first consent otherwise.
            ("prompt", "consent"),
        ];
        with_parameters(&self.endpoints.authorize, &parameters).map(String::from)
    }

    async fn exchange(
        &self,
        client: &Client,
        attempt: &Attempt,
        code: &Secret,
    ) -> CoreResult<Consent> {
        let answer = self.token(client, &attempt.exchange(code)).await?;
        let granted: Vec<_> = answer.scope.split(' ').collect();
        if !SCOPES.iter().all(|scope| granted.contains(scope)) {
            return Err(CoreError::PlatformRefused(
                "every box of the consent page has to be ticked".to_owned(),
            ));
        }
        let refresh = answer.refresh_token.ok_or_else(|| {
            CoreError::PlatformUnavailable("the answer holds no lasting access".to_owned())
        })?;
        Ok(Consent {
            access: AccessToken {
                token: Secret::new(answer.access_token),
                lasts: SignedDuration::from_secs(answer.expires_in),
            },
            refresh: Secret::new(refresh),
        })
    }

    pub async fn refresh(&self, client: &Client, refresh: &Secret) -> CoreResult<AccessToken> {
        let fields = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.expose()),
        ];
        let answer = self.token(client, &fields).await?;
        Ok(AccessToken {
            token: Secret::new(answer.access_token),
            lasts: SignedDuration::from_secs(answer.expires_in),
        })
    }

    /// Withdraws the consent given to the whole project, whichever of its tokens is told.
    pub async fn revoke(&self, token: &Secret) -> CoreResult<()> {
        let fields = [("token", token.expose())];
        let answer = self
            .transport
            .post_form(&self.endpoints.revoke, &fields)
            .await?;
        if answer.status.is_success() {
            return Ok(());
        }
        Err(refusal(&answer))
    }

    /// The page that asks for the consent, and what Google says of a code that it never made:
    /// `invalid_grant` once it has recognised the client.
    pub async fn check(
        &self,
        client: &Client,
        redirect_uri: String,
    ) -> CoreResult<(String, &'static str)> {
        let attempt = Attempt::new(redirect_uri)?;
        let page = self.consent_page(client, &attempt)?;
        let made_up = attempt.exchange(&attempt.state);
        let answer = self.ask_token(client, &made_up).await?;
        let error = known_error(&answer).ok_or_else(|| refusal(&answer))?;
        Ok((page, error))
    }

    async fn token(&self, client: &Client, fields: &[(&str, &str)]) -> CoreResult<TokenAnswer> {
        let answer = self.ask_token(client, fields).await?;
        if answer.status.is_success() {
            answer.json()
        } else {
            Err(refusal(&answer))
        }
    }

    async fn ask_token(&self, client: &Client, fields: &[(&str, &str)]) -> CoreResult<Answer> {
        let mut all = vec![
            ("client_id", client.id.as_str()),
            ("client_secret", client.secret.expose()),
        ];
        all.extend(fields);
        self.transport.post_form(&self.endpoints.token, &all).await
    }
}

impl Attempt {
    fn new(redirect_uri: String) -> CoreResult<Self> {
        Ok(Self {
            state: random()?,
            verifier: random()?,
            redirect_uri,
        })
    }

    fn exchange<'a>(&'a self, code: &'a Secret) -> [(&'a str, &'a str); 4] {
        [
            ("grant_type", "authorization_code"),
            ("code", code.expose()),
            ("code_verifier", self.verifier.expose()),
            ("redirect_uri", &self.redirect_uri),
        ]
    }

    fn challenge(&self) -> String {
        URL_SAFE_NO_PAD.encode(Sha256::digest(self.verifier.expose()))
    }
}

fn random() -> CoreResult<Secret> {
    let mut bytes = [0; RANDOM_BYTES];
    getrandom::fill(&mut bytes).map_err(|error| CoreError::System(error.to_string()))?;
    Ok(Secret::new(URL_SAFE_NO_PAD.encode(bytes)))
}

async fn open(browser: &Arc<dyn Browser>, url: String) -> CoreResult<()> {
    let browser = Arc::clone(browser);
    tokio::task::spawn_blocking(move || browser.open(&url))
        .await
        .map_err(|_| CoreError::Internal("the browser could not be opened".to_owned()))?
}

fn known_error(answer: &Answer) -> Option<&'static str> {
    let body: TokenError = answer.json().ok()?;
    KNOWN_ERRORS.into_iter().find(|known| *known == body.error)
}

fn refusal(answer: &Answer) -> CoreError {
    match known_error(answer) {
        Some("invalid_grant") => {
            CoreError::PlatformRefused("the access expired or was withdrawn".to_owned())
        }
        Some("invalid_client" | "unauthorized_client" | "deleted_client") => {
            CoreError::PlatformRefused(
                "Google does not accept this client: check its ID and its secret".to_owned(),
            )
        }
        _ if answer.status == StatusCode::TOO_MANY_REQUESTS => CoreError::RateLimited {
            retry_after_secs: answer.retry_after_secs,
        },
        error => failure(answer.status, error),
    }
}
