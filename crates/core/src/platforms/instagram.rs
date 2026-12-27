//! Instagram API with Instagram Login, for professional accounts.

mod dto;
mod refusal;

use std::collections::HashSet;

use async_trait::async_trait;
use futures_util::{StreamExt, TryStreamExt, stream};
use jiff::SignedDuration;
use jiff::civil::Date;

use self::dto::{Insights, Me, Media, MediaPage, Renewal};
use self::refusal::{is_invalid_parameter, refusal};
use super::transport::{Answer, Transport};
use super::{RemoteChannel, RemoteGain, RemoteVideo, VideoPlatform};
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

pub(super) const API: &str = "https://graph.instagram.com";
/// Without one, the version would depend on the day the user created their application.
const VERSION: &str = "v27.0";
const FIELDS: &str = "id,media_type,permalink,timestamp,like_count,comments_count,caption";
/// The reference keeps captions for another kind of login, its changelog does not. The library must
/// not depend on which one is right.
const FIELDS_WITHOUT_CAPTION: &str = "id,media_type,permalink,timestamp,like_count,comments_count";
const PAGE_SIZE: usize = 50;
/// Instagram gives no more than that, without saying that older ones were left out.
const MAX_MEDIA: usize = 10_000;
/// Views take one request per video.
const REQUESTS_AT_ONCE: usize = 4;

pub(super) struct InstagramClient {
    transport: Transport,
    api: String,
}

/// Token that replaces the former one.
pub(super) struct Renewed {
    pub token: Secret,
    pub lasts: SignedDuration,
}

impl InstagramClient {
    pub fn new(transport: Transport, api: &str) -> Self {
        Self {
            transport,
            api: api.to_owned(),
        }
    }

    /// Needs a token that is at least 24 hours old and not expired yet.
    pub async fn renew(&self, token: &Secret) -> CoreResult<Renewed> {
        let address = format!("{}/refresh_access_token", self.api);
        // The only way that is documented.
        let parameters = [
            ("grant_type", "ig_refresh_token"),
            ("access_token", token.expose()),
        ];
        let answer = self
            .transport
            .get_without_header(&address, &parameters)
            .await?;
        let renewal: Renewal = accepted(answer)?.json()?;
        Ok(Renewed {
            token: Secret::new(renewal.access_token),
            lasts: SignedDuration::from_secs(renewal.expires_in),
        })
    }

    async fn ask(
        &self,
        token: &Secret,
        path: &str,
        parameters: &[(&str, &str)],
    ) -> CoreResult<Answer> {
        let address = format!("{}/{VERSION}/{path}", self.api);
        self.transport.get(&address, parameters, token).await
    }

    async fn page(&self, token: &Secret, fields: &str, after: Option<&str>) -> CoreResult<Answer> {
        let size = PAGE_SIZE.to_string();
        let mut parameters = vec![("fields", fields), ("limit", size.as_str())];
        parameters.extend(after.map(|cursor| ("after", cursor)));
        self.ask(token, "me/media", &parameters).await
    }

    async fn media(&self, token: &Secret) -> CoreResult<Vec<Media>> {
        let mut fields = FIELDS;
        let mut answer = self.page(token, fields, None).await?;
        if is_invalid_parameter(&answer) {
            fields = FIELDS_WITHOUT_CAPTION;
            answer = self.page(token, fields, None).await?;
        }
        let mut media = Vec::new();
        let (mut seen, mut cursors) = (HashSet::new(), HashSet::new());
        loop {
            let page: MediaPage = accepted(answer)?.json()?;
            let next = page.next_cursor()?;
            let new = page.data.into_iter();
            media.extend(new.filter(|item: &Media| seen.insert(item.id.clone())));
            // The caller erases what is missing: an incomplete list must not pass for a complete
            // one.
            if media.len() >= MAX_MEDIA {
                return Err(incomplete());
            }
            let Some(cursor) = next else {
                return Ok(media);
            };
            if !cursors.insert(cursor.clone()) {
                return Err(incomplete());
            }
            answer = self.page(token, fields, Some(&cursor)).await?;
        }
    }

    /// `None` when Instagram does not give them, as for what was published before the account
    /// became a professional one.
    async fn views(&self, token: &Secret, id: &str) -> CoreResult<Option<u64>> {
        let path = format!("{id}/insights");
        let answer = self.ask(token, &path, &[("metric", "views")]).await?;
        let insights = accepted(answer).and_then(|answer| answer.json::<Insights>());
        match insights {
            Ok(insights) => Ok(insights.views()),
            Err(CoreError::PlatformUnavailable(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

#[async_trait]
impl VideoPlatform for InstagramClient {
    fn platform(&self) -> Platform {
        Platform::Instagram
    }

    async fn channel(&self, token: &Secret) -> CoreResult<RemoteChannel> {
        let fields = [("fields", "user_id,username,followers_count")];
        let me: Me = accepted(self.ask(token, "me", &fields).await?)?.json()?;
        me.user().map(RemoteChannel::from).ok_or_else(|| {
            CoreError::PlatformUnavailable("the token belongs to no account".to_owned())
        })
    }

    async fn videos(&self, token: &Secret) -> CoreResult<Vec<RemoteVideo>> {
        let media = self.media(token).await?;
        let videos = media.into_iter().filter(Media::is_video);
        stream::iter(videos)
            .map(|media| async {
                let views = self.views(token, &media.id).await?;
                Ok(media.into_video(views))
            })
            .buffered(REQUESTS_AT_ONCE)
            .try_collect()
            .await
    }

    /// Instagram only gives totals.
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

fn accepted(answer: Answer) -> CoreResult<Answer> {
    if answer.status.is_success() {
        Ok(answer)
    } else {
        Err(refusal(&answer))
    }
}

fn incomplete() -> CoreError {
    CoreError::PlatformUnavailable("the list of videos is incomplete".to_owned())
}
