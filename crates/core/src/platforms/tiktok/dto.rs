//! Objects of the `TikTok` API v2, reduced to what is read.

use jiff::Timestamp;
use serde::Deserialize;
use url::Url;

use crate::domain::{VideoCounts, Visibility};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{RemoteChannel, RemoteVideo, caption};

const SITE: &str = "https://www.tiktok.com";
/// Image servers of `TikTok`: the only ones the interface loads pictures from.
const COVER_DOMAINS: [&str; 3] = ["tiktokcdn.com", "tiktokcdn-eu.com", "tiktokcdn-us.com"];

#[derive(Deserialize)]
pub struct Envelope<T> {
    pub data: T,
}

#[derive(Deserialize)]
pub struct UserData {
    pub user: User,
}

#[derive(Deserialize)]
pub struct User {
    open_id: String,
    /// The same for every app of a developer, where `open_id` changes with each one: a sandbox
    /// made again still reads the same account.
    #[serde(default)]
    union_id: String,
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    username: String,
    follower_count: Option<u64>,
}

#[derive(Deserialize)]
pub struct VideoPage {
    #[serde(default)]
    pub videos: Vec<Video>,
    /// Milliseconds, before which the next page starts.
    pub cursor: Option<i64>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Deserialize)]
pub struct Video {
    pub id: String,
    #[serde(default)]
    title: String,
    #[serde(default, rename = "video_description")]
    description: String,
    /// Seconds.
    create_time: i64,
    share_url: Option<String>,
    cover_image_url: Option<String>,
    view_count: Option<u64>,
    like_count: Option<u64>,
    comment_count: Option<u64>,
}

impl From<User> for RemoteChannel {
    fn from(user: User) -> Self {
        let url = if user.username.is_empty() {
            format!("{SITE}/")
        } else {
            format!("{SITE}/@{}", user.username)
        };
        let name = if user.display_name.trim().is_empty() {
            user.username
        } else {
            user.display_name
        };
        let external_id = if user.union_id.is_empty() {
            user.open_id
        } else {
            user.union_id
        };
        Self {
            external_id,
            name,
            url,
            followers: user.follower_count,
        }
    }
}

impl Video {
    pub fn into_video(self) -> CoreResult<RemoteVideo> {
        let published_at = Timestamp::from_second(self.create_time)
            .map_err(|_| CoreError::PlatformUnavailable("unexpected date".to_owned()))?;
        // Videos rarely have a title of their own: their caption stands for it.
        let title = if self.title.trim().is_empty() {
            &self.description
        } else {
            &self.title
        };
        Ok(RemoteVideo {
            url: canonical(self.share_url.as_deref()),
            // Its address expires after six hours: each reading brings a new one.
            thumbnail_url: self.cover_image_url.as_deref().and_then(cover),
            title: caption::title("TikTok", title, published_at),
            description: self.description,
            external_id: self.id,
            // Only public videos are listed.
            visibility: Visibility::Public,
            published_at,
            counts: VideoCounts {
                views: self.view_count,
                likes: self.like_count,
                comments: self.comment_count,
            },
        })
    }
}

fn cover(address: &str) -> Option<String> {
    let url = Url::parse(address)
        .ok()
        .filter(|url| url.scheme() == "https")?;
    let host = url.host_str()?;
    let known = COVER_DOMAINS.iter().any(|domain| {
        host.strip_suffix(domain)
            .is_some_and(|start| start.ends_with('.'))
    });
    if !known {
        log::warn!("a cover of TikTok from {host} was left out");
    }
    known.then(|| address.to_owned())
}

/// Without what follows the path, which only tells where the link was shared from.
fn canonical(share_url: Option<&str>) -> String {
    let path = share_url
        .and_then(|link| Url::parse(link).ok())
        .filter(|url| url.scheme() == "https")
        .filter(|url| matches!(url.host_str(), Some("www.tiktok.com" | "tiktok.com")))
        .map_or_else(|| "/".to_owned(), |url| url.path().to_owned());
    format!("{SITE}{path}")
}
