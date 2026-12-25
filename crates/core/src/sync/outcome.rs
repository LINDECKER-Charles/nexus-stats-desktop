use crate::domain::{ActivityItem, ModRef, SyncReport};

/// Something worth a system notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// New endorsements of one mod, grouped so a burst makes a single notification.
    Endorsements {
        reference: ModRef,
        /// Most recent first.
        member_names: Vec<String>,
        /// Endorsements of the mod after the synchronisation.
        total: u32,
    },
    /// An alert rule fired. The item is the one stored in the activity feed.
    Alert(ActivityItem),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncOutcome {
    pub report: SyncReport,
    pub notices: Vec<Notice>,
    /// The server refused part of the requests, to be slowed down: the synchronisation succeeded
    /// without them, and nothing else should be asked right after.
    pub rate_limited: bool,
    /// Delay it asked for, when it did.
    pub retry_after_secs: Option<u64>,
}
