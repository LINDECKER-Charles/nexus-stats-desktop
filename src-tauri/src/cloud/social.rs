//! The browser and the webview never receive credentials from a paired device.
//! This broker requests a short-lived access token for a previously approved profile.
mod reconcile;

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use nexus_stats_core::domain::Platform;
use nexus_stats_core::error::{CoreError, CoreResult};
use nexus_stats_core::platforms::{BrokerCode, SocialBroker};
use nexus_stats_core::secrets::Secret;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::api;

#[derive(Default, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Sharing {
    #[default]
    Local,
    Shared,
    Error,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Grant {
    member: u32,
    platform: Platform,
    external_id: String,
    #[serde(default)]
    removed: bool,
}

#[derive(Default, Deserialize, Clone)]
struct Directory {
    enabled: bool,
    clients: HashMap<Platform, String>,
    grants: Vec<Grant>,
}

impl Directory {
    fn grant(&self, member: u32, platform: Platform) -> Option<&Grant> {
        self.grants
            .iter()
            .find(|g| g.member == member && g.platform == platform)
    }
}

#[derive(Default)]
struct Session {
    device: Option<Secret>,
    ready: bool,
    awaiting_status: bool,
    directory: Directory,
    blocked: HashSet<(u32, Platform)>,
    sharing: Sharing,
}

#[derive(Default)]
pub struct Broker(Mutex<Session>);

impl Broker {
    fn session(&self) -> MutexGuard<'_, Session> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn clear(&self) {
        *self.session() = Session::default();
    }

    pub fn await_status(&self) {
        self.session().awaiting_status = true;
    }

    pub fn ready(&self) -> bool {
        self.session().ready
    }

    pub fn sharing(&self) -> Sharing {
        self.session().sharing
    }

    fn device(&self) -> CoreResult<Secret> {
        self.session().device.clone().ok_or(CoreError::NotConnected)
    }

    async fn reload(&self, device: &Secret) -> CoreResult<Directory> {
        let data: Directory = request(device, "status", &json!({})).await?;
        let mut session = self.session();
        if session.device.as_ref() != Some(device) {
            return Err(CoreError::ConnectionInterrupted);
        }
        session.directory = data.clone();
        session.awaiting_status = false;
        Ok(data)
    }

    fn managed(&self, member: u32, platform: Platform) -> CoreResult<bool> {
        let session = self.session();
        if session.awaiting_status || session.blocked.contains(&(member, platform)) {
            return Err(CoreError::PlatformUnavailable(
                "authorization pending".into(),
            ));
        }
        match session.directory.grant(member, platform) {
            Some(grant) if grant.removed => Err(CoreError::NotConnected),
            Some(_) => Ok(session.directory.enabled),
            None => Ok(false),
        }
    }

    async fn short(&self, path: &str, payload: &Value) -> CoreResult<Secret> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Response {
            access_token: String,
            expires_in: u64,
        }
        let device = self.device()?;
        let data: Response = request(&device, path, payload).await?;
        if data.expires_in == 0 || data.access_token.is_empty() || self.device()? != device {
            return Err(CoreError::NotConnected);
        }
        Ok(Secret::new(data.access_token))
    }
}

async fn request<T: serde::de::DeserializeOwned>(
    device: &Secret,
    path: &str,
    payload: &Value,
) -> CoreResult<T> {
    let unavailable = || CoreError::PlatformUnavailable("sync portal unavailable".into());
    let client = api::client().map_err(|_| unavailable())?;
    let mut reply = client
        .post(format!("{}api/social/{path}", api::ORIGIN))
        .bearer_auth(device.expose())
        .json(payload)
        .send()
        .await
        .map_err(|_| unavailable())?;
    match reply.status().as_u16() {
        200 => {}
        401 | 404 => return Err(CoreError::NotConnected),
        403 => return Err(CoreError::PlatformRefused("access refused".into())),
        409 => return Err(CoreError::SyncInProgress),
        _ => return Err(unavailable()),
    }
    let mut buf = Vec::new();
    while let Some(chunk) = reply.chunk().await.map_err(|_| unavailable())? {
        if buf.len() + chunk.len() > 65536 {
            return Err(unavailable());
        }
        buf.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&buf).map_err(|_| unavailable())
}

#[derive(Deserialize)]
struct Done {
    ok: bool,
}

#[async_trait]
impl SocialBroker for Broker {
    fn client_id(&self, platform: Platform) -> Option<String> {
        let session = self.session();
        if !session.directory.enabled || platform == Platform::Instagram {
            return None;
        }
        session.directory.clients.get(&platform).cloned()
    }

    async fn token(
        &self,
        member: u32,
        platform: Platform,
        refused: Option<&Secret>,
    ) -> CoreResult<Option<Secret>> {
        if !self.managed(member, platform)? {
            return Ok(None);
        }
        let mut body = json!({"member":member,"platform":platform});
        if let Some(refused) = refused {
            body["refused"] = json!(refused.expose());
        }
        self.short("token", &body).await.map(Some)
    }

    async fn import(
        &self,
        member: u32,
        platform: Platform,
        external_id: &str,
        client_id: &str,
        refresh: &Secret,
    ) -> CoreResult<bool> {
        if self.client_id(platform).as_deref() != Some(client_id) {
            return Ok(false);
        }
        let device = self.device()?;
        self.session().blocked.insert((member, platform));
        let body = json!({"member":member,"platform":platform,"externalId":external_id,
            "clientId":client_id,"refreshToken":refresh.expose()});
        match request::<Done>(&device, "import", &body).await {
            Ok(Done { ok: true }) | Err(CoreError::SyncInProgress) => {}
            Ok(_) => return Err(CoreError::NotConnected),
            Err(error) => return Err(error),
        }
        self.confirm(member, platform, external_id).await?;
        Ok(true)
    }

    async fn exchange(
        &self,
        member: u32,
        platform: Platform,
        request: BrokerCode,
    ) -> CoreResult<Secret> {
        if self.client_id(platform).is_none() {
            return Err(CoreError::NotConnected);
        }
        let body = json!({"member":member,"platform":platform,"code":request.code.expose(),
            "redirectUri":request.redirect_uri,"verifier":request.verifier.expose()});
        self.short("exchange", &body).await
    }

    async fn confirm(&self, member: u32, platform: Platform, external_id: &str) -> CoreResult<()> {
        let directory = self.reload(&self.device()?).await?;
        if !directory
            .grant(member, platform)
            .is_some_and(|g| !g.removed && g.external_id == external_id)
        {
            return Err(CoreError::NotConnected);
        }
        self.session().blocked.remove(&(member, platform));
        Ok(())
    }

    async fn remove(&self, member: u32, platform: Platform) -> CoreResult<bool> {
        if self.session().awaiting_status {
            return Err(CoreError::PlatformUnavailable(
                "authorization pending".into(),
            ));
        }
        let existing = self.session().directory.grant(member, platform).cloned();
        let Some(grant) = existing else {
            return Ok(false);
        };
        if grant.removed {
            return Ok(true);
        }
        if !self.managed(member, platform)? {
            return Ok(false);
        }
        let device = self.device()?;
        let done: Done = request(
            &device,
            "remove",
            &json!({"member":member,"platform":platform}),
        )
        .await?;
        if !done.ok {
            return Err(CoreError::NotConnected);
        }
        let mut session = self.session();
        for grant in &mut session.directory.grants {
            if grant.member == member && grant.platform == platform {
                grant.removed = true;
            }
        }
        Ok(true)
    }
}
