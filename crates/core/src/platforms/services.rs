//! The platforms that can be reached, and how the accesses to each of them live on.

use std::time::Duration;

use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::Date;
use tokio::time::timeout;

use super::instagram::{self, InstagramClient};
use super::live::Live;
use super::oauth::{Authority, Client, Endpoints};
use super::transport::Transport;
use super::vault::{LastingAccess, LongToken};
use super::youtube::{self, YoutubeClient};
use super::{RemoteChannel, RemoteGain, RemoteVideo, VideoPlatform};
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

const PATIENCE: Duration = Duration::from_mins(5);
const FAREWELL: Duration = Duration::from_secs(10);

pub(super) struct Services {
    pub youtube: YoutubeClient,
    pub google: Authority,
    pub instagram: InstagramClient,
}

impl Services {
    pub fn new(app_version: &str) -> CoreResult<Self> {
        let transport = Transport::new(app_version)?;
        Ok(Self {
            youtube: YoutubeClient::new(
                transport.clone(),
                youtube::DATA_API,
                youtube::ANALYTICS_API,
            ),
            google: Authority::new(transport.clone(), Endpoints::google(), PATIENCE),
            instagram: InstagramClient::new(transport, instagram::API),
        })
    }

    pub fn reader(&self, platform: Platform) -> &dyn VideoPlatform {
        match platform {
            Platform::Youtube => &self.youtube,
            Platform::Instagram => &self.instagram,
            Platform::Tiktok => &UnreadTiktok,
        }
    }

    /// `known` is the client given last: its secret is the good one if it was replaced.
    pub async fn refresh_google(
        &self,
        stored: &Secret,
        known: Option<Client>,
        now: Timestamp,
    ) -> CoreResult<Live> {
        let LastingAccess { client, refresh } = LastingAccess::from_secret(stored)?;
        let client = known
            .filter(|known| known.id == client.id)
            .unwrap_or(client);
        let access = self.google.refresh(&client, &refresh).await?;
        Live::new(access.token, now, access.lasts)
    }

    /// The token to use, and what to keep when it is a new one. The former one still works when it
    /// cannot be renewed: only a refusal is a failure.
    pub async fn renew_instagram(
        &self,
        stored: &Secret,
        now: Timestamp,
    ) -> CoreResult<(Live, Option<Secret>)> {
        let known = LongToken::from_secret(stored)?;
        if known.is_expired(now) {
            return Err(CoreError::PlatformRefused("the token expired".to_owned()));
        }
        if !known.is_due(now) {
            return Ok((known.live(now)?, None));
        }
        match self.instagram.renew(&known.token).await {
            Ok(new) => {
                let long = LongToken::renewed(new.token, now, new.lasts)?;
                Ok((long.live(now)?, Some(long.to_secret()?)))
            }
            Err(refused @ CoreError::PlatformRefused(_)) => Err(refused),
            Err(error) => {
                log::warn!("the token of Instagram could not be renewed: {error}");
                Ok((known.live(now)?, None))
            }
        }
    }

    /// Best effort: the access is forgotten here in any case.
    pub async fn withdraw(&self, platform: Platform, stored: &Secret) {
        // Instagram has nothing to be told: its tokens are withdrawn on its website.
        if platform != Platform::Youtube {
            return;
        }
        let farewell = async {
            let access = LastingAccess::from_secret(stored)?;
            self.google.revoke(&access.refresh).await
        };
        match timeout(FAREWELL, farewell).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => log::warn!("Google was not told that an access is over: {error}"),
            Err(_) => log::warn!("Google was not told that an access is over: no answer"),
        }
    }
}

/// This version cannot read `TikTok`, and never keeps an access to it.
struct UnreadTiktok;

#[async_trait]
impl VideoPlatform for UnreadTiktok {
    fn platform(&self) -> Platform {
        Platform::Tiktok
    }

    async fn channel(&self, _token: &Secret) -> CoreResult<RemoteChannel> {
        Err(CoreError::NotConnected)
    }

    async fn videos(&self, _token: &Secret) -> CoreResult<Vec<RemoteVideo>> {
        Err(CoreError::NotConnected)
    }

    async fn gains(
        &self,
        _token: &Secret,
        _external_ids: &[String],
        _from: Date,
        _to: Date,
    ) -> CoreResult<Option<Vec<RemoteGain>>> {
        Err(CoreError::NotConnected)
    }
}
