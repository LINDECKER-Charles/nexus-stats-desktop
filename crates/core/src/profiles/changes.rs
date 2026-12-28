//! Adding, showing and removing profiles. The list in the database of the application always
//! changes first: files only follow, and what an interruption leaves behind is marked there.

use rusqlite::Connection;

use super::adoption;
use super::files::{self, DataFiles};
use super::{Followed, MAX_PROFILES, Profiles};
use crate::domain::Account;
use crate::error::{CoreError, CoreResult};
use crate::service::StatsService;
use crate::service::replica::Snapshot;
use crate::storage::profiles;

impl Profiles {
    /// Follows an account and shows it. One that is already followed is only shown. Statistics stay
    /// empty until its first synchronisation.
    pub async fn add(&self, member_id: u32) -> CoreResult<()> {
        if self.roster.find(member_id).is_some() {
            return self.activate(member_id).await;
        }
        self.require_room()?;
        // Before the lock: showing or removing a profile must not wait for the network.
        let account = self
            .api
            .account_by_id(member_id)
            .await?
            .ok_or_else(|| CoreError::AccountNotFound(member_id.to_string()))?;
        let _change = self.changes.lock().await;
        // Added meanwhile.
        if self.roster.find(member_id).is_some() {
            return self.show(member_id).await;
        }
        self.require_room()?;
        self.follow(account, None).await
    }

    /// Exports only public Nexus observations and events of the requested member.
    pub async fn export_nexus(&self, member_id: u32) -> CoreResult<Vec<u8>> {
        self.service(member_id).await?.export_nexus(member_id).await
    }

    /// Merges a profile offline. The caller supplies the expected identity independently of the JSON.
    pub async fn import_nexus(&self, member_id: u32, json: &[u8]) -> CoreResult<()> {
        self.import_with_receipts(member_id, json, false).await
    }

    /// The matching private snapshot is the source of read flags when available.
    pub async fn import_with_receipts(
        &self,
        member_id: u32,
        json: &[u8],
        has_receipts: bool,
    ) -> CoreResult<()> {
        let mut snapshot = Snapshot::decode(member_id, json).await?;
        snapshot.has_receipts = has_receipts;
        if snapshot
            .last_sync_at
            .is_some_and(|t| t > self.clock.now().as_second() + 86_400)
        {
            return Err(CoreError::InvalidInput(
                "Nexus observation is in the future".to_owned(),
            ));
        }
        let _change = self.changes.lock().await;
        if self.roster.find(member_id).is_none() {
            self.require_room()?;
            return self.follow(snapshot.account.clone(), Some(snapshot)).await;
        }
        let service = self.service(member_id).await?;
        service.merge_nexus(snapshot).await?;
        self.remember(&service).await
    }

    fn require_room(&self) -> CoreResult<()> {
        if self.list().len() >= MAX_PROFILES {
            return Err(CoreError::TooManyProfiles(MAX_PROFILES));
        }
        Ok(())
    }

    /// Shows a profile.
    pub async fn activate(&self, member_id: u32) -> CoreResult<()> {
        let _change = self.changes.lock().await;
        self.show(member_id).await
    }

    /// Stops following an account and erases everything recorded about it. Another profile is shown
    /// when it was the active one.
    pub async fn remove(&self, member_id: u32) -> CoreResult<()> {
        let _change = self.changes.lock().await;
        self.roster.find(member_id).ok_or(CoreError::NotTracking)?;
        // First, as nothing on the list would tell that this one has to go.
        self.erase_former(member_id).await?;
        // From here on it never comes back, whatever happens to its files.
        let remaining = self
            .app
            .write(move |tx| {
                profiles::remove(tx, member_id)?;
                profiles::list(tx)
            })
            .await?;
        let active = remaining.iter().find(|profile| profile.active);
        self.roster
            .activate(active.map(|profile| profile.account.member_id));
        self.release(member_id).await;
        self.erase(member_id).await;
        Ok(())
    }

    async fn show(&self, member_id: u32) -> CoreResult<()> {
        self.app
            .write(move |tx| profiles::activate(tx, member_id))
            .await?;
        self.roster.activate(Some(member_id));
        Ok(())
    }

