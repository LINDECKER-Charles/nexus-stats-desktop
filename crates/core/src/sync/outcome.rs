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
    /// Delay asked by the server when it refused part of the requests: the synchronisation
    /// succeeded without them.
    pub retry_after_secs: Option<u64>,
}
