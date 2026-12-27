use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Stable, translatable identifier of a failure. The UI maps it to a localised message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ErrorCode {
    AccountNotFound,
    ApiNotEnabled,
    ConnectionInterrupted,
    ConsentIncomplete,
    InvalidInput,
    ModNotFound,
    Network,
    NexusUnavailable,
    NoChannel,
    NotConnected,
    NotTracking,
    PlatformRefused,
    PlatformUnavailable,
    RateLimited,
    Storage,
    SyncInProgress,
    System,
    TooManyProfiles,
    Internal,
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("no Nexus Mods account matches '{0}'")]
    AccountNotFound(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("mod {0} is not tracked")]
    ModNotFound(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("Nexus Mods answered with an error: {0}")]
    NexusUnavailable(String),
    #[error("no account is being tracked")]
    NotTracking,
    /// The user never gave access to the platform, or took it back.
    #[error("no access to this platform")]
    NotConnected,
    /// Cancelled by the user, or no answer came from the browser.
    #[error("the connection was not completed")]
    ConnectionInterrupted,
    /// The user left out a part of the consent that the application needs.
    #[error("every box of the consent page has to be ticked")]
    ConsentIncomplete,
    /// The account that gave the access publishes no video, and cannot.
    #[error("this account has no channel")]
    NoChannel,
    /// The user has to enable it in the project of their client.
    #[error("'{0}' is not enabled in the project of the client, or since a few minutes only")]
    ApiNotEnabled(String),
    /// The platform does not accept the access, or no longer.
    #[error("the platform refused the access: {0}")]
    PlatformRefused(String),
    #[error("the platform answered with an error: {0}")]
    PlatformUnavailable(String),
    #[error("rate limit reached")]
    RateLimited { retry_after_secs: Option<u64> },
    #[error("storage error: {0}")]
    Storage(String),
    /// The file is not a database, or no longer a complete one: trying again is useless.
    #[error("damaged database: {0}")]
    Damaged(String),
    #[error("a synchronisation is already running")]
    SyncInProgress,
    /// The operating system refused something: starting with it, showing a notification.
    #[error("refused by the system: {0}")]
    System(String),
    #[error("no more than {0} profiles can be followed")]
    TooManyProfiles(usize),
    #[error("internal error: {0}")]
    Internal(String),
}

pub type CoreResult<T> = Result<T, CoreError>;

impl CoreError {
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::AccountNotFound(_) => ErrorCode::AccountNotFound,
            Self::InvalidInput(_) => ErrorCode::InvalidInput,
            Self::ModNotFound(_) => ErrorCode::ModNotFound,
            Self::Network(_) => ErrorCode::Network,
            Self::NexusUnavailable(_) => ErrorCode::NexusUnavailable,
            Self::NotTracking => ErrorCode::NotTracking,
            Self::NotConnected => ErrorCode::NotConnected,
            Self::ConnectionInterrupted => ErrorCode::ConnectionInterrupted,
            Self::ConsentIncomplete => ErrorCode::ConsentIncomplete,
            Self::NoChannel => ErrorCode::NoChannel,
            Self::ApiNotEnabled(_) => ErrorCode::ApiNotEnabled,
            Self::PlatformRefused(_) => ErrorCode::PlatformRefused,
            Self::PlatformUnavailable(_) => ErrorCode::PlatformUnavailable,
            Self::RateLimited { .. } => ErrorCode::RateLimited,
            Self::Storage(_) | Self::Damaged(_) => ErrorCode::Storage,
            Self::SyncInProgress => ErrorCode::SyncInProgress,
            Self::System(_) => ErrorCode::System,
            Self::TooManyProfiles(_) => ErrorCode::TooManyProfiles,
            Self::Internal(_) => ErrorCode::Internal,
        }
    }

    pub fn to_ipc(&self) -> IpcError {
        IpcError {
            code: self.code(),
            message: self.to_string(),
        }
    }
}

/// Error payload every IPC command rejects with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IpcError {
    pub code: ErrorCode,
    /// Technical detail, in English, meant for logs and bug reports rather than for display.
    pub message: String,
}

impl From<CoreError> for IpcError {
    fn from(error: CoreError) -> Self {
        error.to_ipc()
    }
}
