use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::Transaction;

use super::change::{Change, Counters};
use super::collect::{FetchedEndorsements, Snapshot};
use super::outcome::{Notice, SyncOutcome};
use crate::alerts::{self, Observation, Rule};
use crate::clock::Clock;
use crate::counters::difference;
use crate::days;
use crate::domain::{Account, ActivityKind, ActivitySubject, ModRef, SyncReport};
use crate::error::CoreResult;
use crate::nexus::{RemoteEndorsement, RemoteMod, profile_url};
use crate::storage::account::{self, Tracking};
use crate::storage::endorsements::{self, Coverage};
use crate::storage::mods::{self, StoredMod};
use crate::storage::stats::{self, CounterObservation};
use crate::storage::{account_stats, activity, alerts as rule_store, monthly};

/// Writes a snapshot and tells what changed since the previous one.
pub fn record(
    tx: &Transaction<'_>,
    clock: &dyn Clock,
    tracking: &Tracking,
    snapshot: &Snapshot,
) -> CoreResult<SyncOutcome> {
    let known = mods::all(tx)?;
    let mut recorder = Recorder {
        tx,
        clock,
        now: clock.now(),
        today: clock.today(),
        first_sync_at: tracking.first_sync_at,
        last_sync_at: tracking.last_sync_at,
        rules: rule_store::rules(tx)?,
        outcome: SyncOutcome::default(),
    };

    account::update_profile(tx, &snapshot.account)?;
    account_stats::observe(tx, recorder.today, &snapshot.account)?;
    recorder.compare_account(&snapshot.account, &tracking.account);
    let mut changes = Vec::new();
    for remote in &snapshot.mods {
        let previous = known.get(&remote.uid);
        changes.extend(recorder.record_mod(remote, previous)?);
        recorder.record_endorsements(remote, previous, snapshot.endorsements.get(&remote.uid))?;
    }
    let visible: HashSet<&str> = snapshot.mods.iter().map(|item| item.uid.as_str()).collect();
    mods::archive_missing(tx, &visible, recorder.today)?;
    if let Some(months) = &snapshot.monthly {
        monthly::refresh(tx, months)?;
    }

    let endorsed_today = endorsements::count_by_mod(tx, &clock.bounds_of(recorder.today))?;
    recorder.fire_alerts(&changes, &endorsed_today)?;
    recorder.outcome.rate_limited = snapshot.rate_limited;
    recorder.outcome.retry_after_secs = snapshot.retry_after_secs;
    account::mark_synced(tx, recorder.now)?;
    Ok(recorder.outcome)
}

struct Recorder<'a> {
    tx: &'a Transaction<'a>,
    clock: &'a dyn Clock,
    now: Timestamp,
    today: Date,
    /// `None` during the first synchronisation, which announces nothing.
    first_sync_at: Option<Timestamp>,
    last_sync_at: Option<Timestamp>,
    rules: Vec<Rule>,
    outcome: SyncOutcome,
}

