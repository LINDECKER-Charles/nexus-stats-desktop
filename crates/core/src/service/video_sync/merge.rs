use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;

use super::{Clip, Event, Snapshot};
use crate::domain::Visibility;
use crate::error::CoreResult;
use crate::storage::convert::to_json;

pub(super) fn combine(
    mut local: Snapshot,
    remote: Snapshot,
    base: Option<Snapshot>,
    today: Date,
) -> CoreResult<Snapshot> {
    let order = remote.last_read_at.cmp(&local.last_read_at);
    if order.is_gt() || (order.is_eq() && (&remote.name, &remote.url) > (&local.name, &local.url)) {
        local.name = remote.name;
        local.url = remote.url;
    }
    local.authorized_at = local.authorized_at.max(remote.authorized_at);
    local.last_read_at = local.last_read_at.max(remote.last_read_at);
    local.followers = series(local.followers, remote.followers, |r| r.day, order);
    let mut previous = index(base.map(|s| s.videos).unwrap_or_default());
    let mut result = index(local.videos);
    let remaining = index(remote.videos);
    result.retain(|key, _| !previous.contains_key(key) || remaining.contains_key(key));
    for (key, video) in remaining {
        let ancestor = previous.remove(&key);
        let item = match result.remove(&key) {
            Some(mine) => clip(mine, video, ancestor.as_ref(), order)?,
            // A previously shared item disappeared locally. A stale copy must not restore it.
            None if ancestor.is_some() => continue,
            None => video,
        };
        if !item.expired(today) {
            result.insert(key, item);
        }
    }
    local.videos = result.into_values().collect();
    Ok(local)
}

fn index(videos: Vec<Clip>) -> BTreeMap<String, Clip> {
    videos
        .into_iter()
        .map(|v| (v.external_id.clone(), v))
        .collect()
}

fn clip(
    mut local: Clip,
    mut remote: Clip,
    base: Option<&Clip>,
    order: Ordering,
) -> CoreResult<Clip> {
    let followed = if base.is_some_and(|v| v.followed) {
        local.followed && remote.followed
    } else {
        local.followed || remote.followed
    };
    if order.is_gt() || (order.is_eq() && rank(&remote) > rank(&local)) {
        std::mem::swap(&mut local, &mut remote);
    }
    local.followed = followed;
    if followed {
        local.mod_uids = links(&local, &remote, base);
        local.gains_until = local.gains_until.max(remote.gains_until);
        // After the swap, local holds the newer metadata.
        let priority = if order.is_eq() { order } else { Ordering::Less };
        local.stats = series(local.stats, remote.stats, |r| r.day, priority);
        local.gains = series(local.gains, remote.gains, |r| r.day, priority);
        local.activity = events(local.activity, remote.activity)?;
    } else {
        local.mod_uids.clear();
        local.stats.clear();
        local.gains.clear();
        local.activity.clear();
        local.gains_until = None;
    }
    Ok(local)
}

fn rank(v: &Clip) -> (Option<Date>, bool, i64, &str, &str, &str, Option<&str>) {
    (
        v.missing_since,
        v.visibility == Visibility::Unlisted,
        v.published_at,
        &v.title,
        &v.description,
        &v.url,
        v.thumbnail_url.as_deref(),
    )
}

fn links(local: &Clip, remote: &Clip, base: Option<&Clip>) -> Vec<String> {
    let set = |video: &Clip| video.mod_uids.iter().cloned().collect::<BTreeSet<_>>();
    let (a, b) = (set(local), set(remote));
    let mut merged = &a | &b;
    if let Some(base) = base {
        for uid in &base.mod_uids {
            if !a.contains(uid) || !b.contains(uid) {
                merged.remove(uid);
            }
        }
    }
    merged.into_iter().collect()
}

fn series<T: Ord>(a: Vec<T>, b: Vec<T>, key: fn(&T) -> Date, order: Ordering) -> Vec<T> {
    let mut values: BTreeMap<_, _> = a.into_iter().map(|v| (key(&v), v)).collect();
    for row in b {
        let day = key(&row);
        if values
            .get(&day)
            .is_none_or(|old| order.is_gt() || (order.is_eq() && row > *old))
        {
            values.insert(day, row);
        }
    }
    values.into_values().collect()
}

fn events(a: Vec<Event>, b: Vec<Event>) -> CoreResult<Vec<Event>> {
    let mut items = BTreeMap::new();
    for event in a.into_iter().chain(b) {
        let key = (event.occurred_at, to_json(&event.kind)?);
        items
            .entry(key)
            .and_modify(|old: &mut Event| old.read |= event.read)
            .or_insert(event);
    }
    Ok(items.into_values().collect())
}
