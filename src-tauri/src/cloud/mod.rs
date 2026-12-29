//! Explicit opt-in. The web password and the second factor never transit through Tauri.
mod api;
mod exchange;
mod library;
use library::Progress;
pub(crate) mod social;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use nexus_stats_core::error::IpcError;
use nexus_stats_core::platforms::Accesses;
use nexus_stats_core::secrets::{Secret, SecretStore};
use nexus_stats_core::{Profiles, SyncCoordinator};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use tokio::sync::Mutex as AsyncMutex;

use crate::credentials::SystemStore;
use crate::state::AppState;
use crate::videos::VideoRunner;
use api::{Api, Failure, Result};

const SLOT: &str = "nexus-cloud/v1";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Role {
    Standalone,
    Connecting,
    Leader,
    Follower,
    Server,
    Offline,
    Revoked,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    role: Role,
    tracking: Progress,
    videos: Progress,
    account: Option<library::Account>,
    social: social::Sharing,
    last_sync_at: Option<jiff::Timestamp>,
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Link {
    token: String,
    minutes: Option<u32>,
    options: Option<library::Options>,
    known: BTreeSet<u32>,
    paused: BTreeSet<u32>,
}

pub struct Cloud {
    app: AppHandle,
    profiles: Arc<Profiles>,
    videos: VideoRunner,
    collect_videos: std::sync::atomic::AtomicBool,
    broker: Arc<social::Broker>,
    accesses: Arc<Accesses>,
    store: SystemStore,
    marker: PathBuf,
    status: Mutex<Status>,
    link: AsyncMutex<Option<Link>>,
    pub wake: tokio::sync::Notify,
}

impl Cloud {
    pub fn new(
        app: &AppHandle,
        directory: &std::path::Path,
        profiles: Arc<Profiles>,
        videos: VideoRunner,
        broker: Arc<social::Broker>,
        accesses: Arc<Accesses>,
    ) -> Self {
        let marker = directory.join("paired-v1");
        let store = SystemStore::for_app(app);
        let role = if matches!(marker.try_exists(), Ok(false)) {
            Role::Standalone
        } else {
            Role::Connecting
        };
        if role == Role::Connecting {
            broker.await_status();
        }
        Self {
            app: app.clone(),
            profiles,
            videos,
            collect_videos: std::sync::atomic::AtomicBool::new(false),
            broker,
            accesses,
            store,
            marker,
            status: Mutex::new(Status {
                role,
                social: social::Sharing::Local,
                account: None,
                tracking: Progress::Local,
                videos: Progress::Local,
                last_sync_at: None,
            }),
            link: AsyncMutex::new(None),
            wake: tokio::sync::Notify::new(),
        }
    }

    fn status(&self) -> Status {
        let mut status = self
            .status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        status.social = self.broker.sharing();
        status
    }

    pub fn videos_ready(&self) -> bool {
        self.standalone()
            || (self.broker.ready()
                && (self.broker.sharing() == social::Sharing::Local
                    || self
                        .collect_videos
                        .load(std::sync::atomic::Ordering::Acquire)))
    }

    fn set(&self, role: Role) {
        let mut state = self.status.lock().unwrap_or_else(PoisonError::into_inner);
        state.role = role;
        if matches!(role, Role::Standalone | Role::Revoked | Role::Connecting) {
            state.account = None;
            state.tracking = if role == Role::Connecting {
                Progress::Syncing
            } else {
                Progress::Local
            };
            state.videos = state.tracking;
        }
        match role {
            Role::Leader | Role::Follower | Role::Server => {
                state.last_sync_at = Some(jiff::Timestamp::now());
            }
            Role::Standalone | Role::Revoked | Role::Connecting => state.last_sync_at = None,
            Role::Offline => {}
        }
    }

    fn save(&self, link: &Link) -> Result<()> {
        let encoded = serde_json::to_string(link).map_err(|_| Failure::Offline)?;
        Ok(self.store.write(SLOT, &Secret::new(encoded))?)
    }

    fn restore(&self) -> Result<Link> {
        let secret = self.store.read(SLOT)?.ok_or(Failure::Offline)?;
        serde_json::from_str(secret.expose()).map_err(|_| Failure::Offline)
    }

    pub fn standalone(&self) -> bool {
        matches!(self.status().role, Role::Standalone | Role::Revoked)
    }

    async fn pair(&self, code: &str) -> Result<()> {
        let mut saved = self.link.lock().await;
        if !self.standalone() || code.len() != 32 {
            return Err(Failure::Offline);
        }
        let link = Link {
            token: api::pair(code).await?,
            ..Link::default()
        };
        if std::fs::write(&self.marker, b"1").is_err() || self.save(&link).is_err() {
            if let Ok(client) = api::client() {
                let _ = Api {
                    client: &client,
                    token: &link.token,
                }
                .disconnect()
                .await;
            }
            let _ = std::fs::remove_file(&self.marker);
            return Err(Failure::Offline);
        }
        *saved = Some(link);
        self.broker.await_status();
        self.set(Role::Connecting);
        self.wake.notify_one();
        Ok(())
    }

    fn clear(&self, role: Role) -> Result<()> {
        self.broker.clear();
        self.prune_cache();
        self.collect_videos
            .store(false, std::sync::atomic::Ordering::Release);
        self.store.delete(SLOT)?;
        if self.marker.exists() {
            std::fs::remove_file(&self.marker).map_err(|_| Failure::Offline)?;
        }
        self.set(role);
        Ok(())
    }

    async fn disconnect(&self) -> Result<()> {
        let mut saved = self.link.lock().await;
        if let Some(link) = saved.clone().or_else(|| self.restore().ok()) {
            let client = api::client()?;
            let api = Api {
                client: &client,
                token: &link.token,
            };
            if !matches!(api.disconnect().await, Ok(()) | Err(Failure::Revoked)) {
                return Err(Failure::Offline);
            }
        }
        self.clear(Role::Standalone)?;
        *saved = None;
        Ok(())
    }

    pub async fn tick(&self, coordinator: &SyncCoordinator) {
        let mut saved = self.link.lock().await;
        if self.standalone() {
            return;
        }
        let Ok(mut link) = saved.clone().map_or_else(|| self.restore(), Ok) else {
            self.set(Role::Offline);
            return;
        };
        let before = link.clone();
        let result = self.exchange(coordinator, &mut link).await;
        if result.is_ok()
            && self
                .broker
                .synchronize(
                    &link.token,
                    &link.known,
                    &self.profiles,
                    &self.accesses,
                    &self.videos,
                )
                .await
        {
            let _ = self.app.emit("cloud-changed", ());
        }
        if result.is_ok() {
            self.sync_library(&mut link).await;
        }
        if link != before && self.save(&link).is_err() {
            self.set(Role::Offline);
            return;
        }
        *saved = Some(link);
        match result {
            Ok(role) => self.set(role),
            Err(Failure::Offline) => self.set(Role::Offline),
            Err(Failure::Race) => {}
            Err(Failure::Revoked) => {
                *saved = None;
                if self.clear(Role::Revoked).is_err() {
                    self.set(Role::Offline);
                }
            }
        }
    }
}

#[tauri::command]
pub async fn cloud_status(state: State<'_, AppState>) -> std::result::Result<Status, IpcError> {
    Ok(state.services()?.cloud.status())
}

#[tauri::command]
pub async fn cloud_pair(state: State<'_, AppState>, code: String) -> std::result::Result<(), ()> {
    state
        .services()
        .map_err(|_| ())?
        .cloud
        .pair(code.trim())
        .await
        .map_err(|_| ())
}

#[tauri::command]
pub async fn cloud_disconnect(state: State<'_, AppState>) -> std::result::Result<(), ()> {
    state
        .services()
        .map_err(|_| ())?
        .cloud
        .disconnect()
        .await
        .map_err(|_| ())
}

#[tauri::command]
pub async fn cloud_portal(app: AppHandle) -> std::result::Result<(), ()> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(api::ORIGIN, None::<&str>)
        .map_err(|_| ())
}
