//! TEMPORARY: stands for the accesses to the platforms until they are implemented. Says that nothing
//! is connected, and asks nothing to anyone.

use async_trait::async_trait;
use jiff::civil::Date;
use nexus_stats_core::domain::{AccessKind, Platform};
use nexus_stats_core::error::{CoreError, CoreResult};
use nexus_stats_core::platforms::{
    Connections, RemoteChannel, RemoteGain, RemoteVideo, VideoPlatform,
};
use nexus_stats_core::secrets::Secret;

pub struct NoConnections;

struct Unreachable(Platform);

static PLATFORMS: [Unreachable; 3] = [
    Unreachable(Platform::Youtube),
    Unreachable(Platform::Instagram),
    Unreachable(Platform::Tiktok),
];

#[async_trait]
impl Connections for NoConnections {
    fn kind(&self, platform: Platform) -> AccessKind {
        match platform {
            Platform::Youtube | Platform::Tiktok => AccessKind::Consent,
            Platform::Instagram => AccessKind::Token,
        }
    }

    fn reader(&self, platform: Platform) -> &dyn VideoPlatform {
        let [youtube, instagram, tiktok] = &PLATFORMS;
        match platform {
            Platform::Youtube => youtube,
            Platform::Instagram => instagram,
            Platform::Tiktok => tiktok,
        }
    }

    async fn token(&self, _member_id: u32, _platform: Platform) -> CoreResult<Secret> {
        Err(CoreError::NotConnected)
    }

    async fn forget(&self, _member_id: u32, _platform: Platform) -> CoreResult<()> {
        Ok(())
    }
}

#[async_trait]
impl VideoPlatform for Unreachable {
    fn platform(&self) -> Platform {
        self.0
    }

    async fn channel(&self, _token: &Secret) -> CoreResult<RemoteChannel> {
        Err(CoreError::NotConnected)
    }

    async fn videos(&self, _token: &Secret) -> CoreResult<Vec<RemoteVideo>> {
        Err(CoreError::NotConnected)
    }

    async fn gains(
        &self,
        _token: &Secret,
        _external_ids: &[String],
        _from: Date,
        _to: Date,
    ) -> CoreResult<Option<Vec<RemoteGain>>> {
        Err(CoreError::NotConnected)
    }
}
