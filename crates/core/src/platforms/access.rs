//! Accesses given by the user: obtained, checked, kept, renewed and forgotten.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use tokio::sync::oneshot;

use super::grant::{ConsentWith, consent, token};
use super::live::Live;
use super::oauth::Client;
use super::services::Services;
use super::vault::{LastingAccess, LongToken, Vault, access_name, client_name};
use super::{Browser, Connections, RemoteChannel, VideoPlatform};
use crate::clock::Clock;
use crate::domain::{AccessGrant, AccessKind, Platform, PlatformAccess};
use crate::error::{CoreError, CoreResult};
use crate::secrets::{Secret, SecretStore};

/// Those that can be connected. Instagram was never tried with a real account.
const OFFERED: [Platform; 2] = [Platform::Youtube, Platform::Tiktok];

/// Held while an access is read, renewed or replaced, so that nothing of it is done twice.
type Slot = Arc<tokio::sync::Mutex<Option<Live>>>;

/// Everything a success has to write, then use.
struct Obtained {
    entries: Vec<(String, Secret)>,
    live: Live,
}

pub struct Accesses {
    vault: Vault,
    clock: Arc<dyn Clock>,
    browser: Arc<dyn Browser>,
    services: Services,
    slots: Mutex<HashMap<(u32, Platform), Slot>>,
    /// Dropping the sender interrupts the connection that waits.
    pending: Mutex<Option<oneshot::Sender<()>>>,
}

impl Accesses {
    pub fn new(
        app_version: &str,
        store: Arc<dyn SecretStore>,
        clock: Arc<dyn Clock>,
        browser: Arc<dyn Browser>,
    ) -> CoreResult<Self> {
        let services = Services::new(app_version)?;
        Ok(Self::with_services(services, store, clock, browser))
    }

    pub(super) fn with_services(
        services: Services,
        store: Arc<dyn SecretStore>,
        clock: Arc<dyn Clock>,
        browser: Arc<dyn Browser>,
    ) -> Self {
        Self {
            vault: Vault::new(store),
            clock,
            browser,
            services,
            slots: Mutex::default(),
            pending: Mutex::default(),
        }
    }

    /// The platforms that can be connected.
    pub async fn platform_access(&self) -> CoreResult<Vec<PlatformAccess>> {
        let mut list = Vec::new();
        for platform in OFFERED {
            let kind = self.kind(platform);
            let client_known =
                kind == AccessKind::Consent && self.client(platform).await?.is_some();
            list.push(PlatformAccess {
                platform,
                kind,
                client_known,
            });
        }
        Ok(list)
    }

    /// Gets an access, reads the channel with it, and only then replaces the former one, which a
    /// failure leaves as it was. Interrupts any other connection that is still waiting.
    pub async fn grant(
        &self,
        member_id: u32,
        platform: Platform,
        grant: AccessGrant,
    ) -> CoreResult<RemoteChannel> {
        if !OFFERED.contains(&platform) {
            return Err(not_offered());
        }
        self.replace(member_id, platform, grant).await
    }

    /// `grant`, for any platform that has a client here.
    pub(super) async fn replace(
        &self,
        member_id: u32,
        platform: Platform,
        grant: AccessGrant,
    ) -> CoreResult<RemoteChannel> {
        let (sender, interrupted) = oneshot::channel();
        *lock(&self.pending) = Some(sender);
        let (obtained, channel) = tokio::select! {
            biased;
            _ = interrupted => return Err(CoreError::ConnectionInterrupted),
            result = self.obtain(member_id, platform, grant) => result?,
        };
        let slot = self.slot(member_id, platform);
        let mut live = slot.lock().await;
        // The token of the former access must not outlive it if this is interrupted.
        *live = None;
        self.vault.replace(obtained.entries).await?;
        *live = Some(obtained.live);
        Ok(channel)
    }

    /// Interrupts the connection that is waiting, if there is one.
    pub fn cancel(&self) {
        lock(&self.pending).take();
    }

    async fn obtain(
        &self,
        member_id: u32,
        platform: Platform,
        grant: AccessGrant,
    ) -> CoreResult<(Obtained, RemoteChannel)> {
        let access = access_name(member_id, platform);
        let obtained = match platform {
            Platform::Youtube | Platform::Tiktok => {
                self.ask_consent(platform, access, grant).await?
            }
            Platform::Instagram => self.accept_token(access, &grant)?,
        };
        let channel = self.reader(platform).channel(&obtained.live.token).await?;
        Ok((obtained, channel))
    }

