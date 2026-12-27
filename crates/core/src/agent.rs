//! What an agent may read and change, from another process than the application. Databases are
//! opened for the time of a call, as they are: only the application creates, migrates or repairs
//! them.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::clock::Clock;
use crate::domain::{Account, ModRef, Video, VideoLink};
use crate::error::{CoreError, CoreResult};
use crate::nexus::NexusApi;
use crate::profiles::files::{self, DataFiles};
use crate::service::StatsService;
use crate::storage::videos::{self, Selection};
use crate::storage::{self, Schema, profiles};

/// A video, with the text in which an agent looks for the mods.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedVideo {
    pub video: Video,
    pub description: String,
}

pub struct AgentDesk {
    files: DataFiles,
    api: Arc<dyn NexusApi>,
    clock: Arc<dyn Clock>,
}

impl AgentDesk {
    /// `api` is never asked anything: a service cannot be made without one.
    pub fn new(directory: &Path, api: Arc<dyn NexusApi>, clock: Arc<dyn Clock>) -> Self {
        Self {
            files: DataFiles::existing(directory),
            api,
            clock,
        }
    }

    /// In the order they were added.
    pub async fn profiles(&self) -> CoreResult<Vec<Account>> {
        let database = self.files.application();
        files::blocking(move || {
            let conn = storage::join(&database, Schema::Application)?;
            let stored = profiles::list(&conn)?;
            Ok(stored.into_iter().map(|profile| profile.account).collect())
        })
        .await
    }

    /// Those that left the public list are not told.
    pub async fn mods(&self, member_id: u32) -> CoreResult<Vec<ModRef>> {
        let service = self.service(member_id).await?;
        let mods = service.mods().await;
        service.close().await;
        Ok(mods?.into_iter().map(|item| item.reference).collect())
    }

    /// Every video of the channels, followed or not, most recently published first.
    pub async fn videos(&self, member_id: u32) -> CoreResult<Vec<DescribedVideo>> {
        let service = self.service(member_id).await?;
        let described = service.described_videos().await;
        service.close().await;
        described
    }

    /// Follows each video and replaces the mods it is about. All or nothing.
    pub async fn link(&self, member_id: u32, links: Vec<VideoLink>) -> CoreResult<()> {
        let service = self.service(member_id).await?;
        let outcome = service.follow_videos(links).await;
        service.close().await;
        outcome.map(drop)
    }

    /// Erases their figures and what they were linked to. All or nothing.
    pub async fn unfollow(&self, member_id: u32, video_ids: Vec<i64>) -> CoreResult<()> {
        let service = self.service(member_id).await?;
        let outcome = service.unfollow_videos(video_ids).await;
        service.close().await;
        outcome
    }

    /// A file may outlive its profile for a while: the list has the last word.
    async fn service(&self, member_id: u32) -> CoreResult<StatsService> {
        let followed = self.profiles().await?;
        if !followed
            .iter()
            .any(|account| account.member_id == member_id)
        {
            return Err(CoreError::NotTracking);
        }
        let database = self.files.profile(member_id);
        let (api, clock) = (Arc::clone(&self.api), Arc::clone(&self.clock));
        files::blocking(move || StatsService::join(&database, api, clock)).await
    }
}

impl StatsService {
    async fn described_videos(&self) -> CoreResult<Vec<DescribedVideo>> {
        let library = self.video_library().await?;
        let stored = self.read_tracked(|conn| videos::list(conn, Selection::Everything));
        let mut descriptions: HashMap<i64, String> = stored
            .await?
            .into_iter()
            .map(|video| (video.reference.id, video.description))
            .collect();
        let described = library.into_iter().map(|video| DescribedVideo {
            description: descriptions.remove(&video.reference.id).unwrap_or_default(),
            video,
        });
        Ok(described.collect())
    }
}
