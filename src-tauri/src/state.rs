use std::sync::{Arc, PoisonError, RwLock};

use nexus_stats_core::StatsService;
use nexus_stats_core::clock::SystemClock;
use nexus_stats_core::domain::Settings;
use nexus_stats_core::error::{CoreError, CoreResult, IpcError};
use nexus_stats_core::nexus::NexusClient;
use tauri::{AppHandle, Manager};

use crate::sync::SyncCoordinator;

const DATABASE_FILE: &str = "nexus-stats.db";

/// Settings are read synchronously by window events and notifications, hence this cached copy.
#[derive(Clone)]
pub struct SettingsCache(Arc<RwLock<Settings>>);

impl SettingsCache {
    fn new(settings: Settings) -> Self {
        Self(Arc::new(RwLock::new(settings)))
    }

    pub fn get(&self) -> Settings {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn set(&self, settings: Settings) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = settings;
    }
}

pub struct Services {
    pub stats: Arc<StatsService>,
    pub settings: SettingsCache,
    pub sync: SyncCoordinator,
}

/// A database that cannot be opened must not close the app silently: the failure is kept and
/// returned by every command, so the UI can explain it.
pub struct AppState(Result<Services, IpcError>);

impl AppState {
    pub async fn open(app: &AppHandle) -> Self {
        Self(open_services(app).await.map_err(|error| {
            log::error!("could not start the services: {error}");
            error.to_ipc()
        }))
    }

    pub fn services(&self) -> Result<&Services, IpcError> {
        self.0.as_ref().map_err(Clone::clone)
    }
}

async fn open_services(app: &AppHandle) -> CoreResult<Services> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| CoreError::Storage(error.to_string()))?;
    std::fs::create_dir_all(&directory).map_err(|error| CoreError::Storage(error.to_string()))?;

    let version = app.package_info().version.to_string();
    let stats = Arc::new(StatsService::open(
        &directory.join(DATABASE_FILE),
        Arc::new(NexusClient::new(&version)?),
        Arc::new(SystemClock),
    )?);
    let settings = SettingsCache::new(stats.settings().await?);
    let last_sync_at = stats.last_sync_at().await?;
    let sync = SyncCoordinator::new(app.clone(), stats.clone(), settings.clone(), last_sync_at);

    Ok(Services {
        stats,
        settings,
        sync,
    })
}
