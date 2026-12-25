use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use tempfile::TempDir;
use tokio::sync::Notify;

use crate::clock::{Clock, start_of_day};
use crate::domain::{Account, ActivityFilter, ActivityItem, MonthPoint};
use crate::error::{CoreError, CoreResult};
use crate::nexus::{EndorsementBatch, NexusApi, RemoteEndorsement, RemoteMod, profile_url};
use crate::service::StatsService;
use crate::sync::SyncOutcome;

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

#[derive(Default)]
pub struct Remote {
    pub accounts: HashMap<u32, Account>,
    pub mods: Vec<RemoteMod>,
    pub endorsements: HashMap<String, Vec<RemoteEndorsement>>,
    pub monthly: Vec<MonthPoint>,
    pub mods_error: Option<fn() -> CoreError>,
    pub monthly_error: Option<fn() -> CoreError>,
    pub endorser_errors: HashSet<String>,
    /// Mods whose endorsements were requested, in order.
    pub endorser_requests: Vec<String>,
}

impl Remote {
    pub fn add_mod(&mut self, uid: &str, downloads: u64) -> &mut RemoteMod {
        self.mods.push(remote_mod(uid, downloads));
        self.mods.last_mut().unwrap()
    }

    pub fn get(&mut self, uid: &str) -> &mut RemoteMod {
        self.mods.iter_mut().find(|item| item.uid == uid).unwrap()
    }

    /// Adds the endorsement to the list and to the counter.
    pub fn endorse(&mut self, uid: &str, member_id: u32, when: &str) {
        self.list_endorser(uid, member_id, when);
        self.get(uid).endorsements += 1;
    }

    pub fn list_endorser(&mut self, uid: &str, member_id: u32, when: &str) {
        self.endorsements
            .entry(uid.to_owned())
            .or_default()
            .push(RemoteEndorsement {
                member_id,
                member_name: format!("Member {member_id}"),
                member_avatar_url: None,
                endorsed_at: at(when),
            });
    }
}

/// Nexus Mods as the tests want it to be.
#[derive(Default)]
pub struct FakeNexusApi {
    remote: Mutex<Remote>,
    /// When set, listing mods signals `entered` then waits for `leave`.
    pub gate: Mutex<Option<Arc<Gate>>>,
}

#[derive(Default)]
pub struct Gate {
    pub entered: Notify,
    pub leave: Notify,
}

impl FakeNexusApi {
    pub fn remote(&self) -> MutexGuard<'_, Remote> {
        self.remote.lock().unwrap()
    }
}

#[async_trait]
impl NexusApi for FakeNexusApi {
    async fn account_by_name(&self, name: &str) -> CoreResult<Option<Account>> {
        let remote = self.remote();
        let mut accounts = remote.accounts.values();
        Ok(accounts
            .find(|account| account.name.eq_ignore_ascii_case(name))
            .cloned())
    }

    async fn account_by_id(&self, member_id: u32) -> CoreResult<Option<Account>> {
        Ok(self.remote().accounts.get(&member_id).cloned())
    }

    async fn mods_of(&self, _member_id: u32) -> CoreResult<Vec<RemoteMod>> {
        let gate = self.gate.lock().unwrap().clone();
        if let Some(gate) = gate {
            gate.entered.notify_one();
            gate.leave.notified().await;
        }
        let remote = self.remote();
        remote
            .mods_error
            .map_or_else(|| Ok(remote.mods.clone()), |error| Err(error()))
    }

    async fn monthly_downloads(&self, _member_id: u32) -> CoreResult<Vec<MonthPoint>> {
        let remote = self.remote();
        remote
            .monthly_error
            .map_or_else(|| Ok(remote.monthly.clone()), |error| Err(error()))
    }

    async fn latest_endorsements(
        &self,
        mod_uid: &str,
        since: Timestamp,
    ) -> CoreResult<EndorsementBatch> {
        let all = self.endorsers(mod_uid)?;
        Ok(EndorsementBatch {
            cursor: all.last().map(|item| item.endorsed_at.to_string()),
            truncated: all.iter().any(|item| item.endorsed_at < since),
            items: all
                .into_iter()
                .filter(|item| item.endorsed_at >= since)
                .collect(),
        })
    }

    async fn endorsements_after(
        &self,
        mod_uid: &str,
        cursor: &str,
    ) -> CoreResult<EndorsementBatch> {
        let after = at(cursor);
        let items: Vec<_> = self
            .endorsers(mod_uid)?
            .into_iter()
            .filter(|item| item.endorsed_at > after)
            .collect();
        Ok(EndorsementBatch {
            cursor: items.last().map(|item| item.endorsed_at.to_string()),
            items,
            truncated: false,
        })
    }
}

impl FakeNexusApi {
    fn endorsers(&self, mod_uid: &str) -> CoreResult<Vec<RemoteEndorsement>> {
        let mut remote = self.remote();
        remote.endorser_requests.push(mod_uid.to_owned());
        if remote.endorser_errors.contains(mod_uid) {
            return Err(CoreError::NexusUnavailable("HTTP 502".to_owned()));
        }
        Ok(remote
            .endorsements
            .get(mod_uid)
            .cloned()
            .unwrap_or_default())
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
    _directory: TempDir,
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
        let clock = Arc::new(FixedClock {
            now: Mutex::new(at(now)),
            zone: TimeZone::posix(zone).unwrap(),
        });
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
            _directory: directory,
        }
    }

    /// Tracks an account owning mod `a`, and runs the first synchronisation.
    pub async fn tracking(now: &str, downloads: u64) -> Self {
        let world = Self::new(now);
        world.api.remote().add_mod("a", downloads);
        world.track_and_sync().await;
        world
    }

    pub async fn track_and_sync(&self) {
        self.service.track_account(AUTHOR).await.unwrap();
        self.service.sync().await.unwrap();
    }

    pub async fn sync_at(&self, now: &str) -> SyncOutcome {
        self.clock.set(now);
        self.service.sync().await.unwrap()
    }

    pub async fn feed(&self, filter: ActivityFilter) -> Vec<ActivityItem> {
        self.service.activity(filter, None).await.unwrap().items
    }
}
