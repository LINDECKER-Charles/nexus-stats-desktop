//! `YouTube` Data API v3 for the library, `YouTube` Analytics API for the gains of each day.
//!
//! Each API is enabled on its own in the project of the user. `gains` is the only method that uses
//! the second one: its failure says nothing about the library.

mod dto;
mod gains;
mod refusal;

use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use jiff::civil::Date;
use serde::de::DeserializeOwned;

use self::dto::{Channel, Page, PlaylistItem, Video};
use self::gains::{Report, videos_per_report};
use self::refusal::{is_missing_playlist, refusal};
use super::transport::{Answer, Transport};
use super::{RemoteChannel, RemoteGain, RemoteVideo, VideoPlatform};
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

pub(super) const DATA_API: &str = "https://youtube.googleapis.com/youtube/v3";
pub(super) const ANALYTICS_API: &str = "https://youtubeanalytics.googleapis.com/v2";
const DATA_API_NAME: &str = "YouTube Data API v3";
const ANALYTICS_API_NAME: &str = "YouTube Analytics API";
/// Most that the API returns, or takes, at once.
const PAGE_SIZE: usize = 50;
/// Far above any real channel: only stops a pagination that would never end.
const MAX_PAGES: usize = 1_000;

pub(super) struct YoutubeClient {
    transport: Transport,
    data: String,
    analytics: String,
}

/// Uploads found so far, in the order of the platform.
#[derive(Default)]
struct Uploads {
    ids: Vec<String>,
    seen: HashSet<String>,
}

impl Uploads {
    fn add(&mut self, items: Vec<PlaylistItem>) {
        for item in items {
            let id = item.content_details.video_id;
            if self.seen.insert(id.clone()) {
                self.ids.push(id);
            }
        }
    }
}

impl YoutubeClient {
    pub fn new(transport: Transport, data: &str, analytics: &str) -> Self {
        Self {
            transport,
            data: data.to_owned(),
            analytics: analytics.to_owned(),
        }
    }

    async fn ask(
        &self,
        token: &Secret,
        resource: &str,
        parameters: &[(&str, &str)],
    ) -> CoreResult<Answer> {
        let address = format!("{}/{resource}", self.data);
        self.transport.get(&address, parameters, token).await
    }

    async fn read<T: DeserializeOwned>(
        &self,
        token: &Secret,
        resource: &str,
        parameters: &[(&str, &str)],
    ) -> CoreResult<T> {
        accepted(self.ask(token, resource, parameters).await?, DATA_API_NAME)?.json()
    }

    async fn own_channel(&self, token: &Secret) -> CoreResult<Channel> {
        let parameters = [
            ("part", "snippet,statistics,contentDetails"),
            ("mine", "true"),
        ];
        let page: Page<Channel> = self.read(token, "channels", &parameters).await?;
        page.items.into_iter().next().ok_or_else(|| {
            CoreError::PlatformUnavailable("this Google account has no channel".to_owned())
        })
    }

    async fn uploads(&self, token: &Secret, channel: &Channel) -> CoreResult<Vec<String>> {
        let mut uploads = Uploads::default();
        // Pages are numbered: when a video goes meanwhile, the next one falls between two pages,
        // and would pass for removed. Reading twice finds it, and a video too many does no harm.
        for _ in 0..2 {
            if self.collect(token, channel, &mut uploads).await? {
                break;
            }
        }
        Ok(uploads.ids)
    }

    /// Whether the list stayed the same while it was read.
    async fn collect(
        &self,
        token: &Secret,
        channel: &Channel,
        uploads: &mut Uploads,
    ) -> CoreResult<bool> {
        let playlist = channel.content_details.related_playlists.uploads.as_str();
        let size = PAGE_SIZE.to_string();
        let mut position: Option<String> = None;
        let mut totals = HashSet::new();
        for _ in 0..MAX_PAGES {
            let mut parameters = vec![
                ("part", "contentDetails"),
                ("playlistId", playlist),
                ("maxResults", &size),
            ];
            parameters.extend(position.as_deref().map(|token| ("pageToken", token)));
            let answer = self.ask(token, "playlistItems", &parameters).await?;
            // A channel without any video has no such playlist yet.
            if is_missing_playlist(&answer) && channel.statistics.public_videos == Some(0) {
                return Ok(true);
            }
            let page: Page<PlaylistItem> = accepted(answer, DATA_API_NAME)?.json()?;
            totals.extend(page.info.and_then(|info| info.total_results));
            uploads.add(page.items);
            match page.next_page_token {
                None => return Ok(totals.len() <= 1),
                next if next == position => break,
                next => position = next,
            }
        }
        // The caller erases what is missing: an incomplete list must not pass for a complete one.
        Err(CoreError::PlatformUnavailable(
            "the list of videos is incomplete".to_owned(),
        ))
    }

    async fn details(
        &self,
        token: &Secret,
        ids: &[String],
        found: &mut HashMap<String, RemoteVideo>,
    ) -> CoreResult<()> {
        for ids in ids.chunks(PAGE_SIZE) {
            let ids = ids.join(",");
            let parameters = [("part", "snippet,statistics,status"), ("id", ids.as_str())];
            let page: Page<Video> = self.read(token, "videos", &parameters).await?;
            let videos = page.items.into_iter();
            found.extend(videos.map(|video| (video.id.clone(), video.into())));
        }
        Ok(())
    }
}

#[async_trait]
impl VideoPlatform for YoutubeClient {
    fn platform(&self) -> Platform {
        Platform::Youtube
    }

    async fn channel(&self, token: &Secret) -> CoreResult<RemoteChannel> {
        self.own_channel(token).await.map(RemoteChannel::from)
    }

    async fn videos(&self, token: &Secret) -> CoreResult<Vec<RemoteVideo>> {
        let channel = self.own_channel(token).await?;
        let ids = self.uploads(token, &channel).await?;
        let mut found = HashMap::new();
        self.details(token, &ids, &mut found).await?;
        let missing: Vec<_> = ids
            .iter()
            .filter(|id| !found.contains_key(*id))
            .cloned()
            .collect();
        // Videos that are gone are left out without a word: asking again tells them from an
        // answer that was cut.
        self.details(token, &missing, &mut found).await?;
        Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
    }

    async fn gains(
        &self,
        token: &Secret,
        external_ids: &[String],
        from: Date,
        to: Date,
    ) -> CoreResult<Option<Vec<RemoteGain>>> {
        let address = format!("{}/reports", self.analytics);
        let (start, end) = (from.to_string(), to.to_string());
        let mut gains = Vec::new();
        for ids in external_ids.chunks(videos_per_report(from, to)) {
            let filter = format!("video=={}", ids.join(","));
            let parameters = [
                ("ids", "channel==MINE"),
                ("startDate", start.as_str()),
                ("endDate", end.as_str()),
                ("dimensions", "video,day"),
                ("metrics", "views,likes,comments"),
                ("filters", filter.as_str()),
            ];
            let answer = self.transport.get(&address, &parameters, token).await?;
            let report: Report = accepted(answer, ANALYTICS_API_NAME)?.json()?;
            gains.extend(report.into_gains()?);
        }
        Ok(Some(gains))
    }
}

fn accepted(answer: Answer, api: &str) -> CoreResult<Answer> {
    if answer.status.is_success() {
        Ok(answer)
    } else {
        Err(refusal(&answer, api))
    }
}
