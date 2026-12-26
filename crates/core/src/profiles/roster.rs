use std::sync::{Arc, PoisonError, RwLock};

use crate::domain::Account;
use crate::service::StatsService;

#[derive(Clone)]
pub struct Followed {
    /// Identity last seen: known even when the database cannot be read.
    pub account: Account,
    /// Whether it is the one on screen.
    pub active: bool,
    /// `None` until it is needed, and as long as its database cannot be opened.
    pub(super) service: Option<Arc<StatsService>>,
}

/// Copy in memory of the list of profiles, with their open databases.
#[derive(Default)]
pub struct Roster(RwLock<Vec<Followed>>);

impl Roster {
    /// In the order they were added.
    pub fn list(&self) -> Vec<Followed> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn find(&self, member_id: u32) -> Option<Followed> {
        self.list()
            .into_iter()
            .find(|profile| profile.account.member_id == member_id)
    }

    pub fn push(&self, profile: Followed) {
        self.change(|list| list.push(profile));
    }

    pub fn remove(&self, member_id: u32) {
        self.change(|list| list.retain(|profile| profile.account.member_id != member_id));
    }

    pub fn opened(&self, member_id: u32, service: &Arc<StatsService>) {
        self.change(|list| {
            for profile in list {
                if profile.account.member_id == member_id {
                    profile.service = Some(Arc::clone(service));
                }
            }
        });
    }

    pub fn activate(&self, member_id: Option<u32>) {
        self.change(|list| {
            for profile in list {
                profile.active = Some(profile.account.member_id) == member_id;
            }
        });
    }

    pub fn rename(&self, account: &Account) {
        self.change(|list| {
            for profile in list {
                if profile.account.member_id == account.member_id {
                    profile.account.clone_from(account);
                }
            }
        });
    }

    fn change(&self, change: impl FnOnce(&mut Vec<Followed>)) {
        change(&mut self.0.write().unwrap_or_else(PoisonError::into_inner));
    }
}
