//! The platforms that can be reached, and how the accesses to each of them live on.

use std::time::Duration;

use jiff::Timestamp;
use tokio::time::timeout;

use super::VideoPlatform;
use super::instagram::{self, InstagramClient};
use super::live::Live;
use super::oauth::{Authority, Client, Endpoints, GOOGLE, TIKTOK};
use super::tiktok::{self, TiktokClient};
use super::transport::Transport;
use super::vault::{LastingAccess, LongToken};
use super::youtube::{self, YoutubeClient};
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

const PATIENCE: Duration = Duration::from_mins(5);
const FAREWELL: Duration = Duration::from_secs(10);

pub(super) struct Services {
    pub youtube: YoutubeClient,
    pub google: Authority,
    pub instagram: InstagramClient,
    pub tiktok: TiktokClient,
    pub tiktok_login: Authority,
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
            google: Authority::new(transport.clone(), &GOOGLE, Endpoints::google(), PATIENCE),
            instagram: InstagramClient::new(transport.clone(), instagram::API),
            tiktok: TiktokClient::new(transport.clone(), tiktok::API),
            tiktok_login: Authority::new(transport, &TIKTOK, Endpoints::tiktok(), PATIENCE),
        })
    }

    pub fn reader(&self, platform: Platform) -> &dyn VideoPlatform {
        match platform {
            Platform::Youtube => &self.youtube,
            Platform::Instagram => &self.instagram,
            Platform::Tiktok => &self.tiktok,
        }
    }

    /// Where the platforms read with a consent ask for it.
    pub fn authority(&self, platform: Platform) -> CoreResult<&Authority> {
        match platform {
            Platform::Youtube => Ok(&self.google),
            Platform::Tiktok => Ok(&self.tiktok_login),
            Platform::Instagram => Err(CoreError::Internal(
                "Instagram is not read with a consent".to_owned(),
            )),
        }
    }

    /// The token to use, and the access to keep in place of `stored` when the authority replaced
    /// its refresh token. `known` is the client given last: its secret is the good one if it was
    /// replaced.
    pub async fn refresh(
        &self,
        platform: Platform,
        stored: &Secret,
        known: Option<Client>,
        now: Timestamp,
    ) -> CoreResult<(Live, Option<Secret>)> {
        let LastingAccess { client, refresh } = LastingAccess::from_secret(stored)?;
        let client = known
            .filter(|known| known.id == client.id)
            .unwrap_or(client);
        let refreshed = self.authority(platform)?.refresh(&client, &refresh).await?;
        let live = Live::new(refreshed.access.token, now, refreshed.access.lasts)?;
        let replaced = refreshed
            .refresh
            .map(|refresh| LastingAccess { client, refresh });
        Ok((live, replaced.map(|access| access.to_secret()).transpose()?))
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
        let Ok(authority) = self.authority(platform) else {
            return;
        };
        let name = authority.name();
        let farewell = async {
            let LastingAccess { client, refresh } = LastingAccess::from_secret(stored)?;
            authority.withdraw(&client, &refresh).await
        };
        match timeout(FAREWELL, farewell).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => log::warn!("{name} was not told that an access is over: {error}"),
            Err(_) => log::warn!("{name} was not told that an access is over: no answer"),
        }
    }
}
