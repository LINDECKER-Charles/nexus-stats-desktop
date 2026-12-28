//! OAuth 2.0 for installed applications: consent in the browser, PKCE and a loopback address.
//!
//! Each authority speaks its own [`Dialect`] of it.

mod attempt;
mod dialect;

use std::sync::Arc;
use std::time::Duration;

use jiff::SignedDuration;
use reqwest::StatusCode;
use serde::Deserialize;
use tokio::time::timeout;

use self::attempt::Attempt;
use self::dialect::Revocation;
pub(super) use self::dialect::{Dialect, Endpoints, GOOGLE, TIKTOK};
use super::loopback::{Loopback, Reply};
use super::transport::{Answer, Transport, failure, with_parameters};
use super::{BrokerCode, Browser};
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

/// Errors worth telling, of every authority. The others are not: only a known word is sure to hold
/// no secret.
const KNOWN_ERRORS: [&str; 12] = [
    "invalid_grant",
    "invalid_client",
    "unauthorized_client",
    "deleted_client",
    "invalid_request",
    "invalid_scope",
    "redirect_uri_mismatch",
    "unsupported_grant_type",
    "unsupported_response_type",
    "access_denied",
    "server_error",
    "temporarily_unavailable",
];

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

#[derive(Debug)]
pub(super) struct Refreshed {
    pub access: AccessToken,
    /// When the authority replaces the refresh token, which the former one then stops working.
    pub refresh: Option<Secret>,
}

pub(super) struct Authority {
    transport: Transport,
    dialect: &'static Dialect,
    endpoints: Endpoints,
    /// How long the user has to answer.
    patience: Duration,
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
    pub fn new(
        transport: Transport,
        dialect: &'static Dialect,
        endpoints: Endpoints,
        patience: Duration,
    ) -> Self {
        Self {
            transport,
            dialect,
            endpoints,
            patience,
        }
    }

