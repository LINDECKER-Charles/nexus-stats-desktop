//! Resources of the `YouTube` Data API v3, reduced to what is read.

use std::collections::HashMap;

use jiff::Timestamp;
use serde::{Deserialize, Deserializer};
use url::Url;

use crate::domain::{VideoCounts, Visibility};
use crate::platforms::{RemoteChannel, RemoteVideo};

const THUMBNAIL_HOST: &str = "i.ytimg.com";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    // Left out when empty.
    #[serde(default = "Vec::new")]
    pub items: Vec<T>,
    pub next_page_token: Option<String>,
    #[serde(rename = "pageInfo")]
    pub info: Option<PageInfo>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub total_results: Option<u64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub id: String,
    pub snippet: ChannelSnippet,
    #[serde(default)]
    pub statistics: ChannelStatistics,
    pub content_details: ChannelContent,
}

#[derive(Deserialize)]
pub struct ChannelSnippet {
    pub title: String,
}

#[derive(Default, Deserialize)]
pub struct ChannelStatistics {
    #[serde(default, rename = "subscriberCount", deserialize_with = "count")]
    pub subscribers: Option<u64>,
    #[serde(default, rename = "hiddenSubscriberCount")]
    pub hides_subscribers: bool,
    #[serde(default, rename = "videoCount", deserialize_with = "count")]
    pub public_videos: Option<u64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelContent {
    pub related_playlists: RelatedPlaylists,
}

#[derive(Deserialize)]
pub struct RelatedPlaylists {
    pub uploads: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItem {
    pub content_details: PlaylistItemContent,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItemContent {
    pub video_id: String,
}

#[derive(Deserialize)]
pub struct Video {
    pub id: String,
    snippet: VideoSnippet,
    status: VideoStatus,
    #[serde(default)]
    statistics: VideoStatistics,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VideoSnippet {
    published_at: Timestamp,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    thumbnails: HashMap<String, Thumbnail>,
}

#[derive(Deserialize)]
struct Thumbnail {
    url: String,
    #[serde(default)]
    width: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VideoStatus {
    privacy_status: String,
}

/// A counter that is hidden or turned off is left out.
#[derive(Default, Deserialize)]
struct VideoStatistics {
    #[serde(default, rename = "viewCount", deserialize_with = "count")]
    views: Option<u64>,
    #[serde(default, rename = "likeCount", deserialize_with = "count")]
    likes: Option<u64>,
    #[serde(default, rename = "commentCount", deserialize_with = "count")]
    comments: Option<u64>,
}

/// Counters are written as text.
fn count<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u64>, D::Error> {
    let text = Option::<String>::deserialize(deserializer)?;
    text.map(|text| text.parse().map_err(serde::de::Error::custom))
        .transpose()
}

impl From<Channel> for RemoteChannel {
    fn from(channel: Channel) -> Self {
        let statistics = channel.statistics;
        Self {
            url: format!("https://www.youtube.com/channel/{}", channel.id),
            external_id: channel.id,
            name: channel.snippet.title,
            // Its owner is given the number all the same.
            followers: statistics
                .subscribers
                .filter(|_| !statistics.hides_subscribers),
        }
    }
}

impl From<Video> for RemoteVideo {
    fn from(video: Video) -> Self {
        let Video {
            id,
            snippet,
            status,
            statistics,
        } = video;
        Self {
            url: format!("https://www.youtube.com/watch?v={id}"),
            external_id: id,
            title: snippet.title,
            description: snippet.description,
            thumbnail_url: best_thumbnail(snippet.thumbnails),
            visibility: match status.privacy_status.as_str() {
                "public" => Visibility::Public,
                "unlisted" => Visibility::Unlisted,
                _ => Visibility::Private,
            },
            published_at: snippet.published_at,
            counts: VideoCounts {
                views: statistics.views,
                likes: statistics.likes,
                comments: statistics.comments,
            },
        }
    }
}

/// The interface loads images from this host only.
fn best_thumbnail(thumbnails: HashMap<String, Thumbnail>) -> Option<String> {
    thumbnails
        .into_values()
        .filter(|thumbnail| {
            Url::parse(&thumbnail.url)
                .is_ok_and(|url| url.scheme() == "https" && url.host_str() == Some(THUMBNAIL_HOST))
        })
        .max_by_key(|thumbnail| thumbnail.width)
        .map(|thumbnail| thumbnail.url)
}
