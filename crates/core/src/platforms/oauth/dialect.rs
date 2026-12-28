//! What sets each authority apart: same flow, other names.

use std::fmt::Write;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

/// How the verifier of PKCE is shown to the authority.
#[derive(Clone, Copy)]
pub(in crate::platforms) enum Challenge {
    /// RFC 7636.
    Base64Url,
    /// What `TikTok` asks of desktop applications instead.
    Hex,
}

/// How an access is taken back.
#[derive(Clone, Copy)]
pub(in crate::platforms) enum Revocation {
    /// With its refresh token alone.
    RefreshToken,
    /// With an access token and the client: the refresh token is first used to get one.
    AccessTokenAndClient,
}

pub(in crate::platforms) struct Dialect {
    /// Named in the errors.
    pub name: &'static str,
    /// Name of the field that holds the identifier of the client.
    pub client_field: &'static str,
    pub scopes: &'static [&'static str],
    /// Between the scopes, asked and granted.
    pub separator: char,
    pub challenge: Challenge,
    /// Added to the consent page.
    pub consent_extras: &'static [(&'static str, &'static str)],
    /// Path that the browser is sent back to, as the client registered it.
    pub callback: &'static str,
    pub revocation: Revocation,
}

/// Addresses of an authority.
#[derive(Clone)]
pub(in crate::platforms) struct Endpoints {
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

    pub fn tiktok() -> Self {
        Self {
            authorize: "https://www.tiktok.com/v2/auth/authorize/".to_owned(),
            token: "https://open.tiktokapis.com/v2/oauth/token/".to_owned(),
            revoke: "https://open.tiktokapis.com/v2/oauth/revoke/".to_owned(),
        }
    }
}

/// <https://developers.google.com/identity/protocols/oauth2/native-app>
pub(in crate::platforms) const GOOGLE: Dialect = Dialect {
    name: "Google",
    client_field: "client_id",
    scopes: &[
        "https://www.googleapis.com/auth/youtube.readonly",
        "https://www.googleapis.com/auth/yt-analytics.readonly",
    ],
    separator: ' ',
    challenge: Challenge::Base64Url,
    consent_extras: &[
        ("access_type", "offline"),
        // Google only gives a refresh token at the first consent otherwise.
        ("prompt", "consent"),
    ],
    callback: "/",
    revocation: Revocation::RefreshToken,
};

/// <https://developers.tiktok.com/doc/login-kit-desktop>
pub(in crate::platforms) const TIKTOK: Dialect = Dialect {
    name: "TikTok",
    client_field: "client_key",
    // The profile gives the name of the account, which its address is made of.
    scopes: &[
        "user.info.basic",
        "user.info.profile",
        "user.info.stats",
        "video.list",
    ],
    separator: ',',
    challenge: Challenge::Hex,
    consent_extras: &[],
    // Registered as `http://127.0.0.1:*/callback/`: the port changes at each connection.
    callback: "/callback/",
    revocation: Revocation::AccessTokenAndClient,
};

impl Challenge {
    pub fn of(self, verifier: &str) -> String {
        let digest = Sha256::digest(verifier);
        match self {
            Self::Base64Url => URL_SAFE_NO_PAD.encode(digest),
            Self::Hex => digest.iter().fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            }),
        }
    }
}

impl Dialect {
    pub fn scope(&self) -> String {
        self.scopes.join(&self.separator.to_string())
    }

    pub fn grants_all(&self, granted: &str) -> bool {
        let granted: Vec<_> = granted.split(self.separator).map(str::trim).collect();
        self.scopes.iter().all(|scope| granted.contains(scope))
    }
}
