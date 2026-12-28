//! One request for a consent, and what is needed to check its answer.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use super::Dialect;
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

/// 43 characters once written, the least that PKCE accepts.
const RANDOM_BYTES: usize = 32;

/// What ties the answer of the browser to the question.
pub(super) struct Attempt {
    pub state: Secret,
    pub verifier: Secret,
    pub redirect_uri: String,
}

impl Attempt {
    pub fn new(redirect_uri: String) -> CoreResult<Self> {
        Ok(Self {
            state: random()?,
            verifier: random()?,
            redirect_uri,
        })
    }

    pub fn exchange<'a>(&'a self, code: &'a Secret) -> [(&'a str, &'a str); 4] {
        [
            ("grant_type", "authorization_code"),
            ("code", code.expose()),
            ("code_verifier", self.verifier.expose()),
            ("redirect_uri", &self.redirect_uri),
        ]
    }

    pub fn challenge(&self, dialect: &Dialect) -> String {
        dialect.challenge.of(self.verifier.expose())
    }
}

fn random() -> CoreResult<Secret> {
    let mut bytes = [0; RANDOM_BYTES];
    getrandom::fill(&mut bytes).map_err(|error| CoreError::System(error.to_string()))?;
    Ok(Secret::new(URL_SAFE_NO_PAD.encode(bytes)))
}
