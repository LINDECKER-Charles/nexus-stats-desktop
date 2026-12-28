//! Single-use video reading. The caller provides a fresh working directory and removes it on exit.
use std::io::{self, Read, Write};
use std::{path::Path, process::ExitCode, sync::Arc};

use async_trait::async_trait;
use nexus_stats_core::clock::{Clock, SystemClock};
use nexus_stats_core::domain::{AccessKind, Platform};
use nexus_stats_core::error::{CoreError, CoreResult};
use nexus_stats_core::nexus::NexusClient;
use nexus_stats_core::platforms::{Accesses, Browser, Connections, RemoteChannel, VideoPlatform};
use nexus_stats_core::secrets::{Secret, SecretStore};
use nexus_stats_core::{MAX_SNAPSHOT_BYTES, Profiles, StatsService};
use serde::Deserialize;
use serde_json::Value;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const LIMIT: usize = 3 * MAX_SNAPSHOT_BYTES + 65_536;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    member: u32,
    platform: Platform,
    unlisted: bool,
    token: String,
    nexus: Value,
    library: Value,
    tracking: Option<Value>,
}

fn invalid() -> CoreError {
    CoreError::InvalidInput(String::new())
}

fn input(reader: impl Read) -> CoreResult<Job> {
    let bytes = io::read_to_string(reader.take(LIMIT as u64 + 1)).map_err(|_| invalid())?;
    if bytes.len() > LIMIT {
        return Err(invalid());
    }
    let job: Job = serde_json::from_str(&bytes).map_err(|_| invalid())?;
    let token = &job.token;
    if !matches!(job.platform, Platform::Youtube | Platform::Tiktok)
        || job.member == 0
        || token.is_empty()
        || token.len() > 16384
        || !token
            .bytes()
            .all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\')
    {
        return Err(invalid());
    }
    Ok(job)
}

// Neither accidentally repeated credentials nor oversized data may reach the temporary databases.
fn snapshot(data: &Value, token: &str) -> CoreResult<String> {
    let text = serde_json::to_string(data).map_err(|_| invalid())?;
    if !data.is_object() || text.len() > MAX_SNAPSHOT_BYTES || text.contains(token) {
        return Err(invalid());
    }
    Ok(text)
}

impl Job {
    async fn restore(&self, profiles: &Profiles) -> CoreResult<Arc<StatsService>> {
        let (member, platform) = (self.member, self.platform);
        let nexus = snapshot(&self.nexus, &self.token)?;
        let data = snapshot(&self.library, &self.token)?;
        let id = self.library["externalId"].as_str().ok_or_else(invalid)?;
        profiles.import_nexus(member, nexus.as_bytes()).await?;
        let service = profiles.service(member).await?;
        let channel = RemoteChannel {
            external_id: id.to_owned(),
            name: String::new(),
            url: String::new(),
            followers: None,
        };
        service.attach_shared_channel(platform, &channel).await?;
        service
            .import_videos_sync(member, platform, data.as_bytes(), None)
            .await?;
        if let Some(tracking) = &self.tracking {
            let rules = snapshot(tracking, &self.token)?;
            let defaults = service.export_tracking_sync(member).await?;
            service
                .import_tracking_sync(member, rules.as_bytes(), Some(&defaults))
                .await?;
        }
        Ok(service)
    }
}

async fn collect(
    job: Job,
    dir: &Path,
    clock: Arc<dyn Clock>,
    reader: &dyn VideoPlatform,
) -> CoreResult<Vec<u8>> {
    let (member, platform, unlisted) = (job.member, job.platform, job.unlisted);
    if reader.platform() != platform || dir.read_dir().map_err(|_| invalid())?.next().is_some() {
        return Err(invalid());
    }
    let profiles = Profiles::open(dir, Arc::new(NexusClient::new(VERSION)?), clock)?;
    let service = job.restore(&profiles).await?;
    let access = Reading(member, reader, Secret::new(job.token));
    // read_channel checks the remote identity before fetching videos. Only its success can
    // publish a new authorization time. Every error discards the entire scratch database.
    service.read_channel(platform, &access, unlisted).await?;
    let output = service.export_videos_sync(member, platform).await?;
    let text = std::str::from_utf8(&output).map_err(|_| invalid())?;
    if text.contains(access.2.expose()) {
        return Err(invalid());
    }
    Ok(output)
}

struct Reading<'a>(u32, &'a dyn VideoPlatform, Secret);

#[async_trait]
impl Connections for Reading<'_> {
    fn kind(&self, _: Platform) -> AccessKind {
        AccessKind::Consent
    }
    fn reader(&self, _: Platform) -> &dyn VideoPlatform {
        self.1
    }
    async fn token(&self, member: u32, platform: Platform) -> CoreResult<Secret> {
        if self.0 != member || self.1.platform() != platform {
            return Err(CoreError::NotConnected);
        }
        Ok(self.2.clone())
    }
    async fn renew(&self, _: u32, _: Platform, _: &Secret) -> CoreResult<Secret> {
        Err(CoreError::NotConnected)
    }
    async fn forget(&self, _: u32, _: Platform) -> CoreResult<Option<Secret>> {
        Ok(None)
    }
    async fn withdraw(&self, _: Platform, _: Secret) {}
    async fn forget_client(&self, _: Platform) -> CoreResult<()> {
        Err(CoreError::NotConnected)
    }
}

// Accesses supplies the application's official readers only.
struct Disabled;
impl Browser for Disabled {
    fn open(&self, _: &str) -> CoreResult<()> {
        Err(CoreError::NotConnected)
    }
}
impl SecretStore for Disabled {
    fn read(&self, _: &str) -> CoreResult<Option<Secret>> {
        Err(CoreError::NotConnected)
    }
    fn write(&self, _: &str, _: &Secret) -> CoreResult<()> {
        Err(CoreError::NotConnected)
    }
    fn delete(&self, _: &str) -> CoreResult<()> {
        Err(CoreError::NotConnected)
    }
}

