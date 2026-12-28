//! `TikTok` API v2: the account and the public videos of the user who gave the access.

mod dto;
mod refusal;

use std::collections::HashSet;

use async_trait::async_trait;
use jiff::civil::Date;
use serde::de::DeserializeOwned;
use serde_json::json;

use self::dto::{Envelope, UserData, VideoPage};
use self::refusal::accepted;
use super::transport::{Answer, Transport};
use super::{RemoteChannel, RemoteGain, RemoteVideo, VideoPlatform};
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

pub(super) const API: &str = "https://open.tiktokapis.com";
const USER_FIELDS: &str = "open_id,union_id,display_name,username,follower_count";
const VIDEO_FIELDS: &str = "id,title,video_description,create_time,share_url,cover_image_url,view_count,like_count,comment_count";
/// Most that the API returns at once.
const PAGE_SIZE: u32 = 20;
/// Far above any real account: only stops a pagination that would never end.
const MAX_PAGES: usize = 1_000;

pub(super) struct TiktokClient {
    transport: Transport,
    api: String,
}

impl TiktokClient {
    pub fn new(transport: Transport, api: &str) -> Self {
        Self {
            transport,
            api: api.to_owned(),
        }
    }

    fn address(&self, path: &str) -> String {
        format!("{}/v2/{path}", self.api)
    }

    async fn page(&self, token: &Secret, cursor: Option<i64>) -> CoreResult<VideoPage> {
        let mut body = json!({ "max_count": PAGE_SIZE });
        if let Some(cursor) = cursor {
            body["cursor"] = cursor.into();
        }
        let address = self.address("video/list/");
        let fields = [("fields", VIDEO_FIELDS)];
        let answer = self
            .transport
            .post_json(&address, &fields, &body, token)
            .await?;
        read(&accepted(answer)?)
    }
}

#[async_trait]
impl VideoPlatform for TiktokClient {
    fn platform(&self) -> Platform {
        Platform::Tiktok
    }

    async fn channel(&self, token: &Secret) -> CoreResult<RemoteChannel> {
        let address = self.address("user/info/");
        let fields = [("fields", USER_FIELDS)];
        let answer = self.transport.get(&address, &fields, token).await?;
        let data: UserData = read(&accepted(answer)?)?;
        Ok(data.user.into())
    }

    /// Pages go back in time from a date: a video that goes meanwhile moves no other one.
    async fn videos(&self, token: &Secret) -> CoreResult<Vec<RemoteVideo>> {
        let (mut videos, mut seen, mut cursors) = (Vec::new(), HashSet::new(), HashSet::new());
        let mut cursor = None;
        for _ in 0..MAX_PAGES {
            let page = self.page(token, cursor).await?;
            for video in page.videos {
                if seen.insert(video.id.clone()) {
                    videos.push(video.into_video()?);
                }
            }
            match page.cursor {
                _ if !page.has_more => return Ok(videos),
                Some(next) if cursors.insert(next) => cursor = Some(next),
                // The caller erases what is missing: an incomplete list must not pass for a
                // complete one.
                _ => break,
            }
        }
        Err(CoreError::PlatformUnavailable(
            "the list of videos is incomplete".to_owned(),
        ))
    }

    /// `TikTok` only gives totals.
    async fn gains(
        &self,
        _token: &Secret,
        _external_ids: &[String],
        _from: Date,
        _to: Date,
    ) -> CoreResult<Option<Vec<RemoteGain>>> {
        Ok(None)
    }
}

fn read<T: DeserializeOwned>(answer: &Answer) -> CoreResult<T> {
    answer.json::<Envelope<T>>().map(|envelope| envelope.data)
}
