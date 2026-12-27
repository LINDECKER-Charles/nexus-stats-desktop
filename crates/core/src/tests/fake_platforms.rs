//! Platforms that only live in memory.

use std::sync::{Arc, Mutex, MutexGuard};

use async_trait::async_trait;
use jiff::civil::Date;

use super::fake_api::{Gate, pass};
use super::video_support::remote_channel;
use crate::domain::{AccessKind, Platform, VideoCounts};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteChannel, RemoteGain, RemoteVideo, VideoPlatform};
use crate::secrets::Secret;

/// Looked for wherever it must not be.
pub const TOKEN: &str = "ya29-not-for-your-eyes";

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
    pub withdrawn: usize,
    /// When set, the platform is slow to answer: `entered` is signaled, then `leave` awaited.
    pub farewell: Option<Arc<Gate>>,
    pub client_forgotten: bool,
    /// How many times the token is refused before the platform accepts it.
    pub refusals: u32,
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
            withdrawn: 0,
            farewell: None,
            client_forgotten: false,
            refusals: 0,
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
        let mut remote = self.remote();
        if remote.refusals > 0 {
            remote.refusals -= 1;
            return Err(CoreError::PlatformRefused("out of date".to_owned()));
        }
        Ok(remote.channel.clone())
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

    async fn renew(
        &self,
        _member_id: u32,
        platform: Platform,
        refused: &Secret,
    ) -> CoreResult<Secret> {
        let error = self.on(platform).remote().token_error;
        error.map_or_else(|| Ok(refused.clone()), |error| Err(error()))
    }

    async fn forget_client(&self, platform: Platform) -> CoreResult<()> {
        self.on(platform).remote().client_forgotten = true;
        Ok(())
    }

    async fn forget(&self, member_id: u32, platform: Platform) -> CoreResult<Option<Secret>> {
        let mut remote = self.on(platform).remote();
        remote.forgotten.push(member_id);
        match remote.forget_error {
            Some(error) => Err(error()),
            None => Ok(Some(Secret::new(TOKEN.to_owned()))),
        }
    }

    async fn withdraw(&self, platform: Platform, access: Secret) {
        assert_eq!(access.expose(), TOKEN);
        let farewell = Mutex::new(self.on(platform).remote().farewell.clone());
        pass(&farewell).await;
        self.on(platform).remote().withdrawn += 1;
    }
}
