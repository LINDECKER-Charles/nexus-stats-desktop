use std::sync::Arc;

use super::{
    Accesses, Connections, LastingAccess, OFFERED, RemoteChannel, SocialBroker, access_name,
};
use crate::domain::Platform;
use crate::error::CoreResult;
use crate::platforms::BrokerCode;
use crate::platforms::broker::redacted;
use crate::platforms::grant::public_client_id;

impl Accesses {
    /// A broker can be attached without changing the standalone constructor.
    #[must_use]
    pub fn with_broker(mut self, broker: Arc<dyn SocialBroker>) -> Self {
        self.broker = Some(broker);
        self
    }

    pub(super) fn broker(&self, platform: Platform) -> Option<&dyn SocialBroker> {
        self.broker
            .as_deref()
            .filter(|_| OFFERED.contains(&platform))
    }

    pub(super) fn broker_client(
        &self,
        platform: Platform,
    ) -> CoreResult<Option<(&dyn SocialBroker, String)>> {
        let Some(broker) = self.broker(platform) else {
            return Ok(None);
        };
        let Some(id) = broker.client_id(platform) else {
            return Ok(None);
        };
        Ok(Some((broker, public_client_id(platform, &id)?)))
    }

    /// Transfers just the refresh token of a matching client. Shared client credentials may still
    /// belong to other autonomous profiles. Nothing is revoked by this operation.
    pub async fn migrate(
        &self,
        member: u32,
        platform: Platform,
        external_id: &str,
    ) -> CoreResult<bool> {
        let Some((broker, client_id)) = self.broker_client(platform)? else {
            return Ok(false);
        };
        let slot = self.slot(member, platform);
        let mut state = slot.lock().await;
        let name = access_name(member, platform);
        let Some(stored) = self.vault.read(name.clone()).await? else {
            return Ok(false);
        };
        let access = LastingAccess::from_secret(&stored)?;
        if access.client.id != client_id || external_id.trim().is_empty() {
            return Ok(false);
        }
        // Losing the answer does not mean the server failed to rotate a TikTok token.
        // Leave the vault intact but block any local refresh until ownership is resolved.
        let was_remote = state.remote_only;
        state.remote_only = true;
        let accepted = broker
            .import(member, platform, external_id, &client_id, &access.refresh)
            .await
            .map_err(redacted)?;
        if !accepted {
            state.remote_only = was_remote;
            return Ok(false);
        }
        state.live = None;
        self.vault.delete(name).await?;
        Ok(true)
    }

    pub(super) async fn connect_remote(
        &self,
        broker: &dyn SocialBroker,
        member: u32,
        platform: Platform,
        request: BrokerCode,
    ) -> CoreResult<RemoteChannel> {
        let slot = self.slot(member, platform);
        let mut state = slot.lock().await;
        let token = broker
            .exchange(member, platform, request)
            .await
            .map_err(redacted)?;
        state.remote_only = true;
        let channel = self.reader(platform).channel(&token).await?;
        broker
            .confirm(member, platform, &channel.external_id)
            .await
            .map_err(redacted)?;
        state.live = None;
        self.vault.delete(access_name(member, platform)).await?;
        Ok(channel)
    }
}
