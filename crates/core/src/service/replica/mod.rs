//! The wire format deliberately has no slot for client state, opaque API cursors or third-party data.
mod merge;
mod read;
mod validate;

use serde::{Deserialize, Serialize};

use super::StatsService;
use crate::domain::{Account, NexusStatus};
use crate::error::{CoreError, CoreResult};

/// Applies to the uncompressed JSON of one member.
pub const MAX_SNAPSHOT_BYTES: usize = 32 * 1024 * 1024;
const VERSION: u8 = 1;

impl StatsService {
    pub(crate) async fn export_nexus(&self, member_id: u32) -> CoreResult<Vec<u8>> {
        self.db
            .read(move |conn| {
                let tx = conn.unchecked_transaction()?;
                let snapshot = read::snapshot(&tx)?;
                tx.commit()?;
                snapshot.check(member_id)?;
                let bytes = serde_json::to_vec(&snapshot).map_err(|_| invalid())?;
                require(bytes.len() <= MAX_SNAPSHOT_BYTES)?;
                Ok(bytes)
            })
            .await
    }

    pub(crate) async fn merge_nexus(&self, snapshot: Snapshot) -> CoreResult<Account> {
        // A collection already in flight must finish before looking at the local timestamps.
        let _sync = self.sync_lock.lock().await;
        let _history = self.backfill_lock.lock().await;
        self.db.write(move |tx| merge::apply(tx, &snapshot)).await
    }
}

fn invalid() -> CoreError {
    CoreError::InvalidInput("invalid or oversized Nexus snapshot".to_owned())
}

fn require(condition: bool) -> CoreResult<()> {
    if condition { Ok(()) } else { Err(invalid()) }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Snapshot {
    #[serde(skip)]
    pub(crate) has_receipts: bool,
    version: u8,
    #[serde(with = "PublicAccount")]
    pub(crate) account: Account,
    first_sync_at: Option<i64>,
    pub(crate) last_sync_at: Option<i64>,
    monthly_complete: bool,
    mods: Vec<Mod>,
    daily_stats: Vec<Daily>,
    account_stats: Vec<Reading>,
    endorsements: Vec<Endorsement>,
    monthly_downloads: Vec<MonthlyTotal>,
    activity: Vec<Event>,
}

impl Snapshot {
    pub(crate) async fn decode(member_id: u32, json: &[u8]) -> CoreResult<Self> {
        require(json.len() <= MAX_SNAPSHOT_BYTES)?;
        let bytes = json.to_vec();
        crate::profiles::files::blocking(move || {
            let snapshot: Self = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
            snapshot.check(member_id)?;
            Ok(snapshot)
        })
        .await
    }
}

// Freeze the public fields independently of the local account format.
#[derive(Serialize, Deserialize)]
#[serde(remote = "Account", deny_unknown_fields, rename_all = "camelCase")]
struct PublicAccount {
    member_id: u32,
    name: String,
    avatar_url: String,
    profile_url: String,
    public_mod_count: u32,
    unique_downloads: u64,
    kudos: u32,
    profile_views: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    nexus_status: Option<NexusStatus>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Mod {
    uid: String,
    name: String,
    game_name: String,
    url: String,
    thumbnail_url: Option<String>,
    category: Option<String>,
    version: String,
    adult_content: bool,
    created_at: i64,
    updated_at: i64,
    downloads: u64,
    endorsements: u32,
    archived_on: Option<String>,
    endorsements_synced_count: Option<u32>,
    endorsements_covered_from: Option<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Daily {
    mod_uid: String,
    day: String,
    baseline_day: Option<String>,
    downloads_open: i64,
    downloads_close: u64,
    endorsements_close: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Reading {
    day: String,
    unique_downloads: u64,
    kudos: u32,
    profile_views: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Endorsement {
    mod_uid: String,
    member_id: u32,
    member_name: String,
    member_avatar_url: Option<String>,
    endorsed_at: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct MonthlyTotal {
    year: i32,
    month: u32,
    downloads: u64,
    unique_downloads: u64,
}

#[derive(Serialize, Deserialize, Hash, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Event {
    mod_uid: String,
    occurred_at: i64,
    kind: News,
}

#[derive(Serialize, Deserialize, Hash, Eq, PartialEq)]
#[serde(
    tag = "type",
    deny_unknown_fields,
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum News {
    ModPublished {},
    ModUpdated {
        version: String,
    },
    Endorsement {
        member_name: String,
        member_avatar_url: Option<String>,
        member_profile_url: String,
    },
}