async fn run() -> CoreResult<Vec<u8>> {
    let job = input(io::stdin().lock())?;
    let dir = std::env::current_dir().map_err(|_| invalid())?;
    let disabled = Arc::new(Disabled);
    let clock = Arc::new(SystemClock);
    let clients = Accesses::new(VERSION, disabled.clone(), clock.clone(), disabled)?;
    let reader = clients.reader(job.platform);
    collect(job, &dir, clock, reader).await
}

fn finish(result: CoreResult<Vec<u8>>, mut out: impl Write) -> ExitCode {
    match result {
        Ok(data) if out.write_all(&data).is_ok() => ExitCode::SUCCESS,
        Err(CoreError::RateLimited { retry_after_secs }) => {
            let _ = writeln!(out, "{}", retry_after_secs.unwrap_or(120));
            ExitCode::from(75)
        }
        _ => ExitCode::FAILURE,
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    std::panic::set_hook(Box::new(|_| {}));
    finish(run().await, io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::{Date, Time};
    use jiff::{Timestamp, tz::TimeZone};
    use nexus_stats_core::domain::{VideoCounts, Visibility};
    use nexus_stats_core::platforms::{RemoteGain, RemoteVideo};
    use serde_json::json;

    struct Fixed;
    impl Clock for Fixed {
        fn now(&self) -> Timestamp {
            Timestamp::UNIX_EPOCH + jiff::SignedDuration::from_secs(172_800)
        }
        fn day_of(&self, t: Timestamp) -> Date {
            t.to_zoned_datetime(TimeZone::UTC).date()
        }
        fn time_of(&self, t: Timestamp) -> Time {
            t.to_zoned_datetime(TimeZone::UTC).time()
        }
        fn start_of(&self, _: Date) -> Timestamp {
            self.now()
        }
    }

    struct Fake(&'static str);
    #[async_trait]
    impl VideoPlatform for Fake {
        fn platform(&self) -> Platform {
            Platform::Youtube
        }
        async fn channel(&self, _: &Secret) -> CoreResult<RemoteChannel> {
            Ok(RemoteChannel {
                external_id: self.0.into(),
                name: "Test".into(),
                url: format!("https://www.youtube.com/channel/{}", self.0),
                followers: Some(12),
            })
        }
        async fn videos(&self, _: &Secret) -> CoreResult<Vec<RemoteVideo>> {
            assert_eq!(self.0, "mine");
            Ok(vec![RemoteVideo {
                external_id: "v".into(),
                title: "Video".into(),
                url: "https://www.youtube.com/watch?v=v".into(),
                description: String::new(),
                thumbnail_url: None,
                visibility: Visibility::Public,
                published_at: Timestamp::UNIX_EPOCH,
                counts: VideoCounts {
                    views: Some(42),
                    ..VideoCounts::default()
                },
            }])
        }
        async fn gains(
            &self,
            _: &Secret,
            _: &[String],
            _: Date,
            _: Date,
        ) -> CoreResult<Option<Vec<RemoteGain>>> {
            Ok(None)
        }
    }

    fn job() -> CoreResult<Job> {
        let data = json!({
            "member":7,"platform":"youtube","unlisted":false,"token":"temporary-fixture",
            "nexus":{"version":1,"account":{"memberId":7,"name":"Test","avatarUrl":"",
                "profileUrl":"https://www.nexusmods.com/profile/Test","publicModCount":0,
                "uniqueDownloads":0,"kudos":0,"profileViews":0},"monthlyComplete":false,
                "mods":[],"dailyStats":[],"accountStats":[],"endorsements":[],"monthlyDownloads":[],"activity":[]},
            "library":{"version":1,"member":7,"scope":"youtube","externalId":"mine","name":"Test",
                "url":"https://www.youtube.com/channel/mine","authorizedAt":42,"lastReadAt":43,
                "followers":[],"videos":[{"externalId":"v","url":"https://www.youtube.com/watch?v=v",
                "title":"Video","description":"","visibility":"public","publishedAt":0,"followed":true,
                "modUids":[],"stats":[{"day":"1970-01-02","views":1}],"gains":[],"activity":[]}]},
            "tracking":{"version":1,"member":7,"scope":"tracking","posts":[],"read":[],"fired":[],
                "rules":[[[null,"{\"type\":\"videoActivity\",\"counter\":\"views\"}"],true]]}
        });
        input(data.to_string().as_bytes())
    }

    #[tokio::test]
    async fn collects_alerts_without_returning_access() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let data = collect(job()?, folder.path(), Arc::new(Fixed), &Fake("mine")).await?;
        let snapshot: Value = serde_json::from_slice(&data)?;
        assert_eq!(snapshot["videos"][0]["stats"][1]["views"], 42);
        assert_eq!(snapshot["videos"][0]["activity"][0]["kind"]["value"], 42);
        assert!(!snapshot.to_string().contains("temporary-fixture"));
        Ok(())
    }

    #[tokio::test]
    async fn no_snapshot_on_failure() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let result = collect(job()?, folder.path(), Arc::new(Fixed), &Fake("other")).await;
        let mut output = Vec::new();
        assert!(matches!(result, Err(CoreError::NotConnected)));
        assert_eq!(finish(result, &mut output), ExitCode::FAILURE);
        let limit = CoreError::RateLimited {
            retry_after_secs: Some(30),
        };
        assert_eq!(finish(Err(limit), &mut output), ExitCode::from(75));
        assert_eq!(output, b"30\n");
        Ok(())
    }
}
