use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use rusqlite::Connection;
use tempfile::TempDir;

use crate::clock::{Clock, start_of_day};
use crate::domain::{Account, ActivityFilter, ActivityItem, DailySummary, Settings};
use crate::error::CoreResult;
use crate::nexus::{RemoteMod, profile_url};
use crate::service::StatsService;
use crate::sync::SyncOutcome;

pub use super::fake_api::{FakeNexusApi, Gate};

pub const AUTHOR: u32 = 101;
pub const OTHER_AUTHOR: u32 = 202;

pub fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

pub fn day(text: &str) -> Date {
    text.parse().unwrap()
}

/// Clock that only moves when told to.
pub struct FixedClock {
    now: Mutex<Timestamp>,
    zone: TimeZone,
}

impl FixedClock {
    /// `zone` is a POSIX time zone, daylight saving rules included.
    pub fn new(now: &str, zone: &str) -> Self {
        Self {
            now: Mutex::new(at(now)),
            zone: TimeZone::posix(zone).unwrap(),
        }
    }

    pub fn set(&self, now: &str) {
        *self.now.lock().unwrap() = at(now);
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        *self.now.lock().unwrap()
    }

    fn day_of(&self, instant: Timestamp) -> Date {
        instant.to_zoned_datetime(self.zone.clone()).date()
    }

    fn time_of(&self, instant: Timestamp) -> Time {
        instant.to_zoned_datetime(self.zone.clone()).time()
    }

    fn start_of(&self, day: Date) -> Timestamp {
        start_of_day(self.zone.clone(), day)
    }
}

pub fn account(member_id: u32, name: &str) -> Account {
    Account {
        member_id,
        name: name.to_owned(),
        avatar_url: String::new(),
        profile_url: profile_url(name),
        public_mod_count: 1,
        unique_downloads: 7,
        kudos: 0,
        profile_views: 0,
        nexus_status: None,
    }
}

pub fn remote_mod(uid: &str, downloads: u64) -> RemoteMod {
    RemoteMod {
        uid: uid.to_owned(),
        mod_id: 1,
        name: format!("Mod {uid}"),
        game_name: "Some Game".to_owned(),
        game_domain: "somegame".to_owned(),
        category: None,
        version: "1.0".to_owned(),
        thumbnail_url: None,
        adult_content: false,
        created_at: at("2025-01-01T00:00:00Z"),
        updated_at: at("2025-01-01T00:00:00Z"),
        downloads,
        endorsements: 0,
    }
}

pub struct World {
    pub service: Arc<StatsService>,
    pub api: Arc<FakeNexusApi>,
    pub clock: Arc<FixedClock>,
    directory: TempDir,
}

impl World {
    /// UTC everywhere, at the given instant, with no account tracked.
    pub fn new(now: &str) -> Self {
        Self::in_zone(now, "UTC0")
    }

    /// `zone` is a POSIX time zone, daylight saving rules included.
    pub fn in_zone(now: &str, zone: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let api = Arc::new(FakeNexusApi::default());
        api.remote().accounts = HashMap::from([
            (AUTHOR, account(AUTHOR, "Some Author")),
            (OTHER_AUTHOR, account(OTHER_AUTHOR, "Other Author")),
        ]);
        let clock = Arc::new(FixedClock::new(now, zone));
        let service = StatsService::open(
            &directory.path().join("test.db"),
            api.clone(),
            clock.clone(),
        )
        .unwrap();
        Self {
            service: Arc::new(service),
            api,
            clock,
            directory,
        }
    }

    /// Rows of a table, those that no query shows included.
    pub fn rows(&self, table: &str) -> i64 {
        let count = format!("SELECT COUNT(*) FROM {table}");
        let conn = self.open_database();
        conn.query_row(&count, [], |row| row.get(0)).unwrap()
    }

    /// Beside the one of the service.
    pub fn open_database(&self) -> Connection {
        Connection::open(self.directory.path().join("test.db")).unwrap()
    }

    /// Whether the text can be read in the files, the log of the database included.
    pub fn files_contain(&self, text: &str) -> bool {
        let files = std::fs::read_dir(self.directory.path()).unwrap();
        files.map(|file| file.unwrap().path()).any(|path| {
            let bytes = std::fs::read(path).unwrap();
            bytes
                .windows(text.len())
                .any(|part| part == text.as_bytes())
        })
    }

    /// Tracks an account owning mod `a`, and runs the first synchronisation.
    pub async fn tracking(now: &str, downloads: u64) -> Self {
        let world = Self::new(now);
        world.api.remote().add_mod("a", downloads);
        world.track_and_sync().await;
        world
    }

    /// Follows an account that Nexus Mods knows.
    pub async fn track(&self, member_id: u32) {
        let known = self.api.remote().accounts[&member_id].clone();
        self.service.track(known).await.unwrap();
    }

    pub async fn track_and_sync(&self) {
        self.track(AUTHOR).await;
        self.service.sync().await.unwrap();
    }

    pub async fn sync_at(&self, now: &str) -> SyncOutcome {
        self.clock.set(now);
        self.service.sync().await.unwrap()
    }

    /// With the default settings.
    pub async fn take_due_digest(&self) -> CoreResult<Option<DailySummary>> {
        self.service.take_due_digest(&Settings::default()).await
    }

    pub async fn feed(&self, filter: ActivityFilter) -> Vec<ActivityItem> {
        self.service.activity(filter, None).await.unwrap().items
    }
}
