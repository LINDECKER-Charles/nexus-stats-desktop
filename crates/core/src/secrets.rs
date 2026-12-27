//! Where the accesses given by the user are kept. The application crate provides the credential
//! store of the operating system: nothing secret goes to the databases, the logs or the UI.

use crate::error::CoreResult;

/// Hides its content from `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub const fn new(value: String) -> Self {
        Self(value)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Secret(..)")
    }
}

/// Calls may block, on a prompt of the system for example.
pub trait SecretStore: Send + Sync {
    fn read(&self, name: &str) -> CoreResult<Option<Secret>>;
    fn write(&self, name: &str, secret: &Secret) -> CoreResult<()>;
    /// Does nothing when there is none.
    fn delete(&self, name: &str) -> CoreResult<()>;
}
