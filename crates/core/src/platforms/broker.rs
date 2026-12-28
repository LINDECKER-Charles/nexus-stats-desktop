//! Server-managed consents. The desktop knows the public client identifier and short-lived
//! tokens. Only an explicit migration ever hands a local refresh token to the broker.

use async_trait::async_trait;

use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

/// The proof for this one browser visit. Never serialised to the UI or printed.
pub struct BrokerCode {
    pub code: Secret,
    pub redirect_uri: String,
    pub verifier: Secret,
}

#[async_trait]
pub trait SocialBroker: Send + Sync {
    fn client_id(&self, platform: Platform) -> Option<String>;

    /// None means this slot is autonomous. An unreachable server, a removed grant or uncertain
    /// ownership must be an error, never permission to rotate a refresh token locally.
    async fn token(
        &self,
        member: u32,
        platform: Platform,
        refused: Option<&Secret>,
    ) -> CoreResult<Option<Secret>>;

    /// True only after durable acceptance for this channel. Must be safe to repeat after timeout.
    async fn import(
        &self,
        member: u32,
        platform: Platform,
        external_id: &str,
        client_id: &str,
        refresh: &Secret,
    ) -> CoreResult<bool>;

    /// False only for a local grant. The broker owns revocation of any grant it removes.
    async fn remove(&self, member: u32, platform: Platform) -> CoreResult<bool>;

    async fn exchange(
        &self,
        member: u32,
        platform: Platform,
        request: BrokerCode,
    ) -> CoreResult<Secret>;

    async fn confirm(&self, member: u32, platform: Platform, external_id: &str) -> CoreResult<()>;
}

/// Transport errors can quote a body or URL. Only the classification may reach a log or the UI.
pub(super) fn redacted(error: CoreError) -> CoreError {
    match error {
        CoreError::Network(_) => CoreError::Network("social broker unreachable".to_owned()),
        CoreError::PlatformRefused(_) => CoreError::PlatformRefused("access refused".to_owned()),
        CoreError::NotConnected
        | CoreError::ConnectionInterrupted
        | CoreError::ConsentIncomplete
        | CoreError::NoChannel
        | CoreError::RateLimited { .. } => error,
        _ => unavailable(),
    }
}

pub(super) fn unavailable() -> CoreError {
    CoreError::PlatformUnavailable("social broker unavailable".to_owned())
}
