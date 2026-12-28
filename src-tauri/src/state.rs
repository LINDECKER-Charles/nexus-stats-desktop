use std::sync::Arc;

use nexus_stats_core::clock::{Clock, SystemClock};
use nexus_stats_core::domain::Profile;
use nexus_stats_core::error::{CoreError, CoreResult, IpcError};
use nexus_stats_core::nexus::NexusClient;
use nexus_stats_core::platforms::Accesses;
use nexus_stats_core::{Profiles, VideoCoordinator};
use tauri::{AppHandle, Manager};

use crate::announcer::Announcer;
use crate::browser::SystemBrowser;
use crate::credentials::SystemStore;
use crate::sync::SyncRunner;
use crate::videos::VideoRunner;

pub struct Services {
    pub profiles: Arc<Profiles>,
    pub cloud: Arc<crate::cloud::Cloud>,
    pub sync: SyncRunner,
    pub videos: VideoRunner,
    pub accesses: Arc<Accesses>,
    pub announcer: Arc<Announcer>,
}

impl Services {
    pub async fn profile_list(&self) -> Vec<Profile> {
        let mut list = Vec::new();
        for profile in self.profiles.list() {
            let unread = match self.profiles.service(profile.account.member_id).await {
                Ok(service) => service.unread_activity().await,
                Err(error) => Err(error),
            };
            list.push(Profile {
                sync: self.sync.status(profile.account.member_id),
                unread_activity: unread.ok(),
                active: profile.active,
                account: profile.account,
            });
        }
        list
    }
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
    let version = app.package_info().version.to_string();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let profiles = Arc::new(Profiles::open(
        &directory,
        Arc::new(NexusClient::new(&version)?),
        Arc::clone(&clock),
    )?);
    let announcer = Arc::new(Announcer::new(app.clone(), Arc::clone(&profiles)));
    let broker = Arc::new(crate::cloud::social::Broker::default());
    let accesses = Arc::new(
        Accesses::new(
            &version,
            Arc::new(SystemStore::new(&app.config().identifier)),
            Arc::clone(&clock),
            Arc::new(SystemBrowser),
        )?
        .with_broker(broker.clone()),
    );
    let videos = VideoRunner::new(VideoCoordinator::new(
        Arc::clone(&profiles),
        accesses.clone(),
        Arc::clone(&clock),
        announcer.clone(),
    ));
    let cloud = Arc::new(crate::cloud::Cloud::new(
        app,
        &directory,
        Arc::clone(&profiles),
        videos.clone(),
        broker,
        Arc::clone(&accesses),
    ));
    let sync = SyncRunner::new(
        Arc::clone(&announcer),
        Arc::clone(&profiles),
        clock,
        Arc::clone(&cloud),
    )
    .await;
    Ok(Services {
        profiles,
        cloud,
        sync,
        videos,
        accesses,
        announcer,
    })
}
