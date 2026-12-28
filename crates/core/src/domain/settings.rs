use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum LanguagePreference {
    System,
    En,
    Fr,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
#[allow(clippy::struct_excessive_bools)] // Independent switches, not a state.
pub struct Settings {
    pub language: LanguagePreference,
    /// Between 15 and 720.
    pub sync_interval_minutes: u32,
    pub notifications_enabled: bool,
    pub daily_digest_enabled: bool,
    /// Local time, `HH:MM`.
    pub daily_digest_time: String,
    /// Desktop only.
    pub launch_at_startup: bool,
    /// Desktop only: closing the window keeps the app running in the system tray.
    pub close_to_tray: bool,
    /// Unlisted videos are read like public ones; private ones never are.
    pub follow_unlisted_videos: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: LanguagePreference::System,
            sync_interval_minutes: 30,
            notifications_enabled: true,
            daily_digest_enabled: true,
            daily_digest_time: "20:00".to_owned(),
            launch_at_startup: false,
            close_to_tray: true,
            follow_unlisted_videos: true,
        }
    }
}
