//! Access to the public Nexus Mods API.

use async_trait::async_trait;
use jiff::Timestamp;

use crate::domain::{Account, MonthPoint};
use crate::error::CoreResult;

mod client;
#[cfg(test)]
mod client_history_tests;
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
    /// Where `endorsements_before` resumes to read them. `None` starts from the latest one.
    pub history_cursor: Option<String>,
}

/// One step back into the endorsements of a mod.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EndorsementPage {
    /// Oldest first.
    pub items: Vec<RemoteEndorsement>,
    /// Instant of the oldest endorsement of the page, including those of deleted accounts, which
    /// are not in `items`.
    pub oldest_at: Option<Timestamp>,
    /// Resume point towards older endorsements. `None` when there are none.
    pub older: Option<String>,
}

/// Nexus Mods silently serves 20 months at most, whatever is asked.
pub const MONTHS_PER_PAGE: u32 = 20;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MonthlyPage {
    /// Oldest first.
    pub months: Vec<MonthPoint>,
    pub has_older: bool,
}

/// A video published elsewhere, as Nexus Mods describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteVideo {
    pub title: String,
    pub thumbnail_url: Option<String>,
}

/// What the application needs from Nexus Mods. Implementations are read-only.
#[async_trait]
pub trait NexusApi: Send + Sync {
    async fn account_by_name(&self, name: &str) -> CoreResult<Option<Account>>;

    async fn account_by_id(&self, member_id: u32) -> CoreResult<Option<Account>>;

    /// Every public mod uploaded by the member.
    async fn mods_of(&self, member_id: u32) -> CoreResult<Vec<RemoteMod>>;

    /// Account-wide downloads per month. Page 1 holds the latest `MONTHS_PER_PAGE` months.
    async fn monthly_downloads(&self, member_id: u32, page: u32) -> CoreResult<MonthlyPage>;

    /// Latest endorsements of a mod, going back to `since` at most.
    async fn latest_endorsements(
        &self,
        mod_uid: &str,
        since: Timestamp,
    ) -> CoreResult<EndorsementBatch>;

    /// Endorsements given after `cursor`.
    async fn endorsements_after(&self, mod_uid: &str, cursor: &str)
    -> CoreResult<EndorsementBatch>;

    /// A single page of the endorsements given before `cursor`, or of the latest ones.
    async fn endorsements_before(
        &self,
        mod_uid: &str,
        cursor: Option<&str>,
    ) -> CoreResult<EndorsementPage>;

    /// Describes a `YouTube` video, the only kind that Nexus Mods reads. One that does not exist is
    /// an error.
    async fn external_video(&self, url: &str) -> CoreResult<RemoteVideo>;
}
