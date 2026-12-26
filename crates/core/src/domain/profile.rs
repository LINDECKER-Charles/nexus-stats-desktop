use serde::Serialize;
use ts_rs::TS;

use super::{Account, Settings, SyncStatus};

/// A followed account, as listed by the account menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Profile {
    pub account: Account,
    /// Whether it is the one on screen. At most one is.
    pub active: bool,
    /// `null` when its database cannot be read.
    pub unread_activity: Option<u32>,
    pub sync: SyncStatus,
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
    /// In the order they were added. Empty until the user picks a first account.
    pub profiles: Vec<Profile>,
    /// How many can be followed.
    pub profile_limit: u32,
    /// Shared by every profile.
    pub settings: Settings,
}
