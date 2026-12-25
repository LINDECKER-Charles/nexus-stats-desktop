//! Access to the public Nexus Mods API.

use async_trait::async_trait;
use jiff::Timestamp;

use crate::domain::{Account, MonthPoint};
use crate::error::CoreResult;

mod client;
#[cfg(test)]
mod client_tests;
mod dto;
mod links;
mod queries;
mod transport;

pub use client::NexusClient;
pub(crate) use links::{mod_url, profile_url};

/// A mod as Nexus Mods publishes it at one point in time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteMod {
    pub uid: String,
    pub mod_id: u32,
    pub name: String,
    pub game_name: String,
    pub game_domain: String,
    pub category: Option<String>,
    pub version: String,
    pub thumbnail_url: Option<String>,
    pub adult_content: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub downloads: u64,
    pub endorsements: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteEndorsement {
    pub member_id: u32,
    pub member_name: String,
    pub member_avatar_url: Option<String>,
    pub endorsed_at: Timestamp,
}

/// Endorsements of one mod, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EndorsementBatch {
    pub items: Vec<RemoteEndorsement>,
    /// Resume point for the next incremental fetch. `None` when the mod has no endorsement yet.
    pub cursor: Option<String>,
    /// Older endorsements exist but were left out.
    pub truncated: bool,
}

/// What the application needs from Nexus Mods. Implementations are read-only.
#[async_trait]
pub trait NexusApi: Send + Sync {
    async fn account_by_name(&self, name: &str) -> CoreResult<Option<Account>>;

    async fn account_by_id(&self, member_id: u32) -> CoreResult<Option<Account>>;

    /// Every public mod uploaded by the member.
    async fn mods_of(&self, member_id: u32) -> CoreResult<Vec<RemoteMod>>;

    /// Account-wide downloads per month, oldest first, 12 months at most.
    async fn monthly_downloads(&self, member_id: u32) -> CoreResult<Vec<MonthPoint>>;

    /// Latest endorsements of a mod, going back to `since` at most.
    async fn latest_endorsements(
        &self,
        mod_uid: &str,
        since: Timestamp,
    ) -> CoreResult<EndorsementBatch>;

    /// Endorsements given after `cursor`.
    async fn endorsements_after(&self, mod_uid: &str, cursor: &str)
    -> CoreResult<EndorsementBatch>;
}
