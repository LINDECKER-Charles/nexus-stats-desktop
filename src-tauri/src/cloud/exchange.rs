use std::collections::BTreeSet;

use nexus_stats_core::SyncCoordinator;
use nexus_stats_core::error::CoreError;
use sha2::{Digest, Sha256};
use tauri::Emitter;

use super::api::{self, Api, Failure, Profile, Pulse, Result};
use super::{Cloud, Link, Role};

pub(super) fn digest(data: &[u8]) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(64);
    for byte in Sha256::digest(data) {
        let _ = write!(result, "{byte:02x}");
    }
    result
}

impl Cloud {
    pub(super) async fn exchange(
        &self,
        coordinator: &SyncCoordinator,
        link: &mut Link,
    ) -> Result<Role> {
        let client = api::client()?;
        let token = link.token.clone();
        let api = Api {
            client: &client,
            token: &token,
        };
        let minutes = self.profiles.settings().sync_interval_minutes;
        let pulse = api.pulse(link, minutes).await?;
        if minutes != pulse.minutes {
            let mut settings = self.profiles.settings();
            if settings.sync_interval_minutes == minutes {
                settings.sync_interval_minutes = pulse.minutes;
                self.profiles.update_settings(settings).await?;
                coordinator.reschedule();
                self.videos.reschedule();
                let _ = self.app.emit("cloud-changed", ());
            }
        }
        link.minutes = Some(pulse.minutes);
        self.reconcile(coordinator, &api, link, &pulse).await?;
        Ok(pulse.role)
    }

    async fn reconcile(
        &self,
        coordinator: &SyncCoordinator,
        api: &Api<'_>,
        link: &mut Link,
        pulse: &Pulse,
    ) -> Result<()> {
        let remote: BTreeSet<_> = pulse.profiles.iter().map(|p| p.member).collect();
        let local: BTreeSet<_> = self.profiles.members().into_iter().collect();
        let mut due = None;
        for profile in &pulse.profiles {
            let id = profile.member;
            let here = local.contains(&id);
            if link.known.contains(&id) && !here {
                api.remove(profile).await?;
                link.known.remove(&id);
                continue;
            }
            if self.merge(coordinator, api, profile, here).await? && profile.due && due.is_none() {
                due = Some(profile);
            }
            link.known.insert(id);
            link.paused.remove(&id);
        }
        link.retire(&remote, &local);
        for id in local.difference(&remote) {
            if !link.paused.contains(id) {
                api.put(*id, 0, 0, self.profiles.export_nexus(*id).await?)
                    .await?;
                link.known.insert(*id);
            }
        }
        if let Some(profile) = due {
            self.collect(coordinator, api, profile, pulse.epoch).await?;
        }
        Ok(())
    }

    // Optimistic revisions ensure an offline laptop can contribute its own older history
    // without replacing newer observations that another device has already submitted.
    async fn merge(
        &self,
        coordinator: &SyncCoordinator,
        api: &Api<'_>,
        profile: &Profile,
        here: bool,
    ) -> Result<bool> {
        let id = profile.member;
        if here && digest(&self.profiles.export_nexus(id).await?) == profile.digest {
            return Ok(true);
        }
        let bytes = api.get(profile).await?;
        if digest(&bytes) != profile.digest {
            return Err(Failure::Offline);
        }
        if here && !self.profiles.members().contains(&id) {
            return Err(Failure::Race);
        }
        let active = self
            .profiles
            .list()
            .into_iter()
            .find(|p| p.active)
            .map(|p| p.account.member_id);
        self.profiles
            .import_with_receipts(id, &bytes, profile.receipts)
            .await?;
        if !here && let Some(previous) = active {
            self.profiles.activate(previous).await?;
        }
        coordinator.refresh_member(id).await?;
        let _ = self.app.emit("cloud-changed", ());
        let merged = self.profiles.export_nexus(id).await?;
        if digest(&merged) != profile.digest {
            api.put(id, profile.revision, 0, merged).await?;
            return Ok(false);
        }
        Ok(true)
    }

    async fn collect(
        &self,
        coordinator: &SyncCoordinator,
        api: &Api<'_>,
        profile: &Profile,
        epoch: u64,
    ) -> Result<()> {
        let id = profile.member;
        let job = api.claim(profile, epoch).await?;
        match coordinator.sync_member_due(id).await {
            Ok(true) => {
                let snapshot = self.profiles.export_nexus(id).await?;
                api.put(id, profile.revision, job, snapshot).await?;
                coordinator.complete_history().await;
            }
            Err(CoreError::RateLimited { retry_after_secs }) => {
                api.failed(id, job, retry_after_secs.unwrap_or(120)).await?;
            }
            _ => api.failed(id, job, 120).await?,
        }
        Ok(())
    }
}

impl Link {
    // Removing a member on the other PC stops replication. Never erase the local
    // database, its alerts or its OAuth links remotely.
    fn retire(&mut self, remote: &BTreeSet<u32>, local: &BTreeSet<u32>) {
        self.paused.extend(self.known.difference(remote));
        self.known.retain(|id| remote.contains(id));
        self.paused.retain(|id| local.contains(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removed_elsewhere_stays_local_until_followed_again() {
        let mut link = Link {
            known: BTreeSet::from([1, 2]),
            ..Link::default()
        };
        link.retire(&BTreeSet::from([2]), &BTreeSet::from([1, 2, 3]));
        assert_eq!(link.known, BTreeSet::from([2]));
        assert_eq!(link.paused, BTreeSet::from([1]));
        link.retire(&BTreeSet::from([2]), &BTreeSet::from([2, 3]));
        assert!(link.paused.is_empty());
    }
}
