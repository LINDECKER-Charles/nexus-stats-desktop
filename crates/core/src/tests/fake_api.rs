use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use async_trait::async_trait;
use jiff::Timestamp;
use tokio::sync::Notify;

use super::support::{at, remote_mod};
use crate::domain::{Account, MonthPoint};
use crate::error::{CoreError, CoreResult};
use crate::nexus::{
    EndorsementBatch, EndorsementPage, MONTHS_PER_PAGE, MonthlyPage, NexusApi, RemoteEndorsement,
    RemoteMod, RemoteVideo,
};

/// Endorsements per page when reading the past.
pub const HISTORY_PAGE: usize = 3;

#[derive(Default)]
pub struct Remote {
    pub accounts: HashMap<u32, Account>,
    /// Refuses every search for an account.
    pub accounts_error: Option<fn() -> CoreError>,
    pub mods: Vec<RemoteMod>,
    /// Author of a mod, by uid. The others belong to every account.
    pub owners: HashMap<String, u32>,
    pub endorsements: HashMap<String, Vec<RemoteEndorsement>>,
    pub monthly: Vec<MonthPoint>,
    pub mods_error: Option<fn() -> CoreError>,
    /// Refuses the mods of one account only.
    pub mods_errors: HashMap<u32, fn() -> CoreError>,
    /// Accounts whose mods were requested, in order: one entry per synchronisation.
    pub mods_requests: Vec<u32>,
    pub monthly_error: Option<fn() -> CoreError>,
    /// Pages of months requested, in order.
    pub monthly_requests: Vec<u32>,
    /// Refuses every request for older endorsements.
    pub history_error: Option<fn() -> CoreError>,
    /// Refuses that many of the next requests that resume from a cursor.
    pub cursor_refusals: u32,
    pub endorser_errors: HashSet<String>,
    /// Mods whose endorsements were requested, in order.
    pub endorser_requests: Vec<String>,
    /// What Nexus Mods knows of a video, or how it refuses. `None` is a refusal too.
    pub video: Option<Result<RemoteVideo, fn() -> CoreError>>,
    /// Links of the videos that were looked up, in order.
    pub video_requests: Vec<String>,
}

impl Remote {
    pub fn add_mod(&mut self, uid: &str, downloads: u64) -> &mut RemoteMod {
        self.mods.push(remote_mod(uid, downloads));
        self.mods.last_mut().unwrap()
    }

    pub fn add_mod_of(&mut self, member_id: u32, uid: &str, downloads: u64) -> &mut RemoteMod {
        self.owners.insert(uid.to_owned(), member_id);
        self.add_mod(uid, downloads)
    }

    fn mods_of(&self, member_id: u32) -> Vec<RemoteMod> {
        let is_theirs = |uid: &str| self.owners.get(uid).is_none_or(|owner| *owner == member_id);
        let mods = self.mods.iter().filter(|item| is_theirs(&item.uid));
        mods.cloned().collect()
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
    /// Same, for looking up an account, reading older endorsements and describing a video.
    pub account_gate: Mutex<Option<Arc<Gate>>>,
    pub history_gate: Mutex<Option<Arc<Gate>>>,
    pub video_gate: Mutex<Option<Arc<Gate>>>,
}

#[derive(Default)]
pub struct Gate {
    pub entered: Notify,
    pub leave: Notify,
}

async fn pass(gate: &Mutex<Option<Arc<Gate>>>) {
    let gate = gate.lock().unwrap().clone();
    if let Some(gate) = gate {
        gate.entered.notify_one();
        gate.leave.notified().await;
    }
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
        if let Some(error) = remote.accounts_error {
            return Err(error());
        }
        let mut accounts = remote.accounts.values();
        Ok(accounts
            .find(|account| account.name.eq_ignore_ascii_case(name))
            .cloned())
    }

    async fn account_by_id(&self, member_id: u32) -> CoreResult<Option<Account>> {
        pass(&self.account_gate).await;
        let remote = self.remote();
        if let Some(error) = remote.accounts_error {
            return Err(error());
        }
        Ok(remote.accounts.get(&member_id).cloned())
    }

    async fn mods_of(&self, member_id: u32) -> CoreResult<Vec<RemoteMod>> {
        self.remote().mods_requests.push(member_id);
        pass(&self.gate).await;
        let remote = self.remote();
        let error = remote.mods_errors.get(&member_id).copied();
        match error.or(remote.mods_error) {
            Some(error) => Err(error()),
            None => Ok(remote.mods_of(member_id)),
        }
    }

    async fn monthly_downloads(&self, _member_id: u32, page: u32) -> CoreResult<MonthlyPage> {
        let mut remote = self.remote();
        remote.monthly_requests.push(page);
        if let Some(error) = remote.monthly_error {
            return Err(error());
        }
        let size = MONTHS_PER_PAGE as usize;
        let end = remote
            .monthly
            .len()
            .saturating_sub(size * (page as usize - 1));
        let start = end.saturating_sub(size);
        Ok(MonthlyPage {
            months: remote.monthly[start..end].to_vec(),
            has_older: start > 0,
        })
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
            history_cursor: None,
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
            history_cursor: None,
        })
    }

    /// Cursors are positions in the list.
    async fn endorsements_before(
        &self,
        mod_uid: &str,
        cursor: Option<&str>,
    ) -> CoreResult<EndorsementPage> {
        pass(&self.history_gate).await;
        if let Some(error) = self.remote().history_error {
            return Err(error());
        }
        let all = self.endorsers(mod_uid)?;
        self.refuse_cursor(cursor)?;
        let end = cursor.map_or(all.len(), |cursor| cursor.parse().unwrap());
        let start = end.saturating_sub(HISTORY_PAGE);
        Ok(EndorsementPage {
            items: all[start..end].to_vec(),
            oldest_at: all[start..end].first().map(|item| item.endorsed_at),
            older: (start > 0).then(|| start.to_string()),
        })
    }

    async fn external_video(&self, url: &str) -> CoreResult<RemoteVideo> {
        self.remote().video_requests.push(url.to_owned());
        pass(&self.video_gate).await;
        let remote = self.remote();
        match &remote.video {
            Some(Ok(video)) => Ok(video.clone()),
            Some(Err(error)) => Err(error()),
            None => Err(CoreError::NexusUnavailable("invalid video".to_owned())),
        }
    }
}

impl FakeNexusApi {
    fn refuse_cursor(&self, cursor: Option<&str>) -> CoreResult<()> {
        let mut remote = self.remote();
        if cursor.is_none() || remote.cursor_refusals == 0 {
            return Ok(());
        }
        remote.cursor_refusals -= 1;
        Err(CoreError::NexusUnavailable("invalid cursor".to_owned()))
    }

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
