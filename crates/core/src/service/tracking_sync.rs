use std::collections::{BTreeMap, BTreeSet};

use super::{Connection, CoreError, CoreResult, Date, StatsService, account};
use crate::alerts::FiringKey;
use crate::domain::{AlertRuleDraft, AlertTrigger};
use crate::storage::{alerts, mods, posts};
use crate::validation;
use serde::{Deserialize, Serialize};

use sha2::{Digest, Sha256};

type RuleKey = (Option<String>, String);
type PostKey = (String, String);

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    version: u8,
    member: u32,
    scope: String,
    posts: Vec<(PostKey, u64)>,
    rules: Vec<(RuleKey, bool)>,
    fired: BTreeSet<(RuleKey, String, String)>,

    read: BTreeSet<String>,
}

fn invalid() -> CoreError {
    CoreError::InvalidInput("invalid tracking snapshot".into())
}

fn check_member(c: &Connection, member: u32) -> CoreResult<()> {
    if member == 0 || account::require(c)?.account.member_id != member {
        return Err(invalid());
    }
    Ok(())
}

// The event payload may include a member's name and URLs. Only send a fingerprint.
fn events(c: &Connection, read: bool) -> CoreResult<Vec<(i64, String)>> {
    let mut stmt = c.prepare(
        "SELECT id,mod_uid,occurred_at,kind FROM activity WHERE mod_uid IS NOT NULL AND read=?1",
    )?;
    let rows = stmt.query_map([read], |r| {
        let uid: String = r.get(1)?;
        let time: i64 = r.get(2)?;
        let kind: String = r.get(3)?;
        let mut hash = Sha256::new();
        hash.update(time.to_le_bytes());
        hash.update(uid.as_bytes());
        hash.update([0]);
        hash.update(kind.as_bytes());
        Ok((
            r.get(0)?,
            hash.finalize().iter().fold(String::new(), |mut s, b| {
                use std::fmt::Write;
                let _ = write!(s, "{b:02x}");
                s
            }),
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn snapshot(c: &Connection, member: u32) -> CoreResult<Snapshot> {
    check_member(c, member)?;
    let mut data = Snapshot {
        version: 1,
        scope: "tracking".into(),
        member,
        ..Default::default()
    };
    let mut q = c.prepare("SELECT mod_uid,day,posts FROM mod_posts ORDER BY mod_uid,day")?;
    data.posts = q
        .query_map([], |r| {
            Ok((
                (r.get(0)?, r.get(1)?),
                crate::storage::convert::count(r, "posts")?,
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    data.read = events(c, true)?.into_iter().map(|(_, key)| key).collect();
    let mut rules = BTreeMap::new();
    for r in alerts::rules(c)? {
        let key = (
            r.mod_uid,
            serde_json::to_string(&r.trigger).map_err(|_| invalid())?,
        );
        rules.insert(r.id, key.clone());
        data.rules.push((key, r.enabled));
    }
    data.rules.sort();
    let mut q = c.prepare("SELECT rule_id,mod_uid,key FROM alert_firings")?;
    for row in q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get(1)?, r.get(2)?)))? {
        let (id, uid, key) = row?;
        data.fired
            .insert((rules.get(&id).ok_or_else(invalid)?.clone(), uid, key));
    }
    Ok(data)
}

fn parse(member: u32, raw: &[u8]) -> CoreResult<Snapshot> {
    let data: Snapshot = serde_json::from_slice(raw).map_err(|_| invalid())?;
    if data.member != member || data.scope != "tracking" || data.version != 1 {
        return Err(invalid());
    }
    for ((_, day), count) in &data.posts {
        if day.parse::<Date>().map_err(|_| invalid())?.to_string() != *day {
            return Err(invalid());
        }
        validation::typed_count(*count)?;
    }
    for ((_, json), _) in &data.rules {
        let trigger: AlertTrigger = serde_json::from_str(json).map_err(|_| invalid())?;
        validation::alert_trigger(&trigger)?;
        if serde_json::to_string(&trigger).map_err(|_| invalid())? != *json {
            return Err(invalid());
        }
    }
    let rules: BTreeSet<_> = data.rules.iter().map(|(rule, _)| rule).collect();
    for (rule, uid, key) in &data.fired {
        if !rules.contains(rule) || rule.0.as_ref().is_some_and(|scope| scope != uid) {
            return Err(invalid());
        }
        if FiringKey::parse(key).is_none_or(|k| k.encode() != *key) {
            return Err(invalid());
        }
    }
    if data
        .read
        .iter()
        .any(|k| k.len() != 64 || !k.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(invalid());
    }
    Ok(data)
}

// Preserve independent additions. A missing key is a deletion only if previously shared.
// Concurrent edits use the same ordering on both peers.
fn merge<K: Ord + Clone, V: Ord + Clone>(
    local: &[(K, V)],
    remote: &[(K, V)],
    base: &[(K, V)],
) -> BTreeMap<K, V> {
    let mut out: BTreeMap<_, _> = local.iter().cloned().collect();
    let previous: BTreeMap<_, _> = base.iter().cloned().collect();
    let incoming: BTreeMap<_, _> = remote.iter().cloned().collect();
    for (key, old) in &previous {
        if !incoming.contains_key(key) && out.get(key) == Some(old) {
            out.remove(key);
        }
    }
    for (key, value) in incoming {
        let old = previous.get(&key);
        if old != Some(&value) && (out.get(&key) == old || out.get(&key).is_none_or(|v| v < &value))
        {
            out.insert(key, value);
        }
    }
    out
}

impl StatsService {
    pub async fn export_tracking_sync(&self, member: u32) -> CoreResult<Vec<u8>> {
        self.read_tracked(move |c| serde_json::to_vec(&snapshot(c, member)?).map_err(|_| invalid()))
            .await
    }
    pub async fn import_tracking_sync(
        &self,
        member: u32,
        raw: &[u8],
        base: Option<&[u8]>,
    ) -> CoreResult<()> {
        let remote = parse(member, raw)?;
        let previous = base
            .map(|bytes| parse(member, bytes))
            .transpose()?
            .unwrap_or_default();
        self.write_tracked(move |c| apply(c, member, remote, &previous))
            .await
    }
}

fn apply(c: &Connection, member: u32, remote: Snapshot, previous: &Snapshot) -> CoreResult<()> {
    let local = snapshot(c, member)?;
    let counts = merge(&local.posts, &remote.posts, &previous.posts);
    for ((uid, day), _) in &local.posts {
        if !counts.contains_key(&(uid.clone(), day.clone())) {
            c.execute(
                "DELETE FROM mod_posts WHERE mod_uid=? AND day=?",
                (uid, day),
            )?;
        }
    }
    for ((uid, day), count) in counts {
        if mods::reference(c, &uid)?.is_some() {
            posts::record(c, &uid, day.parse().map_err(|_| invalid())?, count)?;
        }
    }
    let desired = merge(&local.rules, &remote.rules, &previous.rules);
    let mut existing = BTreeSet::new();
    for rule in alerts::rules(c)? {
        let key = (
            rule.mod_uid,
            serde_json::to_string(&rule.trigger).map_err(|_| invalid())?,
        );
        if let Some(enabled) = desired.get(&key) {
            c.execute(
                "UPDATE alert_rules SET enabled=? WHERE id=?",
                (enabled, rule.id),
            )?;
            existing.insert(key);
        } else {
            alerts::delete(c, rule.id)?;
        }
    }
    for (key, enabled) in desired {
        if existing.contains(&key) {
            continue;
        }
        let (mod_uid, json) = key;
        if let Some(uid) = &mod_uid
            && mods::reference(c, uid)?.is_none()
        {
            continue;
        }
        alerts::insert(
            c,
            &AlertRuleDraft {
                mod_uid,
                trigger: serde_json::from_str(&json).map_err(|_| invalid())?,
                enabled,
            },
        )?;
    }
    let mut ids = BTreeMap::new();
    for rule in alerts::rules(c)? {
        ids.insert(
            (
                rule.mod_uid,
                serde_json::to_string(&rule.trigger).map_err(|_| invalid())?,
            ),
            rule.id,
        );
    }
    for (rule, uid, key) in remote.fired {
        if let Some(id) = ids.get(&rule) {
            c.execute(
                "INSERT OR IGNORE INTO alert_firings SELECT ?1,uid,?2 FROM mods WHERE uid=?3",
                (id, key, uid),
            )?;
        }
    }
    for (id, key) in events(c, false)? {
        if remote.read.contains(&key) {
            c.execute("UPDATE activity SET read=1 WHERE id=?", [id])?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ModPostsReading;
    use crate::tests::support::{AUTHOR, World};

    #[tokio::test]
    async fn combines_edits_and_remembers_deletions() {
        let a = World::tracking("2026-03-10T12:00:00Z", 1).await;
        let b = World::tracking("2026-03-10T12:00:00Z", 1).await;
        let left = &a.service;
        let right = &b.service;
        let before = left.export_tracking_sync(AUTHOR).await.unwrap();
        left.record_mod_posts(vec![ModPostsReading {
            mod_uid: "a".into(),
            posts: 42,
        }])
        .await
        .unwrap();
        let id = right.alert_rules().await.unwrap()[0].id;
        right.delete_alert_rule(id).await.unwrap();
        let other = right.export_tracking_sync(AUTHOR).await.unwrap();
        left.import_tracking_sync(AUTHOR, &other, Some(&before))
            .await
            .unwrap();
        let merged = left.export_tracking_sync(AUTHOR).await.unwrap();
        right
            .import_tracking_sync(AUTHOR, &merged, Some(&before))
            .await
            .unwrap();
        assert_eq!(merged, right.export_tracking_sync(AUTHOR).await.unwrap());
        let data = parse(AUTHOR, &merged).unwrap();
        assert_eq!(data.posts[0].1, 42);
        assert_eq!(
            data.rules.len() + 1,
            parse(AUTHOR, &before).unwrap().rules.len()
        );
        assert!(
            right
                .import_tracking_sync(AUTHOR + 1, &merged, None)
                .await
                .is_err()
        );
    }

    #[test]
    fn edits_merge_in_both_directions() {
        let a = [("a", 12), ("b", 5)];
        let b = [("a", 9), ("c", 1)];
        assert_eq!(merge(&a, &b, &[]), merge(&b, &a, &[]));
        assert_eq!(merge(&a, &b, &[("a", 12)])["a"], 9);
        assert_eq!(merge(&a, &b, &[]).len(), 3);
    }
}

#[cfg(test)]
#[tokio::test]
async fn read_receipts_are_monotonic_in_both_directions() {
    use crate::tests::support::{AUTHOR, World};
    let a = World::tracking("2026-03-10T09:00:00Z", 1).await;
    let b = World::tracking("2026-03-10T09:00:00Z", 1).await;
    for (index, (source, dest)) in [(&a, &b), (&b, &a)].into_iter().enumerate() {
        let when = format!("2026-03-10T1{index}:10:00Z");
        for world in [&a, &b] {
            world
                .api
                .remote()
                .endorse("a", if index == 0 { 10 } else { 11 }, &when);
            world.sync_at(&format!("2026-03-10T1{index}:30:00Z")).await;
        }
        let stale = dest.service.export_tracking_sync(AUTHOR).await.unwrap();
        source.service.mark_activity_read().await.unwrap();
        let current = source.service.export_tracking_sync(AUTHOR).await.unwrap();
        assert_ne!(
            parse(AUTHOR, &current).unwrap().read,
            parse(AUTHOR, &stale).unwrap().read
        );
        source
            .service
            .import_tracking_sync(AUTHOR, &stale, None)
            .await
            .unwrap();
        dest.service
            .import_tracking_sync(AUTHOR, &current, None)
            .await
            .unwrap();
        for world in [&a, &b] {
            let page = world
                .service
                .activity(crate::domain::ActivityFilter::Endorsements, None)
                .await
                .unwrap();
            assert_eq!(page.unread, 0);
        }
    }
}
