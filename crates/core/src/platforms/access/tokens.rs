use super::{Accesses, Platform, Secret, access_name};
use crate::error::{CoreError, CoreResult};
use crate::platforms::broker::{redacted, unavailable};
use crate::platforms::live::Live;

impl Accesses {
    pub(super) async fn current(
        &self,
        member_id: u32,
        platform: Platform,
        refused: Option<&Secret>,
    ) -> CoreResult<Secret> {
        let slot = self.slot(member_id, platform);
        let mut state = slot.lock().await;
        if let Some(broker) = self.broker(platform) {
            if let Some(token) = broker
                .token(member_id, platform, refused)
                .await
                .map_err(redacted)?
            {
                state.live = None;
                state.remote_only = true;
                return Ok(token);
            }
            if state.remote_only {
                return Err(unavailable());
            }
        }
        state.live.take_if(|live| Some(&live.token) == refused);
        let now = self.clock.now();
        if let Some(live) = state.live.as_ref().filter(|live| live.is_valid(now)) {
            return Ok(live.token.clone());
        }
        let renewed = self.refresh_local(member_id, platform).await?;
        let token = renewed.token.clone();
        state.live = Some(renewed);
        Ok(token)
    }

    async fn refresh_local(&self, member_id: u32, platform: Platform) -> CoreResult<Live> {
        let now = self.clock.now();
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
        Ok(renewed)
    }

    pub(super) async fn discard(
        &self,
        member_id: u32,
        platform: Platform,
    ) -> CoreResult<Option<Secret>> {
        let slot = self.slot(member_id, platform);
        let mut state = slot.lock().await;
        let name = access_name(member_id, platform);
        if let Some(broker) = self.broker(platform) {
            if broker.remove(member_id, platform).await.map_err(redacted)? {
                state.live = None;
                state.remote_only = true;
                self.vault.delete(name).await?;
                state.remote_only = false;
                return Ok(None);
            }
            if state.remote_only {
                return Err(unavailable());
            }
        }
        state.live = None;
        let stored = self.vault.read(name.clone()).await;
        self.vault.delete(name).await?;
        Ok(stored.unwrap_or_else(|error| {
            log::warn!("an access will not be withdrawn, it could not be read: {error}");
            None
        }))
    }
}
