use std::sync::{Arc, Mutex, MutexGuard};

use async_trait::async_trait;
use jiff::civil::Date;

use super::fake_api::{Gate, pass};
use super::support::{World, at};
use crate::domain::{
    AccessKind, Platform, Video, VideoCounts, VideoLink, VideosOverview, Visibility,
};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteChannel, RemoteGain, RemoteVideo, VideoPlatform};
use crate::secrets::Secret;
use crate::videos::ReadingOutcome;

pub const FIRST: &str = "2026-03-10T12:00:00Z";
/// Looked for wherever it must not be.
pub const TOKEN: &str = "ya29-not-for-your-eyes";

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

/// A platform as the tests want it to be.
pub struct RemotePlatform {
    pub channel: RemoteChannel,
    pub videos: Vec<RemoteVideo>,
    /// `None` when the platform has no such figures.
    pub gains: Option<Vec<RemoteGain>>,
    pub token_error: Option<fn() -> CoreError>,
    pub videos_error: Option<fn() -> CoreError>,
    pub gains_error: Option<fn() -> CoreError>,
    pub forget_error: Option<fn() -> CoreError>,
    /// Videos, first and last day of each request.
    pub gains_requests: Vec<(Vec<String>, Date, Date)>,
    /// Profiles whose access was asked for, in order: one entry per reading.
    pub readings: Vec<u32>,
    pub forgotten: Vec<u32>,
}

impl RemotePlatform {
    pub fn get(&mut self, external_id: &str) -> &mut RemoteVideo {
        let mut videos = self.videos.iter_mut();
        videos.find(|it| it.external_id == external_id).unwrap()
    }

    pub fn gain(&mut self, external_id: &str, day: &str, views: u64) {
        self.gains.get_or_insert_default().push(RemoteGain {
            external_id: external_id.to_owned(),
            day: day.parse().unwrap(),
            counts: VideoCounts {
                views: Some(views),
                ..VideoCounts::default()
            },
        });
    }
}

pub struct FakePlatform {
    platform: Platform,
    remote: Mutex<RemotePlatform>,
    /// When set, listing the videos signals `entered` then waits for `leave`.
    pub gate: Mutex<Option<Arc<Gate>>>,
}

impl FakePlatform {
    fn new(platform: Platform) -> Self {
        let remote = RemotePlatform {
            channel: remote_channel("mine"),
            videos: Vec::new(),
            gains: None,
            token_error: None,
            videos_error: None,
            gains_error: None,
            forget_error: None,
            gains_requests: Vec::new(),
            readings: Vec::new(),
            forgotten: Vec::new(),
        };
        Self {
            platform,
            remote: Mutex::new(remote),
            gate: Mutex::default(),
        }
    }

    pub fn remote(&self) -> MutexGuard<'_, RemotePlatform> {
        self.remote.lock().unwrap()
    }
}

#[async_trait]
impl VideoPlatform for FakePlatform {
    fn platform(&self) -> Platform {
        self.platform
    }

    async fn channel(&self, token: &Secret) -> CoreResult<RemoteChannel> {
        assert_eq!(token.expose(), TOKEN);
        Ok(self.remote().channel.clone())
    }

    async fn videos(&self, token: &Secret) -> CoreResult<Vec<RemoteVideo>> {
        assert_eq!(token.expose(), TOKEN);
        pass(&self.gate).await;
        let remote = self.remote();
        remote
            .videos_error
            .map_or_else(|| Ok(remote.videos.clone()), |error| Err(error()))
    }

    async fn gains(
        &self,
        token: &Secret,
        external_ids: &[String],
        from: Date,
        to: Date,
    ) -> CoreResult<Option<Vec<RemoteGain>>> {
        assert_eq!(token.expose(), TOKEN);
        let mut remote = self.remote();
        let request = (external_ids.to_vec(), from, to);
        remote.gains_requests.push(request);
        remote
            .gains_error
            .map_or_else(|| Ok(remote.gains.clone()), |error| Err(error()))
    }
}

pub struct FakeConnections([FakePlatform; 3]);

impl Default for FakeConnections {
    fn default() -> Self {
        Self(Platform::ALL.map(FakePlatform::new))
    }
}

impl FakeConnections {
    pub fn on(&self, platform: Platform) -> &FakePlatform {
        self.0.iter().find(|it| it.platform == platform).unwrap()
    }
}

#[async_trait]
impl Connections for FakeConnections {
    fn kind(&self, _platform: Platform) -> AccessKind {
        AccessKind::Consent
    }

    fn reader(&self, platform: Platform) -> &dyn VideoPlatform {
        self.on(platform)
    }

    async fn token(&self, member_id: u32, platform: Platform) -> CoreResult<Secret> {
        let mut remote = self.on(platform).remote();
        remote.readings.push(member_id);
        match remote.token_error {
            Some(error) => Err(error()),
            None => Ok(Secret::new(TOKEN.to_owned())),
        }
    }

    async fn forget(&self, member_id: u32, platform: Platform) -> CoreResult<()> {
        let mut remote = self.on(platform).remote();
        remote.forgotten.push(member_id);
        remote.forget_error.map_or(Ok(()), |error| Err(error()))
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
        let connections = self.connections.as_ref();
        self.world.service.read_channel(platform, connections).await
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
