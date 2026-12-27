//! Objects of the Instagram API with Instagram Login, reduced to what is read.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Deserialize;
use url::Url;

use super::incomplete;
use crate::domain::{VideoCounts, Visibility};
use crate::error::CoreResult;
use crate::platforms::{RemoteChannel, RemoteVideo};

const SITE: &str = "https://www.instagram.com";
const MAX_TITLE_LENGTH: usize = 100;

/// The guide shows the account within a list, the reference shows it alone.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Me {
    Listed { data: Vec<User> },
    Alone(User),
}

#[derive(Deserialize)]
pub struct User {
    #[serde(rename = "user_id")]
    account: String,
    username: String,
    followers_count: Option<u64>,
}

#[derive(Deserialize)]
pub struct MediaPage {
    pub data: Vec<Media>,
    pub paging: Option<Paging>,
}

#[derive(Deserialize)]
pub struct Paging {
    cursors: Option<Cursors>,
    next: Option<String>,
}

#[derive(Deserialize)]
struct Cursors {
    after: Option<String>,
}

#[derive(Deserialize)]
pub struct Media {
    pub id: String,
    #[serde(rename = "media_type")]
    kind: String,
    timestamp: Timestamp,
    caption: Option<String>,
    permalink: Option<String>,
    like_count: Option<u64>,
    comments_count: Option<u64>,
}

#[derive(Deserialize)]
pub struct Insights {
    #[serde(default)]
    data: Vec<Metric>,
}

#[derive(Deserialize)]
struct Metric {
    name: String,
    #[serde(default)]
    values: Vec<MetricValue>,
    total_value: Option<MetricValue>,
}

#[derive(Deserialize)]
struct MetricValue {
    value: Option<u64>,
}

#[derive(Deserialize)]
pub struct Renewal {
    pub access_token: String,
    pub expires_in: i64,
}

impl Me {
    pub fn user(self) -> Option<User> {
        match self {
            Self::Listed { data } => data.into_iter().next(),
            Self::Alone(user) => Some(user),
        }
    }
}

impl From<User> for RemoteChannel {
    fn from(user: User) -> Self {
        Self {
            external_id: user.account,
            url: format!("{SITE}/{}/", user.username),
            name: user.username,
            followers: user.followers_count,
        }
    }
}

impl MediaPage {
    /// The address of the next page is not used: it holds the token, and names its own host.
    pub fn next_cursor(&self) -> CoreResult<Option<String>> {
        let Some(paging) = self.paging.as_ref().filter(|paging| paging.next.is_some()) else {
            return Ok(None);
        };
        let after = paging.cursors.as_ref().and_then(|at| at.after.clone());
        after.map(Some).ok_or_else(incomplete)
    }
}

impl Media {
    /// Reels are videos too.
    pub fn is_video(&self) -> bool {
        self.kind == "VIDEO"
    }

    pub fn into_video(self, views: Option<u64>) -> RemoteVideo {
        let description = self.caption.unwrap_or_default();
        RemoteVideo {
            external_id: self.id,
            url: canonical(self.permalink.as_deref()),
            title: title(&description, self.timestamp),
            description,
            // Its address expires, on a host that changes.
            thumbnail_url: None,
            // Only professional accounts can be read, and they are public.
            visibility: Visibility::Public,
            published_at: self.timestamp,
            counts: VideoCounts {
                views,
                likes: self.like_count,
                comments: self.comments_count,
            },
        }
    }
}

impl Insights {
    pub fn views(self) -> Option<u64> {
        let metric = self
            .data
            .into_iter()
            .find(|metric| metric.name == "views")?;
        let first = metric.values.into_iter().next();
        first.or(metric.total_value)?.value
    }
}

fn canonical(permalink: Option<&str>) -> String {
    let path = permalink
        .and_then(|link| Url::parse(link).ok())
        .filter(|url| matches!(url.host_str(), Some("www.instagram.com" | "instagram.com")))
        .map_or_else(|| "/".to_owned(), |url| url.path().to_owned());
    format!("{SITE}{path}")
}

/// Instagram has no titles: the first line of the caption stands for it, else the day.
fn title(caption: &str, published_at: Timestamp) -> String {
    let line = caption.lines().map(str::trim).find(|line| !line.is_empty());
    let Some(line) = line else {
        let day = published_at.to_zoned_datetime(TimeZone::UTC).date();
        return format!("Instagram, {day}");
    };
    if line.chars().count() <= MAX_TITLE_LENGTH {
        return line.to_owned();
    }
    let cut: String = line.chars().take(MAX_TITLE_LENGTH - 1).collect();
    format!("{}…", cut.trim_end())
}
