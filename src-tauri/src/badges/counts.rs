use std::collections::{BTreeMap, BTreeSet};

/// None means a startup, a cloud import or an overflow. All profiles must be checked.
#[derive(Default)]
pub struct Batch {
    all: bool,
    members: BTreeSet<u32>,
}

impl Batch {
    pub fn add(&mut self, member: Option<u32>) {
        if let Some(id) = member {
            self.members.insert(id);
        } else {
            self.all = true;
        }
    }
}

#[derive(Default)]
pub struct Counts(BTreeMap<u32, u32>);

impl Counts {
    pub fn targets(&mut self, members: &[u32], changes: &Batch) -> Vec<u32> {
        self.0.retain(|member, _| members.contains(member));
        members
            .iter()
            .copied()
            .filter(|id| changes.all || changes.members.contains(id) || !self.0.contains_key(id))
            .collect()
    }

    pub fn record(&mut self, member: u32, unread: u32, dismiss: impl FnOnce(u32)) {
        self.0.insert(member, unread);
        if unread == 0 {
            dismiss(member);
        }
    }

    pub fn badge(&self) -> Option<i64> {
        let total: i64 = self.0.values().copied().map(i64::from).sum();
        // On Linux Some(0) still makes the counter visible. None explicitly hides it.
        (total > 0).then_some(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_one_member_closes_only_their_alerts_and_removal_clears_the_badge() {
        let mut counts = Counts::default();
        let mut closed = Vec::new();
        assert_eq!(counts.badge(), None);
        counts.record(1, 4, |id| closed.push(id));
        counts.record(2, 3, |id| closed.push(id));
        assert_eq!(counts.badge(), Some(7));
        counts.record(1, 0, |id| closed.push(id));
        assert_eq!(closed, [1]);
        assert_eq!(counts.badge(), Some(3));
        assert_eq!(counts.targets(&[1], &Batch::default()), Vec::<u32>::new());
        assert_eq!(counts.badge(), None);
    }

    #[test]
    fn repeated_local_events_read_only_changed_or_new_members_until_cloud_refresh() {
        let mut counts = Counts(BTreeMap::from([(1, 4), (2, 3)]));
        let mut changes = Batch::default();
        changes.add(Some(2));
        changes.add(Some(2));
        assert_eq!(counts.targets(&[1, 2, 3], &changes), vec![2, 3]);
        changes.add(None);
        assert_eq!(counts.targets(&[1, 2, 3], &changes), vec![1, 2, 3]);
        counts.record(1, 0, |member| assert_eq!(member, 1));
        counts.record(2, 0, |member| assert_eq!(member, 2));
        assert_eq!(counts.badge(), None);
    }
}
