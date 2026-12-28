//! What the user pastes, checked before it is used.

use super::oauth::Client;
use crate::domain::{AccessGrant, Platform};
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

const CLIENT_ID_SUFFIX: &str = ".apps.googleusercontent.com";
const MAX_CLIENT_FIELD: usize = 512;
/// Several times what Instagram gives, and still within what the store of Windows takes.
const MAX_TOKEN: usize = 2048;

pub(super) enum ConsentWith {
    KnownClient,
    Client(Client),
}

pub(super) fn public_client_id(platform: Platform, value: &str) -> CoreResult<String> {
    let id = pasted(value, "client ID", MAX_CLIENT_FIELD)?;
    if platform == Platform::Youtube && !id.ends_with(CLIENT_ID_SUFFIX) {
        return Err(CoreError::InvalidInput(format!(
            "a client ID ends with '{CLIENT_ID_SUFFIX}'"
        )));
    }
    Ok(id)
}

pub(super) fn consent(platform: Platform, grant: AccessGrant) -> CoreResult<ConsentWith> {
    match grant {
        AccessGrant::KnownClient => Ok(ConsentWith::KnownClient),
        AccessGrant::Client {
            client_id,
            client_secret,
        } => {
            let id = public_client_id(platform, &client_id)?;
            let secret = pasted(&client_secret, "client secret", MAX_CLIENT_FIELD)?;
            check_order(&id, &secret)?;
            Ok(ConsentWith::Client(Client {
                id,
                secret: Secret::new(secret),
            }))
        }
        AccessGrant::Token { .. } => Err(unsuited()),
    }
}

/// The ID goes to the address bar of the browser: the secret must not be taken for it. Only Google
/// gives its IDs a form that tells them apart; `TikTok` documents none.
fn check_order(id: &str, secret: &str) -> CoreResult<()> {
    if id == secret {
        return Err(CoreError::InvalidInput(
            "the client ID and its secret are the same".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn token(grant: &AccessGrant) -> CoreResult<Secret> {
    match grant {
        AccessGrant::Token { token } => pasted(token, "token", MAX_TOKEN).map(Secret::new),
        AccessGrant::KnownClient | AccessGrant::Client { .. } => Err(unsuited()),
    }
}

fn pasted(text: &str, what: &str, max_length: usize) -> CoreResult<String> {
    let text = text.trim();
    let problem = if text.is_empty() {
        "is missing"
    } else if text.len() > max_length {
        "is too long"
    } else if !text.chars().all(|letter| letter.is_ascii_graphic()) {
        "holds spaces or unexpected characters"
    } else {
        return Ok(text.to_owned());
    };
    Err(CoreError::InvalidInput(format!("the {what} {problem}")))
}

fn unsuited() -> CoreError {
    CoreError::InvalidInput("this platform is not connected this way".to_owned())
}
