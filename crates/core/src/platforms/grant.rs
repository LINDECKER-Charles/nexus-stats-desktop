//! What the user pastes, checked before it is used.

use super::oauth::Client;
use crate::domain::AccessGrant;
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

pub(super) fn consent(grant: AccessGrant) -> CoreResult<ConsentWith> {
    match grant {
        AccessGrant::KnownClient => Ok(ConsentWith::KnownClient),
        AccessGrant::Client {
            client_id,
            client_secret,
        } => {
            let id = pasted(&client_id, "client ID", MAX_CLIENT_FIELD)?;
            // The ID goes to the address bar of the browser: the secret must not be taken for it.
            if !id.ends_with(CLIENT_ID_SUFFIX) {
                return Err(CoreError::InvalidInput(format!(
                    "a client ID ends with '{CLIENT_ID_SUFFIX}'"
                )));
            }
            let secret = pasted(&client_secret, "client secret", MAX_CLIENT_FIELD)?;
            Ok(ConsentWith::Client(Client {
                id,
                secret: Secret::new(secret),
            }))
        }
        AccessGrant::Token { .. } => Err(unsuited()),
    }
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