    /// Takes a profile off the list and closes its database, even if it was just being opened.
    async fn release(&self, member_id: u32) {
        let _opening = self.opening.lock().await;
        let service = self.roster.find(member_id).and_then(|it| it.service);
        self.roster.remove(member_id);
        if let Some(service) = service {
            service.close().await;
        }
    }

    /// Creates the database of a profile and puts it on the list. A file that is already there, and
    /// that nobody asked to erase, holds a history that cannot be downloaded again: it is resumed.
    async fn follow(&self, account: Account, snapshot: Option<Snapshot>) -> CoreResult<()> {
        let member_id = account.member_id;
        let must_be_erased = self.is_to_be_erased(member_id).await?;
        let is_resumed = !must_be_erased && self.files.profile(member_id).exists();
        if must_be_erased && let Err(error) = self.delete_files(member_id).await {
            log::warn!("the files of a removed profile are still in use: {error}");
        }
        if !is_resumed {
            // Lifted once the profile is on the list: an interruption leaves nothing behind.
            self.app
                .write(move |tx| profiles::require_erasure(tx, member_id))
                .await?;
        }
        let started = self.start(account, must_be_erased, snapshot).await;
        if started.is_err() && !is_resumed {
            self.erase(member_id).await;
        }
        started
    }

    async fn start(
        &self,
        account: Account,
        must_be_erased: bool,
        snapshot: Option<Snapshot>,
    ) -> CoreResult<()> {
        let service = self.open_service(account.clone(), true).await?;
        let show = snapshot.is_none() || self.list().is_empty();
        let account = match self
            .enlist(&service, account, must_be_erased, snapshot, show)
            .await
        {
            Ok(stored) => stored,
            Err(error) => {
                service.close().await;
                return Err(error);
            }
        };
        let member_id = account.member_id;
        self.roster.push(Followed {
            account,
            active: false,
            service: Some(service),
        });
        if show {
            self.roster.activate(Some(member_id));
        }
        Ok(())
    }

    async fn enlist(
        &self,
        service: &StatsService,
        account: Account,
        must_be_erased: bool,
        snapshot: Option<Snapshot>,
        show: bool,
    ) -> CoreResult<Account> {
        if must_be_erased {
            // The file may have resisted: what it holds belongs to a profile that was removed.
            service.untrack_account().await?;
        }
        let stored = if let Some(snapshot) = snapshot {
            if must_be_erased {
                service.track(account).await?;
            }
            service.merge_nexus(snapshot).await?
        } else {
            service.track(account.clone()).await?;
            account
        };
        self.app
            .write(move |tx| {
                if show {
                    profiles::insert(tx, &stored)?;
                } else {
                    profiles::register(tx, &stored)?;
                }
                Ok(stored)
            })
            .await
    }

    async fn is_to_be_erased(&self, member_id: u32) -> CoreResult<bool> {
        let pending = self.app.read(profiles::erasures).await?;
        Ok(pending.contains(&member_id))
    }

    /// Files that resist are left for the next start.
    async fn erase(&self, member_id: u32) {
        let erased = async {
            self.delete_files(member_id).await?;
            self.app
                .write(move |tx| profiles::forget_erasure(tx, member_id))
                .await
        };
        if let Err(error) = erased.await {
            log::warn!("some files of a removed profile are left for the next start: {error}");
        }
    }

    async fn erase_former(&self, member_id: u32) -> CoreResult<()> {
        let files = self.files.clone();
        files::blocking(move || adoption::erase_former_of(&files, member_id)).await
    }

    async fn delete_files(&self, member_id: u32) -> CoreResult<()> {
        let database = self.files.profile(member_id);
        files::blocking(move || files::erase(&database)).await
    }
}

/// Deletes what an earlier run could not.
pub fn finish_erasures(app: &Connection, files: &DataFiles) -> CoreResult<()> {
    for member_id in profiles::erasures(app)? {
        match files::erase(&files.profile(member_id)) {
            Ok(()) => profiles::forget_erasure(app, member_id)?,
            Err(error) => {
                log::warn!("some files of a removed profile are still in use: {error}");
            }
        }
    }
    Ok(())
}
