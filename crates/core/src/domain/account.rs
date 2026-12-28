use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Account {
    pub member_id: u32,
    pub name: String,
    pub avatar_url: String,
    pub profile_url: String,
    /// Mods anyone can see. Hidden, unpublished and moderated mods are not exposed by Nexus Mods.
    pub public_mod_count: u32,
    #[ts(type = "number")]
    pub unique_downloads: u64,
    pub kudos: u32,
    pub profile_views: u32,
    // Last explicit Nexus Mods flags. Absent for older or incomplete observations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub nexus_status: Option<NexusStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum NexusStatus {
    Banned,
    Deleted,
    NotBanned,
}
