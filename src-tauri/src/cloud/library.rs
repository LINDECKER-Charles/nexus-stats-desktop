//! Non-public tracking and channel histories use different permissions from public Nexus data.
mod cache;
use super::api::{self, Api, Failure, Result};
use super::exchange::digest;
use super::{Cloud, Link, social::Sharing};
use cache::Cache;
use nexus_stats_core::domain::{LanguagePreference, Platform, Settings};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::PoisonError;
use tauri::Emitter;

#[derive(Default, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Progress {
    #[default]
    Local,
    Syncing,
    Synced,
    Error,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Account {
    email: String,
    devices: u32,
    totp: bool,
    admin: bool,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(super) struct Options {
    language: LanguagePreference,
    digest: bool,
    digest_time: String,
    notifications: bool,
    unlisted: bool,
}

impl From<&Settings> for Options {
    fn from(s: &Settings) -> Self {
        Self {
            language: s.language,
            digest: s.daily_digest_enabled,
            digest_time: s.daily_digest_time.clone(),
            notifications: s.notifications_enabled,
            unlisted: s.follow_unlisted_videos,
        }
    }
}

impl Options {
    fn apply(&self, mut settings: Settings) -> Settings {
        settings.language = self.language;
        settings.daily_digest_enabled = self.digest;
        settings.daily_digest_time.clone_from(&self.digest_time);
        settings.notifications_enabled = self.notifications;
        settings.follow_unlisted_videos = self.unlisted;
        settings
    }
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Scope {
    Tracking,
    Youtube,
    Tiktok,
}
impl Scope {
    const fn path(self) -> &'static str {
        match self {
            Self::Tracking => "tracking",
            Self::Youtube => "youtube",
            Self::Tiktok => "tiktok",
        }
    }
    const fn platform(self) -> Option<Platform> {
        match self {
            Self::Tracking => None,
            Self::Youtube => Some(Platform::Youtube),
            Self::Tiktok => Some(Platform::Tiktok),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    scope: Scope,
    member: u32,
    external_id: String,
    revision: u64,
    digest: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Index {
    account: Account,
    settings: Options,
    entries: Vec<Entry>,
    collect_videos: bool,
}

impl Entry {
    async fn export(&self, cloud: &Cloud) -> Result<Vec<u8>> {
        let service = cloud.profiles.service(self.member).await?;
        if let Some(platform) = self.scope.platform() {
            if service.channel_identity(platform).await? != self.external_id {
                return Err(Failure::Race);
            }
            Ok(service.export_videos_sync(self.member, platform).await?)
        } else {
            Ok(service.export_tracking_sync(self.member).await?)
        }
    }

    async fn import(&self, cloud: &Cloud, bytes: &[u8], base: Option<&[u8]>) -> Result<()> {
        let service = cloud.profiles.service(self.member).await?;
        if let Some(platform) = self.scope.platform() {
            service
                .import_videos_sync(self.member, platform, bytes, base)
                .await?;
        } else {
            service
                .import_tracking_sync(self.member, bytes, base)
                .await?;
        }
        Ok(())
    }

    async fn exchange(
        &self,
        cloud: &Cloud,
        api: &Api<'_>,
        cache: &Cache,
        changed: &mut bool,
    ) -> Result<()> {
        let mut local = self.export(cloud).await?;
        let base = cache.load(self);
        let current = digest(&local);
        let common = base.as_deref().map(digest);
        if current == self.digest {
            if common.as_ref() != Some(&current) {
                cache.save(self, local)?;
            }
            return Ok(());
        }
        if self.revision > 0 && common.as_ref() != Some(&self.digest) {
            let path = format!("library/get/{}/{}", self.member, self.scope.path());
            let bytes = api::send(
                api.post(&path).json(&json!({"revision":self.revision})),
                nexus_stats_core::MAX_SNAPSHOT_BYTES,
            )
            .await?;
            if digest(&bytes) != self.digest {
                return Err(Failure::Offline);
            }
            self.import(cloud, &bytes, base.as_deref()).await?;
            *changed = true;
            local = self.export(cloud).await?;
        }
        if digest(&local) != self.digest {
            let path = format!("library/put/{}/{}", self.member, self.scope.path());
            api::send(
                api.post(&path)
                    .header("X-Revision", self.revision)
                    .header("Content-Type", "application/json")
                    .body(local.clone()),
                1024,
            )
            .await?;
        }
        cache.save(self, local)?;
        Ok(())
    }
}

impl Cloud {
    pub(super) fn prune_cache(&self) {
        if let Some(root) = self.marker.parent() {
            Cache::prune(root, &[]);
        }
    }

    fn progress(&self, tracking: Progress, videos: Progress) {
        let mut state = self.status.lock().unwrap_or_else(PoisonError::into_inner);
        state.tracking = tracking;
        state.videos = videos;
    }

    async fn library(&self, link: &mut Link) -> Result<()> {
        let client = api::client()?;
        let token = link.token.clone();
        let api = Api {
            client: &client,
            token: &token,
        };
        let options = Options::from(&self.profiles.settings());
        let index: Index = api::read(
            api.post("library/index")
                .json(&json!({"settings":options,"previous":link.options})),
        )
        .await?;
        self.collect_videos
            .store(index.collect_videos, std::sync::atomic::Ordering::Release);
        self.status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .account = Some(index.account);
        let mut changed = false;
        let settings = self.profiles.settings();
        if options != index.settings && Options::from(&settings) == options {
            self.profiles
                .update_settings(index.settings.apply(settings))
                .await?;
            self.videos.reschedule();
            changed = true;
        }
        link.options = Some(index.settings);
        self.merge_library(link, &api, &index.entries, changed)
            .await
    }

    async fn merge_library(
        &self,
        link: &Link,
        api: &Api<'_>,
        entries: &[Entry],
        mut changed: bool,
    ) -> Result<()> {
        let root = self.marker.parent().ok_or(Failure::Offline)?;
        let cache = Cache::new(root, api.token)?;
        Cache::prune(root, entries);
        let mut tracking = Progress::Synced;
        let mut videos = if self.broker.sharing() == Sharing::Error {
            Progress::Error
        } else {
            Progress::Local
        };
        for entry in entries.iter().filter(|e| link.known.contains(&e.member)) {
            let state = if entry.scope == Scope::Tracking {
                &mut tracking
            } else {
                &mut videos
            };
            if *state == Progress::Local {
                *state = Progress::Synced;
            }
            match entry.exchange(self, api, &cache, &mut changed).await {
                Ok(()) => {}
                Err(Failure::Race) if *state != Progress::Error => *state = Progress::Syncing,
                Err(_) => *state = Progress::Error,
            }
        }
        self.progress(tracking, videos);
        if changed {
            let _ = self.app.emit("cloud-changed", ());
        }
        Ok(())
    }

    pub(super) async fn sync_library(&self, link: &mut Link) {
        if self.library(link).await.is_err() {
            self.progress(
                Progress::Error,
                if self.broker.sharing() == Sharing::Local {
                    Progress::Local
                } else {
                    Progress::Error
                },
            );
        }
    }
}