    pub const fn name(&self) -> &'static str {
        self.dialect.name
    }

    /// Opens the consent page and waits for the answer of the user.
    pub async fn consent(
        &self,
        client: &Client,
        browser: &Arc<dyn Browser>,
    ) -> CoreResult<Consent> {
        let (attempt, code) = self.visit(&client.id, browser).await?;
        self.exchange(client, &attempt, &code).await
    }

    pub async fn broker_code(
        &self,
        id: &str,
        browser: &Arc<dyn Browser>,
    ) -> CoreResult<BrokerCode> {
        let (attempt, code) = self.visit(id, browser).await?;
        Ok(BrokerCode {
            code,
            redirect_uri: attempt.redirect_uri,
            verifier: attempt.verifier,
        })
    }

    async fn visit(&self, id: &str, browser: &Arc<dyn Browser>) -> CoreResult<(Attempt, Secret)> {
        let loopback = Loopback::open(self.dialect.callback).await?;
        let attempt = Attempt::new(loopback.address())?;
        let url = self.consent_page(id, &attempt)?;
        open(browser, url).await?;
        match timeout(self.patience, loopback.reply(&attempt.state)).await {
            Ok(Reply::Code(code)) => Ok((attempt, code)),
            Ok(Reply::Declined) | Err(_) => Err(CoreError::ConnectionInterrupted),
        }
    }

    fn consent_page(&self, id: &str, attempt: &Attempt) -> CoreResult<String> {
        let (scope, challenge) = (self.dialect.scope(), attempt.challenge(self.dialect));
        let mut parameters = vec![
            (self.dialect.client_field, id),
            ("redirect_uri", attempt.redirect_uri.as_str()),
            ("response_type", "code"),
            ("scope", &scope),
            ("code_challenge", &challenge),
            ("code_challenge_method", "S256"),
            ("state", attempt.state.expose()),
        ];
        parameters.extend_from_slice(self.dialect.consent_extras);
        with_parameters(&self.endpoints.authorize, &parameters).map(String::from)
    }

    async fn exchange(
        &self,
        client: &Client,
        attempt: &Attempt,
        code: &Secret,
    ) -> CoreResult<Consent> {
        let answer = self.token(client, &attempt.exchange(code)).await?;
        if !self.dialect.grants_all(&answer.scope) {
            return Err(CoreError::ConsentIncomplete);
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

    pub async fn refresh(&self, client: &Client, refresh: &Secret) -> CoreResult<Refreshed> {
        let fields = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.expose()),
        ];
        let answer = self.token(client, &fields).await?;
        Ok(Refreshed {
            access: AccessToken {
                token: Secret::new(answer.access_token),
                lasts: SignedDuration::from_secs(answer.expires_in),
            },
            refresh: answer
                .refresh_token
                .filter(|new| new != refresh.expose())
                .map(Secret::new),
        })
    }

    /// Withdraws the consent given to the client.
    pub async fn withdraw(&self, client: &Client, refresh: &Secret) -> CoreResult<()> {
        match self.dialect.revocation {
            Revocation::RefreshToken => self.revoke(None, refresh).await,
            Revocation::AccessTokenAndClient => {
                let refreshed = self.refresh(client, refresh).await?;
                self.revoke(Some(client), &refreshed.access.token).await
            }
        }
    }

    async fn revoke(&self, client: Option<&Client>, token: &Secret) -> CoreResult<()> {
        let mut fields = vec![("token", token.expose())];
        fields.extend(
            client
                .into_iter()
                .flat_map(|client| self.credentials(client)),
        );
        let answer = self
            .transport
            .post_form(&self.endpoints.revoke, &fields)
            .await?;
        if answer.status.is_success() && known_error(&answer).is_none() {
            return Ok(());
        }
        Err(self.refusal(&answer))
    }

    /// The page that asks for the consent, and what the authority says of a code that it never
    /// made: `invalid_grant` once it has recognised the client.
    pub async fn check(
        &self,
        client: &Client,
        redirect_uri: String,
    ) -> CoreResult<(String, &'static str)> {
        let attempt = Attempt::new(redirect_uri)?;
        let page = self.consent_page(&client.id, &attempt)?;
        let made_up = attempt.exchange(&attempt.state);
        let answer = self.ask_token(client, &made_up).await?;
        let error = known_error(&answer).ok_or_else(|| self.refusal(&answer))?;
        Ok((page, error))
    }

    /// Some authorities say that they refuse with a success.
    async fn token(&self, client: &Client, fields: &[(&str, &str)]) -> CoreResult<TokenAnswer> {
        let answer = self.ask_token(client, fields).await?;
        if answer.status.is_success() && known_error(&answer).is_none() {
            answer.json()
        } else {
            Err(self.refusal(&answer))
        }
    }

    async fn ask_token(&self, client: &Client, fields: &[(&str, &str)]) -> CoreResult<Answer> {
        let mut all = self.credentials(client).to_vec();
        all.extend(fields);
        self.transport.post_form(&self.endpoints.token, &all).await
    }

    fn credentials<'a>(&self, client: &'a Client) -> [(&'static str, &'a str); 2] {
        [
            (self.dialect.client_field, client.id.as_str()),
            ("client_secret", client.secret.expose()),
        ]
    }

    fn refusal(&self, answer: &Answer) -> CoreError {
        match known_error(answer) {
            Some("invalid_grant") => {
                CoreError::PlatformRefused("the access expired or was withdrawn".to_owned())
            }
            Some("invalid_client" | "unauthorized_client" | "deleted_client") => {
                CoreError::PlatformRefused(format!(
                    "{} does not accept this client: check its ID and its secret",
                    self.dialect.name
                ))
            }
            _ if answer.status == StatusCode::TOO_MANY_REQUESTS => CoreError::RateLimited {
                retry_after_secs: answer.retry_after_secs,
            },
            error => failure(answer.status, error),
        }
    }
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