impl Recorder<'_> {
    fn report(&mut self) -> &mut SyncReport {
        &mut self.outcome.report
    }

    fn compare_account(&mut self, after: &Account, before: &Account) {
        if self.first_sync_at.is_some() {
            let report = self.report();
            report.kudos_gained = difference(after.kudos.into(), before.kudos.into());
            report.profile_views_gained =
                difference(after.profile_views.into(), before.profile_views.into());
        }
    }

    /// `None` when there is nothing to compare the counters with, or nothing to announce yet.
    fn record_mod<'m>(
        &mut self,
        remote: &'m RemoteMod,
        previous: Option<&StoredMod>,
    ) -> CoreResult<Option<Change<'m>>> {
        mods::upsert(self.tx, remote)?;
        let before = previous
            .map(Counters::of)
            .or_else(|| self.counters_before_creation(remote));
        let gain = stats::observe(
            self.tx,
            &remote.uid,
            CounterObservation {
                day: self.today,
                previous_downloads: before.map(|counters| counters.downloads),
                downloads: remote.downloads,
                endorsements: remote.endorsements,
            },
        )?;
        self.add_mod_news(remote, previous)?;
        let Some(before) = before.filter(|_| self.first_sync_at.is_some()) else {
            return Ok(None);
        };
        self.report().downloads_gained += difference(remote.downloads, before.downloads);
        Ok(Some(Change {
            remote,
            before,
            gained_today: gain.gained,
            baseline_day: match previous {
                Some(_) => gain.baseline_day,
                None => Some(self.clock.day_of(remote.created_at)),
            },
        }))
    }

    fn add_mod_news(&mut self, remote: &RemoteMod, previous: Option<&StoredMod>) -> CoreResult<()> {
        match previous {
            Some(stored) if stored.version != remote.version => {
                let version = remote.version.clone();
                let at = self.news_instant(remote.updated_at);
                self.add_mod_activity(remote, at, ActivityKind::ModUpdated { version })
            }
            None if self.first_sync_at.is_some() => {
                self.report().new_mods += 1;
                let at = self.news_instant(remote.created_at);
                self.add_mod_activity(remote, at, ActivityKind::ModPublished)
            }
            _ => Ok(()),
        }
    }

    /// A mod created today, or since the previous synchronisation, had no download before: all of
    /// them count as gained. Nothing can be said about the past of an older one.
    fn counters_before_creation(&self, remote: &RemoteMod) -> Option<Counters> {
        let start_of_today = self.clock.start_of(self.today);
        let since = self
            .last_sync_at
            .map_or(start_of_today, |last| last.min(start_of_today));
        (remote.created_at >= since).then(Counters::default)
    }

    /// Instant published by Nexus Mods, unless it predates the previous synchronisation: a mod
    /// that was hidden for months must not land in the middle of the past.
    fn news_instant(&self, published: Timestamp) -> Timestamp {
        let seen_before = self.last_sync_at.is_some_and(|last| published <= last);
        if seen_before || published > self.now {
            self.now
        } else {
            published
        }
    }

    fn add_mod_activity(
        &self,
        remote: &RemoteMod,
        at: Timestamp,
        kind: ActivityKind,
    ) -> CoreResult<()> {
        let subject = ActivitySubject::Mod(mods::reference_of(remote));
        activity::insert(self.tx, subject, at, false, kind)?;
        Ok(())
    }

    fn record_endorsements(
        &mut self,
        remote: &RemoteMod,
        previous: Option<&StoredMod>,
        fetched: Option<&FetchedEndorsements>,
    ) -> CoreResult<()> {
        let synced_before =
            previous.is_some_and(|stored| stored.endorsement_sync.synced_count.is_some());
        let Some(fetched) = fetched else {
            // Nothing to fetch for a mod nobody endorsed yet: its history is complete.
            if remote.endorsements == 0 && !synced_before {
                endorsements::mark_synced(
                    self.tx,
                    &remote.uid,
                    0,
                    None,
                    Some(&Coverage::Everything),
                )?;
            }
            return Ok(());
        };

        let reference = mods::reference_of(remote);
        let mut newcomers = Vec::new();
        for endorsement in &fetched.batch.items {
            if !endorsements::insert(self.tx, &remote.uid, endorsement)? {
                continue;
            }
            let news = self.is_news(endorsement, synced_before);
            self.add_endorsement_activity(&reference, endorsement, !news)?;
            if news {
                newcomers.push(endorsement.member_name.clone());
            }
        }
        endorsements::mark_synced(
            self.tx,
            &remote.uid,
            remote.endorsements,
            fetched.batch.cursor.as_deref(),
            fetched.coverage.as_ref(),
        )?;
        self.announce_endorsements(reference, newcomers, remote.endorsements);
        Ok(())
    }

    /// Endorsements given before the account was tracked are history, even when a failed request
    /// delayed them to a later synchronisation.
    fn is_news(&self, endorsement: &RemoteEndorsement, synced_before: bool) -> bool {
        self.first_sync_at
            .is_some_and(|first| synced_before || endorsement.endorsed_at >= first)
    }

    fn add_endorsement_activity(
        &self,
        reference: &ModRef,
        endorsement: &RemoteEndorsement,
        read: bool,
    ) -> CoreResult<()> {
        let kind = ActivityKind::Endorsement {
            member_name: endorsement.member_name.clone(),
            member_avatar_url: endorsement.member_avatar_url.clone(),
            member_profile_url: profile_url(&endorsement.member_name),
        };
        let subject = ActivitySubject::Mod(reference.clone());
        activity::insert(self.tx, subject, endorsement.endorsed_at, read, kind)?;
        Ok(())
    }

    fn announce_endorsements(
        &mut self,
        reference: ModRef,
        mut member_names: Vec<String>,
        total: u32,
    ) {
        self.report().new_endorsements += u32::try_from(member_names.len()).unwrap_or(u32::MAX);
        if member_names.is_empty() || !alerts::announces_endorsements(&self.rules, &reference.uid) {
            return;
        }
        member_names.reverse();
        self.outcome.notices.push(Notice::Endorsements {
            reference,
            member_names,
            total,
        });
    }

    fn fire_alerts(
        &mut self,
        changes: &[Change<'_>],
        endorsed_today: &HashMap<String, u32>,
    ) -> CoreResult<()> {
        // A change of time zone can bring the previous day back.
        rule_store::forget_days_before(self.tx, days::previous(self.today))?;
        let observations: Vec<Observation> = changes
            .iter()
            .map(|change| change.observation(endorsed_today))
            .collect();
        let references: HashMap<&str, ModRef> = changes
            .iter()
            .map(|Change { remote, .. }| (remote.uid.as_str(), mods::reference_of(remote)))
            .collect();
        let fired = rule_store::fired(self.tx)?;
        for firing in alerts::evaluate(&self.rules, &observations, &fired, self.today) {
            rule_store::record(self.tx, &firing)?;
            let Some(reference) = references.get(firing.mod_uid.as_str()) else {
                continue;
            };
            let kind = ActivityKind::AlertTriggered {
                trigger: firing.trigger,
                value: firing.value,
                since: firing.since,
            };
            let subject = ActivitySubject::Mod(reference.clone());
            let item = activity::insert(self.tx, subject, self.now, false, kind)?;
            self.report().alerts_triggered += 1;
            self.outcome.notices.push(Notice::Alert(item));
        }
        Ok(())
    }
}
