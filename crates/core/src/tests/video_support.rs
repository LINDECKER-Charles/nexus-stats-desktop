use std::sync::{Arc, MutexGuard};

use super::fake_platforms::{FakeConnections, RemotePlatform};
use super::support::{World, at};
use crate::domain::{Platform, Video, VideoCounts, VideoLink, VideosOverview, Visibility};
use crate::error::CoreResult;
use crate::platforms::{RemoteChannel, RemoteVideo};
use crate::videos::ReadingOutcome;

pub const FIRST: &str = "2026-03-10T12:00:00Z";

pub fn counts(views: u64, likes: u64, comments: u64) -> VideoCounts {
    VideoCounts {
        views: Some(views),
        likes: Some(likes),
        comments: Some(comments),
    }
}

/// Published on the first of March, titled after its identifier.
pub fn remote_video(external_id: &str, counts: VideoCounts) -> RemoteVideo {
    RemoteVideo {
        external_id: external_id.to_owned(),
        url: format!("https://www.youtube.com/watch?v={external_id}"),
        title: format!("Video {external_id}"),
        description: String::new(),
        thumbnail_url: None,
        visibility: Visibility::Public,
        published_at: at("2026-03-01T12:00:00Z"),
        counts,
    }
}

pub fn remote_channel(external_id: &str) -> RemoteChannel {
    RemoteChannel {
        external_id: external_id.to_owned(),
        name: format!("Channel {external_id}"),
        url: format!("https://www.youtube.com/channel/{external_id}"),
        followers: Some(100),
    }
}

/// An author with mods `a` and `b`, whose `YouTube` channel has just been connected. It lists `v1`
/// and `v2`, which nobody follows yet.
pub struct Studio {
    pub world: World,
    pub connections: Arc<FakeConnections>,
}

impl Studio {
    pub async fn new() -> Self {
        Self::in_zone("UTC0").await
    }

    pub async fn in_zone(zone: &str) -> Self {
        let world = World::in_zone(FIRST, zone);
        for uid in ["a", "b"] {
            world.api.remote().add_mod(uid, 1);
        }
        world.track_and_sync().await;
        let studio = Self {
            world,
            connections: Arc::default(),
        };
        studio.youtube().videos = vec![
            remote_video("v1", counts(1_000, 10, 1)),
            remote_video("v2", counts(2_000, 20, 2)),
        ];
        studio.connect(Platform::Youtube).await;
        studio
    }

    pub async fn connect(&self, platform: Platform) {
        let channel = self.connections.on(platform).remote().channel.clone();
        let service = &self.world.service;
        service.replace_channel(platform, &channel).await.unwrap();
        self.read(platform).await.unwrap();
    }

    pub fn youtube(&self) -> MutexGuard<'_, RemotePlatform> {
        self.connections.on(Platform::Youtube).remote()
    }

    pub async fn read(&self, platform: Platform) -> CoreResult<ReadingOutcome> {
        self.read_with(platform, true).await
    }

    pub async fn read_with(
        &self,
        platform: Platform,
        unlisted: bool,
    ) -> CoreResult<ReadingOutcome> {
        let connections = self.connections.as_ref();
        let service = &self.world.service;
        service.read_channel(platform, connections, unlisted).await
    }

    pub async fn try_read_at(&self, now: &str) -> CoreResult<ReadingOutcome> {
        self.world.clock.set(now);
        self.read(Platform::Youtube).await
    }

    pub async fn read_at(&self, now: &str) -> ReadingOutcome {
        self.try_read_at(now).await.unwrap()
    }

    /// Counters of a video at a reading.
    pub async fn see(&self, now: &str, external_id: &str, counts: VideoCounts) -> ReadingOutcome {
        self.youtube().get(external_id).counts = counts;
        self.read_at(now).await
    }

    pub async fn library(&self) -> Vec<Video> {
        self.world.service.video_library().await.unwrap()
    }

    pub async fn overview(&self) -> VideosOverview {
        self.world.service.videos().await.unwrap()
    }

    pub async fn video(&self, external_id: &str) -> Video {
        let title = format!("Video {external_id}");
        let library = self.library().await;
        let mut videos = library.into_iter();
        videos.find(|it| it.reference.title == title).unwrap()
    }

    pub async fn id(&self, external_id: &str) -> i64 {
        self.video(external_id).await.reference.id
    }

    pub async fn follow(&self, external_id: &str, mods: &[&str]) -> bool {
        let links = vec![link(self.id(external_id).await, mods)];
        self.world.service.follow_videos(links).await.unwrap()
    }
}

pub fn link(video_id: i64, mods: &[&str]) -> VideoLink {
    VideoLink {
        video_id,
        mod_uids: mods.iter().map(ToString::to_string).collect(),
    }
}
