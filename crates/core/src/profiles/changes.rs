//! Adding, showing and removing profiles. The list in the database of the application always
//! changes first: files only follow, and what an interruption leaves behind is marked there.

use std::sync::Arc;

use rusqlite::Connection;

use super::adoption;
use super::files::{self, DataFiles};
use super::{Followed, MAX_PROFILES, Profiles};
use crate::domain::Account;
use crate::error::{CoreError, CoreResult};
use crate::service::StatsService;
use crate::storage::profiles;

impl Profiles {
    /// Follows an account and shows it. One that is already followed is only shown. Statistics stay
    /// empty until its first synchronisation.
    pub async fn add(&self, member_id: u32) -> CoreResult<Account> {
        let _change = self.changes.lock().await;
        if let Some(known) = self.roster.find(member_id) {
            self.show(member_id).await?;
            return Ok(known.account);
        }
        if self.list().len() >= MAX_PROFILES {
            return Err(CoreError::TooManyProfiles(MAX_PROFILES));
        }
        // Lifted once the profile is on the list: an interruption leaves nothing behind.
        self.app
            .write(move |tx| profiles::require_erasure(tx, member_id))
            .await?;
        match self.start(member_id).await {
            Ok((account, service)) => {
                self.roster
                    .push(Followed::new(account.clone(), false, Ok(service)));
                self.roster.activate(Some(member_id));
                Ok(account)
            }
            Err(error) => {
                self.erase(member_id).await;
                Err(error)
            }
        }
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
        let removed = self.roster.find(member_id).ok_or(CoreError::NotTracking)?;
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
        self.roster.remove(member_id);
        if let Ok(service) = removed.service() {
            service.close().await;
        }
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

    /// Creates the database of a profile and puts it on the list.
    async fn start(&self, member_id: u32) -> CoreResult<(Account, Arc<StatsService>)> {
        if let Err(error) = self.delete_files(member_id).await {
            log::warn!("the files of a removed profile are still in use: {error}");
        }
        let service = self.open_service(member_id)?;
        match self.follow(&service, member_id).await {
            Ok(account) => Ok((account, service)),
            Err(error) => {
                service.close().await;
                Err(error)
            }
        }
    }

    async fn follow(&self, service: &StatsService, member_id: u32) -> CoreResult<Account> {
        // What resisted the deletion belongs to a profile that was removed.
        service.untrack_account().await?;
        let account = service.track_account(member_id).await?;
        let stored = account.clone();
        self.app
            .write(move |tx| profiles::insert(tx, &stored))
            .await?;
        Ok(account)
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
        on_files(move || adoption::erase_former_of(&files, member_id)).await
    }

    async fn delete_files(&self, member_id: u32) -> CoreResult<()> {
        let database = self.files.profile(member_id);
        on_files(move || files::erase(&database)).await
    }
}

async fn on_files(work: impl FnOnce() -> CoreResult<()> + Send + 'static) -> CoreResult<()> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| CoreError::Internal(format!("file task failed: {error}")))?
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