    async fn ask_consent(
        &self,
        platform: Platform,
        access: String,
        grant: AccessGrant,
    ) -> CoreResult<Obtained> {
        let authority = self.services.authority(platform)?;
        let client = match consent(platform, grant)? {
            ConsentWith::Client(client) => client,
            ConsentWith::KnownClient => {
                let known = self.client(platform).await?;
                let missing = || CoreError::InvalidInput("no client is known yet".to_owned());
                known.ok_or_else(missing)?
            }
        };
        let consent = authority.consent(&client, &self.browser).await?;
        let live = Live::new(consent.access.token, self.clock.now(), consent.access.lasts)?;
        // Even when it was known: it may have been forgotten with another channel meanwhile.
        let known = (client_name(platform), client.to_secret()?);
        let lasting = LastingAccess {
            client,
            refresh: consent.refresh,
        };
        Ok(Obtained {
            entries: vec![known, (access, lasting.to_secret()?)],
            live,
        })
    }

    fn accept_token(&self, access: String, grant: &AccessGrant) -> CoreResult<Obtained> {
        let long = LongToken::given(token(grant)?, self.clock.now())?;
        Ok(Obtained {
            entries: vec![(access, long.to_secret()?)],
            live: long.live(self.clock.now())?,
        })
    }

    async fn client(&self, platform: Platform) -> CoreResult<Option<Client>> {
        let stored = self.vault.read(client_name(platform)).await?;
        stored.as_ref().map(Client::from_secret).transpose()
    }

    /// The former token still works: failing to keep the new one only means renewing it again.
    async fn keep(&self, name: String, new: Option<Secret>) {
        let Some(new) = new else { return };
        if let Err(error) = self.vault.replace(vec![(name, new)]).await {
            log::warn!("the new token of Instagram could not be kept: {error}");
        }
    }

    fn slot(&self, member_id: u32, platform: Platform) -> Slot {
        let mut slots = lock(&self.slots);
        Arc::clone(slots.entry((member_id, platform)).or_default())
    }
}

#[async_trait]
impl Connections for Accesses {
    fn kind(&self, platform: Platform) -> AccessKind {
        match platform {
            Platform::Youtube | Platform::Tiktok => AccessKind::Consent,
            Platform::Instagram => AccessKind::Token,
        }
    }

    fn reader(&self, platform: Platform) -> &dyn VideoPlatform {
        self.services.reader(platform)
    }

    async fn token(&self, member_id: u32, platform: Platform) -> CoreResult<Secret> {
        let slot = self.slot(member_id, platform);
        let mut live = slot.lock().await;
        let now = self.clock.now();
        if let Some(live) = live.as_ref().filter(|live| live.is_valid(now)) {
            return Ok(live.token.clone());
        }
        let name = access_name(member_id, platform);
        let stored = self.vault.read(name.clone()).await?;
        let stored = stored.ok_or(CoreError::NotConnected)?;
        let renewed = match platform {
            Platform::Youtube | Platform::Tiktok => {
                let known = self.client(platform).await?;
                let (live, replaced) = self.services.refresh(platform, &stored, known, now).await?;
                // The former refresh token no longer works: an access that is not kept is lost.
                if let Some(replaced) = replaced {
                    self.vault.replace(vec![(name, replaced)]).await?;
                }
                live
            }
            Platform::Instagram => {
                let (live, new) = self.services.renew_instagram(&stored, now).await?;
                self.keep(name, new).await;
                live
            }
        };
        let token = renewed.token.clone();
        *live = Some(renewed);
        Ok(token)
    }

    async fn renew(
        &self,
        member_id: u32,
        platform: Platform,
        refused: &Secret,
    ) -> CoreResult<Secret> {
        self.slot(member_id, platform)
            .lock()
            .await
            .take_if(|live| live.token == *refused);
        self.token(member_id, platform).await
    }

    async fn forget(&self, member_id: u32, platform: Platform) -> CoreResult<Option<Secret>> {
        let slot = self.slot(member_id, platform);
        let mut live = slot.lock().await;
        *live = None;
        let name = access_name(member_id, platform);
        let stored = self.vault.read(name.clone()).await;
        self.vault.delete(name).await?;
        Ok(stored.unwrap_or_else(|error| {
            log::warn!("an access will not be withdrawn, it could not be read: {error}");
            None
        }))
    }

    async fn withdraw(&self, platform: Platform, access: Secret) {
        self.services.withdraw(platform, &access).await;
    }

    async fn forget_client(&self, platform: Platform) -> CoreResult<()> {
        self.vault.delete(client_name(platform)).await
    }
}

fn not_offered() -> CoreError {
    CoreError::InvalidInput("this version does not connect this platform".to_owned())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
