//! Videos about the mods, read on the platforms with the access their author gives.
//!
//! Their counters are shown as the platform gave them, next to the previous reading: `YouTube`
//! forbids figures computed from its own.

use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{CounterTotal, ModRef};
use crate::error::IpcError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Platform {
    Youtube,
    Instagram,
    Tiktok,
}

impl Platform {
    pub const ALL: [Self; 3] = [Self::Youtube, Self::Instagram, Self::Tiktok];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum VideoCounter {
    Views,
    Likes,
    Comments,
}

/// Last value of an earlier day or, in an alert, of the reading before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PreviousReading {
    #[ts(type = "number")]
    pub value: u64,
    #[ts(type = "string")]
    pub day: Date,
}

/// Latest value of a counter, as the platform gave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CounterReading {
    #[ts(type = "number")]
    pub value: u64,
    #[ts(type = "string")]
    pub day: Date,
    /// `null` on the first day.
    pub previous: Option<PreviousReading>,
}

/// `null` for what the platform does not give: likes may be hidden, comments turned off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoFigures {
    pub views: Option<CounterReading>,
    pub likes: Option<CounterReading>,
    pub comments: Option<CounterReading>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Visibility {
    Public,
    Unlisted,
    Private,
}

impl Visibility {
    /// A video that is not read is treated like one the platform no longer lists.
    pub fn is_read(self, unlisted: bool) -> bool {
        match self {
            Self::Public => true,
            Self::Unlisted => unlisted,
            Self::Private => false,
        }
    }
}

/// Enough to name a video and open it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoRef {
    #[ts(type = "number")]
    pub id: i64,
    pub platform: Platform,
    pub url: String,
    pub title: String,
    pub thumbnail_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Video {
    #[serde(flatten)]
    pub reference: VideoRef,
    pub visibility: Visibility,
    #[ts(type = "string")]
    pub published_at: Timestamp,
    /// Only the followed ones keep a history and trigger alerts.
    pub followed: bool,
    /// Those that left the public list included.
    pub mods: Vec<ModRef>,
    /// Tracked mods that its description or its title names, when it is linked to none.
    pub suggested_mods: Vec<ModRef>,
    pub figures: VideoFigures,
}

/// Mods a video is about. The former ones are replaced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoLink {
    #[ts(type = "number")]
    pub video_id: i64,
    pub mod_uids: Vec<String>,
}

/// Every video counts once, whatever the number of mods it is linked to. Platforms are never added
/// together: they do not count views the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlatformTotals {
    pub platform: Platform,
    pub videos: u32,
    pub views: CounterTotal,
    pub likes: CounterTotal,
    pub comments: CounterTotal,
}

/// Account of the user on a platform, which is where the videos come from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Channel {
    pub platform: Platform,
    pub name: String,
    pub url: String,
    pub followers: Option<CounterReading>,
    #[ts(type = "string | null")]
    pub last_read_at: Option<Timestamp>,
    /// Set when the latest reading failed, cleared by the next success.
    pub last_error: Option<IpcError>,
    /// Day everything read on the platform is erased, unless the access is given again before.
    /// `null` while the access works.
    #[ts(type = "string | null")]
    pub erased_on: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideosOverview {
    pub channels: Vec<Channel>,
    /// The followed ones, most recently published first.
    pub videos: Vec<Video>,
    /// One entry per connected platform with a followed video.
    pub totals: Vec<PlatformTotals>,
    /// Videos of the channels that are not followed.
    pub not_followed: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoCounts {
    #[ts(type = "number | null")]
    pub views: Option<u64>,
    #[ts(type = "number | null")]
    pub likes: Option<u64>,
    #[ts(type = "number | null")]
    pub comments: Option<u64>,
}

impl VideoCounts {
    pub const fn get(&self, counter: VideoCounter) -> Option<u64> {
        match counter {
            VideoCounter::Views => self.views,
            VideoCounter::Likes => self.likes,
            VideoCounter::Comments => self.comments,
        }
    }

    pub fn is_unknown(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoDay {
    #[ts(type = "string")]
    pub day: Date,
    /// Last values read that day. All `null` on a day without a reading.
    pub totals: VideoCounts,
    /// What the platform says the video gained that day. `null` when it does not say.
    pub gained: Option<VideoCounts>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoHistory {
    pub video: Video,
    /// Only the days with a figure, oldest first.
    pub days: Vec<VideoDay>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModVideos {
    /// In the same order as in the overview.
    pub videos: Vec<Video>,
    pub totals: Vec<PlatformTotals>,
}

/// How the user gives access to a platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AccessKind {
    /// With the client of a project of their own, then a consent page in the browser.
    Consent,
    /// With a token copied from the platform.
    Token,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlatformAccess {
    pub platform: Platform,
    pub kind: AccessKind,
    /// The client is already known: connecting only takes the consent.
    pub client_known: bool,
}

/// Never sent back to the UI, nor written in a log.
#[derive(Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum AccessGrant {
    /// The client given earlier.
    KnownClient,
    Client {
        client_id: String,
        client_secret: String,
    },
    Token {
        token: String,
    },
}

impl std::fmt::Debug for AccessGrant {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::KnownClient => "KnownClient",
            Self::Client { .. } => "Client(..)",
            Self::Token { .. } => "Token(..)",
        })
    }
}
