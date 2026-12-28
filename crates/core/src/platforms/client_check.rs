//! Checks the client of a user without any consent. Only for `examples/youtube_client.rs`.

use super::grant::{ConsentWith, consent};
use super::services::Services;
use crate::domain::{AccessGrant, Platform};
use crate::error::{CoreError, CoreResult};

pub struct ClientCheck {
    /// Where the user would be asked for a consent. Holds the client ID, but not its secret.
    pub consent_page: String,
    /// `invalid_grant` when the client and its secret are right.
    pub error: &'static str,
}

pub async fn check_youtube_client(
    app_version: &str,
    client_id: String,
    client_secret: String,
    port: u16,
) -> CoreResult<ClientCheck> {
    let grant = AccessGrant::Client {
        client_id,
        client_secret,
    };
    let given = consent(Platform::Youtube, grant)?;
    let ConsentWith::Client(client) = given else {
        return Err(CoreError::Internal("a client was given".to_owned()));
    };
    let google = Services::new(app_version)?.google;
    let redirect_uri = format!("http://127.0.0.1:{port}");
    let (consent_page, error) = google.check(&client, redirect_uri).await?;
    Ok(ClientCheck {
        consent_page,
        error,
    })
}
