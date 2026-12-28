use std::collections::HashSet;

use jiff::{ToSpan, civil::Date};
use url::Url;

use super::{Clip, News, Reading, Snapshot, Trigger, require};
use crate::clock::Clock;
use crate::domain::Platform;
use crate::error::CoreResult;
use crate::storage::{convert::to_json, videos::MISSING_DAYS};

const MAX_COUNT: u64 = 10_000_000_000_000;

impl Snapshot {
    pub(super) fn check(&self, member: u32, scope: Platform, clock: &dyn Clock) -> CoreResult<()> {
        require(self.version == 1 && self.member == member && member != 0 && self.scope == scope)?;
        require(matches!(scope, Platform::Youtube | Platform::Tiktok))?;
        require(identifier(&self.external_id) && text(&self.name, 1024))?;
        require(page(scope, &self.url, &self.external_id, true))?;
        let limit = clock.now().as_second() + 86_400;
        require((0..=limit).contains(&self.authorized_at))?;
        require(self.last_read_at.is_none_or(|t| (0..=limit).contains(&t)))?;
        require(self.videos.len() <= 20_000 && self.followers.len() <= 50_000)?;
        let mut days = HashSet::new();
        let latest = clock.today().saturating_add(2.days());
        for row in &self.followers {
            require(days.insert(row.day) && day(row.day, latest) && valid_count(row.followers))?;
        }
        let mut ids = HashSet::new();
        let mut rows = self.followers.len();
        for v in &self.videos {
            rows += v.mod_uids.len() + v.activity.len() + v.stats.len() + v.gains.len();
            require(rows <= 300_000 && ids.insert(&v.external_id))?;
            v.check(scope, latest, limit)?;
        }
        Ok(())
    }
}

impl Clip {
    pub(super) fn expired(&self, today: Date) -> bool {
        self.missing_since
            .is_some_and(|since| since <= today.saturating_sub(MISSING_DAYS.days()))
    }

    fn check(&self, scope: Platform, latest: Date, limit: i64) -> CoreResult<()> {
        require(identifier(&self.external_id) && page(scope, &self.url, &self.external_id, false))?;
        require(
            text(&self.title, 4096)
                && self.description.len() <= 65_536
                && !self.description.contains('\0'),
        )?;
        require(self.visibility.is_read(scope == Platform::Youtube))?;
        require(
            self.thumbnail_url
                .as_deref()
                .is_none_or(|s| image(scope, s)),
        )?;
        require((0..=limit).contains(&self.published_at))?;
        require(self.missing_since.is_none_or(|d| day(d, latest)))?;
        require(self.gains_until.is_none_or(|d| day(d, latest)))?;
        if !self.followed {
            require(
                self.mod_uids.is_empty()
                    && self.gains.is_empty()
                    && self.stats.is_empty()
                    && self.gains_until.is_none()
                    && self.activity.is_empty(),
            )?;
        }
        let mut mods = HashSet::new();
        require(
            self.mod_uids.len() <= 10_000
                && self
                    .mod_uids
                    .iter()
                    .all(|uid| identifier(uid) && mods.insert(uid)),
        )?;
        readings(&self.stats, latest)?;
        readings(&self.gains, latest)?;
        self.check_events(latest, limit)
    }

    fn check_events(&self, latest: Date, limit: i64) -> CoreResult<()> {
        let mut events = HashSet::new();
        for event in &self.activity {
            require(
                (0..=limit).contains(&event.occurred_at)
                    && events.insert((event.occurred_at, to_json(&event.kind)?)),
            )?;
            let News::VideoAlertTriggered {
                trigger,
                value,
                previous,
            } = &event.kind;
            require(
                *value <= MAX_COUNT && previous.value <= MAX_COUNT && day(previous.day, latest),
            )?;
            if let Trigger::Total { value, .. } = trigger {
                require((1..=MAX_COUNT).contains(value))?;
            }
        }
        Ok(())
    }
}

fn readings(rows: &[Reading], latest: Date) -> CoreResult<()> {
    let mut days = HashSet::new();
    for row in rows {
        require(days.insert(row.day) && day(row.day, latest))?;
        require(
            [row.views, row.likes, row.comments]
                .into_iter()
                .all(valid_count),
        )?;
    }
    Ok(())
}

fn day(date: Date, latest: Date) -> bool {
    date.year() >= 1970 && date <= latest
}

fn valid_count(n: Option<u64>) -> bool {
    n.is_none_or(|n| n <= MAX_COUNT)
}

fn text(s: &str, max: usize) -> bool {
    s.len() <= max && !s.chars().any(char::is_control)
}

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 256
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

fn page(scope: Platform, s: &str, id: &str, channel: bool) -> bool {
    if scope == Platform::Youtube {
        return if channel {
            s == format!("https://www.youtube.com/channel/{id}")
        } else {
            s == format!("https://www.youtube.com/watch?v={id}")
        };
    }
    text(s, 4096) && s.starts_with("https://www.tiktok.com/") && !s.contains(['?', '#', '\\'])
}

fn image(scope: Platform, s: &str) -> bool {
    let Ok(url) = Url::parse(s) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    if !text(s, 8192)
        || url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    match scope {
        Platform::Youtube => host == "i.ytimg.com",
        Platform::Tiktok => [".tiktokcdn.com", ".tiktokcdn-eu.com", ".tiktokcdn-us.com"]
            .iter()
            .any(|suffix| host.ends_with(suffix)),
        Platform::Instagram => false,
    }
}
