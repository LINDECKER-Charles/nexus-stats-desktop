//! Platforms on which authors publish their videos, read with the access that each user gives to
//! their own account.

mod access;
mod broker;
mod caption;
#[doc(hidden)]
pub mod client_check;
mod grant;
mod instagram;
mod live;
mod loopback;
mod oauth;
mod services;
#[cfg(test)]
mod tests;
mod tiktok;
mod transport;
mod vault;
mod youtube;

use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::Date;

use crate::domain::{AccessKind, Platform, VideoCounts, Visibility};
use crate::error::CoreResult;
use crate::secrets::Secret;

pub use access::Accesses;
pub use broker::{BrokerCode, SocialBroker};

/// Account that the access belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteChannel {
    pub external_id: String,
    pub name: String,
    pub url: String,
    /// `None` when hidden.
    pub followers: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteVideo {
    pub external_id: String,
    pub url: String,
    pub title: String,
    pub description: String,
    pub thumbnail_url: Option<String>,
    pub visibility: Visibility,
    pub published_at: Timestamp,
    pub counts: VideoCounts,
}

/// What the platform says a video gained on a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteGain {
    pub external_id: String,
    pub day: Date,
    pub counts: VideoCounts,
}

/// Lets one platform be read. Stateless: accesses are renewed and kept by `Connections`.
///
/// Fails with `PlatformRefused` only when the access itself is no longer accepted: the user then
/// has to connect again. Anything temporary is `Network`, `RateLimited` or `PlatformUnavailable`.
#[async_trait]
pub trait VideoPlatform: Send + Sync {
    fn platform(&self) -> Platform;

    async fn channel(&self, token: &Secret) -> CoreResult<RemoteChannel>;

    /// Every video of the channel, with its counters. Complete or failed: one that is missing was
    /// removed by its author.
    async fn videos(&self, token: &Secret) -> CoreResult<Vec<RemoteVideo>>;

    /// Gains of each day, the latest ones being unknown yet. `None` when the platform has no such
    /// figures.
    async fn gains(
        &self,
        token: &Secret,
        external_ids: &[String],
        from: Date,
        to: Date,
    ) -> CoreResult<Option<Vec<RemoteGain>>>;
}

/// Accesses of the user to the platforms, by profile.
#[async_trait]
pub trait Connections: Send + Sync {
    fn kind(&self, platform: Platform) -> AccessKind;

    fn reader(&self, platform: Platform) -> &dyn VideoPlatform;

    /// A token accepted right now, renewed when needed. Fails with `NotConnected` without any, and
    /// `PlatformRefused` when the platform took it back.
    async fn token(&self, member_id: u32, platform: Platform) -> CoreResult<Secret>;

    /// Another token than the one that the platform just refused, which may only be out of date: the
    /// clock of the computer is wrong, or it slept. Fails as `token` does.
    async fn renew(
        &self,
        member_id: u32,
        platform: Platform,
        refused: &Secret,
    ) -> CoreResult<Secret>;

    /// Forgets the access, and hands it over for `withdraw`.
    async fn forget(&self, member_id: u32, platform: Platform) -> CoreResult<Option<Secret>>;

    /// Asks the platform to end an access that was forgotten. Best effort, and may take a while:
    /// whatever has to be erased goes first, since the application may be closed meanwhile.
    async fn withdraw(&self, platform: Platform, access: Secret);

    /// Forgets the client that the profiles share. Each access keeps working with its own.
    async fn forget_client(&self, platform: Platform) -> CoreResult<()>;
}

/// Shows a page of a platform to the user.
pub trait Browser: Send + Sync {
    /// The address must not be written in a log, nor repeated in an error.
    fn open(&self, url: &str) -> CoreResult<()>;
}
