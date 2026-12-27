use serde::Serialize;
use ts_rs::TS;

/// Stable, translatable identifier of a failure. The UI maps it to a localised message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ErrorCode {
    AccountNotFound,
    AlreadyExists,
    InvalidInput,
    ModNotFound,
    Network,
    NexusUnavailable,
    NotTracking,
    RateLimited,
    ShortLink,
    Storage,
    SyncInProgress,
    System,
    TooManyProfiles,
    UnsupportedLink,
    Internal,
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("no Nexus Mods account matches '{0}'")]
    AccountNotFound(String),
    /// The same account or video is already recorded, maybe from another form of its link.
    #[error("{0} is already recorded")]
    AlreadyExists(String),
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
    #[error("Nexus Mods rate limit reached")]
    RateLimited { retry_after_secs: Option<u64> },
    /// Only the website knows where such a link leads, and it is never asked.
    #[error("a short link does not tell what it leads to")]
    ShortLink,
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
    /// Another website, or another page than the one expected.
    #[error("unsupported link: {0}")]
    UnsupportedLink(String),
    #[error("internal error: {0}")]
    Internal(String),
}

pub type CoreResult<T> = Result<T, CoreError>;

impl CoreError {
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::AccountNotFound(_) => ErrorCode::AccountNotFound,
            Self::AlreadyExists(_) => ErrorCode::AlreadyExists,
            Self::InvalidInput(_) => ErrorCode::InvalidInput,
            Self::ModNotFound(_) => ErrorCode::ModNotFound,
            Self::Network(_) => ErrorCode::Network,
            Self::NexusUnavailable(_) => ErrorCode::NexusUnavailable,
            Self::NotTracking => ErrorCode::NotTracking,
            Self::RateLimited { .. } => ErrorCode::RateLimited,
            Self::ShortLink => ErrorCode::ShortLink,
            Self::Storage(_) | Self::Damaged(_) => ErrorCode::Storage,
            Self::SyncInProgress => ErrorCode::SyncInProgress,
            Self::System(_) => ErrorCode::System,
            Self::TooManyProfiles(_) => ErrorCode::TooManyProfiles,
            Self::UnsupportedLink(_) => ErrorCode::UnsupportedLink,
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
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
