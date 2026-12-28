use std::collections::BTreeSet;

use super::{Broker, CoreError, CoreResult, Directory, Platform, Secret, Sharing};
use crate::videos::VideoRunner;
use nexus_stats_core::Profiles;
use nexus_stats_core::platforms::{Accesses, Connections};

impl Broker {
    pub async fn synchronize(
        &self,
        token: &str,
        members: &BTreeSet<u32>,
        profiles: &Profiles,
        accesses: &Accesses,
        videos: &VideoRunner,
    ) -> bool {
        let device = Secret::new(token.to_owned());
        self.session().device = Some(device.clone());
        let Ok(directory) = self.reload(&device).await else {
            self.session().sharing = Sharing::Error;
            return false;
        };
        let mut sharing = Sharing::Local;
        let mut changed = false;
        if directory.enabled {
            sharing = Sharing::Shared;
            for &member in members {
                let mut attached = false;
                for platform in [Platform::Youtube, Platform::Tiktok] {
                    match self
                        .reconcile(&directory, profiles, accesses, member, platform)
                        .await
                    {
                        Ok(true) => attached = true,
                        Ok(false) => {}
                        Err(_) => sharing = Sharing::Error,
                    }
                }
                if attached {
                    changed = true;
                    videos.start(member);
                }
            }
        }
        let mut session = self.session();
        session.sharing = sharing;
        session.ready = true;
        changed
    }

    async fn reconcile(
        &self,
        directory: &Directory,
        profiles: &Profiles,
        accesses: &Accesses,
        member: u32,
        platform: Platform,
    ) -> CoreResult<bool> {
        let service = profiles.service(member).await?;
        let local = match service.channel_identity(platform).await {
            Ok(id) => Some(id),
            Err(CoreError::NotConnected) => None,
            Err(error) => return Err(error),
        };
        let Some(grant) = directory.grant(member, platform) else {
            if let Some(id) = local
                && !accesses.migrate(member, platform, &id).await?
            {
                return Err(CoreError::NotConnected);
            }
            return Ok(false);
        };
        if grant.removed {
            return Ok(false);
        }
        if let Some(id) = local {
            if id != grant.external_id {
                self.session().blocked.insert((member, platform));
                return Err(CoreError::ConnectionInterrupted);
            }
            if self.session().blocked.contains(&(member, platform)) {
                accesses.migrate(member, platform, &id).await?;
                self.session().blocked.remove(&(member, platform));
            }
            return Ok(false);
        }
        self.session().blocked.remove(&(member, platform));
        let token = accesses.token(member, platform).await?;
        let channel = accesses.reader(platform).channel(&token).await?;
        if channel.external_id != grant.external_id {
            return Err(CoreError::ConnectionInterrupted);
        }
        service.attach_shared_channel(platform, &channel).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud::social::{Grant, SocialBroker};

    #[test]
    fn consent_is_scoped_and_can_be_cleared() {
        let broker = Broker::default();
        assert!(broker.client_id(Platform::Youtube).is_none());
        let mut session = broker.session();
        session.directory.enabled = true;
        session
            .directory
            .clients
            .insert(Platform::Youtube, "example".into());
        session.directory.grants.push(Grant {
            member: 7,
            platform: Platform::Youtube,
            external_id: "test".into(),
            removed: false,
        });
        drop(session);
        assert!(broker.client_id(Platform::Youtube).is_some());
        assert!(matches!(broker.managed(7, Platform::Youtube), Ok(true)));
        assert!(matches!(broker.managed(8, Platform::Youtube), Ok(false)));
        assert!(matches!(broker.managed(7, Platform::Tiktok), Ok(false)));
        broker.session().blocked.insert((7, Platform::Youtube));
        assert!(broker.managed(7, Platform::Youtube).is_err());
        broker.clear();
        assert!(broker.client_id(Platform::Youtube).is_none());
        assert!(!broker.ready());
        broker.await_status();
        assert!(matches!(
            broker.managed(1, Platform::Tiktok),
            Err(CoreError::PlatformUnavailable(_))
        ));
    }

    #[test]
    fn removed_grants_never_fall_back_to_local_refresh() {
        let broker = Broker::default();
        broker.session().directory.grants.push(Grant {
            member: 1,
            platform: Platform::Tiktok,
            external_id: String::new(),
            removed: true,
        });
        assert!(broker.managed(1, Platform::Tiktok).is_err());
    }
}
