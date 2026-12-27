use jiff::Timestamp;
use serde::Serialize;
use ts_rs::TS;

use crate::error::IpcError;

/// Outcome of one synchronisation, compared with the previous one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SyncReport {
    #[ts(type = "number")]
    pub downloads_gained: i64,
    pub new_endorsements: u32,
    #[ts(type = "number")]
    pub kudos_gained: i64,
    #[ts(type = "number")]
    pub profile_views_gained: i64,
    pub new_mods: u32,
    pub alerts_triggered: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SyncStatus {
    pub running: bool,
    #[ts(type = "string | null")]
    pub last_success_at: Option<Timestamp>,
    #[ts(type = "string | null")]
    pub next_sync_at: Option<Timestamp>,
    /// Set when the latest attempt failed, cleared by the next success.
    pub last_error: Option<IpcError>,
}

/// Payload of `sync-status-changed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SyncStatusChanged {
    /// Profile concerned, which may not be the one on screen.
    pub member_id: u32,
    pub status: SyncStatus,
}

/// Payload of `data-changed`: statistics, activity or alerts of a profile are no longer the same.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DataChanged {
    pub member_id: u32,
}
