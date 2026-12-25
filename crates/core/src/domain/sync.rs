use jiff::Timestamp;
use serde::Serialize;
use ts_rs::TS;

use super::{Account, Settings};
use crate::error::IpcError;

/// Outcome of one synchronisation, compared with the previous one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SyncReport {
    #[ts(type = "number")]
    pub downloads_gained: i64,
    pub new_endorsements: u32,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FormFactor {
    Desktop,
    Mobile,
}

/// Everything the UI needs before drawing its first screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Bootstrap {
    pub app_version: String,
    pub form_factor: FormFactor,
    /// `null` until the user picks the account to track.
    pub account: Option<Account>,
    pub settings: Settings,
    pub sync: SyncStatus,
}
