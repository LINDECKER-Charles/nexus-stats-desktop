use std::collections::HashSet;

use jiff::civil::Date;
use url::Url;

use super::{Mod, News, Snapshot, VERSION, require};
use crate::error::CoreResult;
use crate::nexus::{mod_url, profile_url};

// Leave room for summing the counters and subtracting baselines in SQLite and the UI.
const MAX_COUNT: u64 = 10_000_000_000_000;
const MAX_ROWS: usize = 300_000;

impl Snapshot {
    pub(super) fn check(&self, member_id: u32) -> CoreResult<()> {
        let account = &self.account;
        require(self.version == VERSION && member_id != 0 && account.member_id == member_id)?;
        require(name(&account.name) && account.profile_url == profile_url(&account.name))?;
        require(account.avatar_url.is_empty() || image(&account.avatar_url))?;
        require(account.unique_downloads <= MAX_COUNT)?;
        require(self.mods.len() <= 10_000 && self.monthly_downloads.len() <= 3_000)?;
        let rows = self.daily_stats.len()
            + self.account_stats.len()
            + self.endorsements.len()
            + self.activity.len();
        require(rows <= MAX_ROWS)?;
        match (self.first_sync_at, self.last_sync_at) {
            (Some(start), Some(end)) => require(instant(start) && instant(end) && start <= end)?,
            (None, None) => {
                require(self.mods.is_empty() && rows == 0 && self.monthly_downloads.is_empty())?;
            }
            _ => return Err(super::invalid()),
        }
        let mut mods = HashSet::new();
        for item in &self.mods {
            require(mods.insert(item.uid.as_str()) && item.valid())?;
        }
        self.check_days(&mods)?;
        self.check_events(&mods)?;
        self.check_totals()
    }

    fn check_days(&self, mods: &HashSet<&str>) -> CoreResult<()> {
        let mut keys = HashSet::new();
        for row in &self.daily_stats {
            require(mods.contains(row.mod_uid.as_str()) && day(&row.day))?;
            require(keys.insert((&row.mod_uid, &row.day)))?;
            require(
                row.downloads_open.unsigned_abs() <= MAX_COUNT && row.downloads_close <= MAX_COUNT,
            )?;
        }
        for row in &self.daily_stats {
            if let Some(baseline) = &row.baseline_day {
                require(baseline < &row.day && keys.contains(&(&row.mod_uid, baseline)))?;
            }
        }
        Ok(())
    }

    fn check_events(&self, mods: &HashSet<&str>) -> CoreResult<()> {
        let mut keys = HashSet::new();
        for row in &self.endorsements {
            require(mods.contains(row.mod_uid.as_str()) && row.member_id != 0)?;
            require(keys.insert((&row.mod_uid, row.member_id)) && instant(row.endorsed_at))?;
            require(name(&row.member_name) && row.member_avatar_url.as_deref().is_none_or(image))?;
        }
        let mut events = HashSet::new();
        for row in &self.activity {
            require(mods.contains(row.mod_uid.as_str()) && instant(row.occurred_at))?;
            require(events.insert(row))?;
            match &row.kind {
                News::ModPublished {} => {}
                News::ModUpdated { version } => require(text(version))?,
                News::Endorsement {
                    member_name,
                    member_avatar_url,
                    member_profile_url,
                } => {
                    require(name(member_name) && member_avatar_url.as_deref().is_none_or(image))?;
                    require(*member_profile_url == profile_url(member_name))?;
                }
            }
        }
        Ok(())
    }

    fn check_totals(&self) -> CoreResult<()> {
        let mut days = HashSet::new();
        for row in &self.account_stats {
            require(days.insert(&row.day) && day(&row.day) && row.unique_downloads <= MAX_COUNT)?;
        }
        let mut months = HashSet::new();
        for row in &self.monthly_downloads {
            require((1970..=2200).contains(&row.year) && (1..=12).contains(&row.month))?;
            require(months.insert((row.year, row.month)))?;
            require(row.downloads <= MAX_COUNT && row.unique_downloads <= MAX_COUNT)?;
        }
        Ok(())
    }
}

impl Mod {
    fn valid(&self) -> bool {
        !self.uid.is_empty()
            && self.uid.len() <= 128
            && self
                .uid
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            && name(&self.name)
            && name(&self.game_name)
            && page(&self.url)
            && self.thumbnail_url.as_deref().is_none_or(image)
            && self.category.as_deref().is_none_or(text)
            && text(&self.version)
            && instant(self.created_at)
            && instant(self.updated_at)
            && self.downloads <= MAX_COUNT
            && self.archived_on.as_deref().is_none_or(day)
            && self
                .endorsements_covered_from
                .is_none_or(|t| instant(t) && self.endorsements_synced_count.is_some())
    }
}

fn name(value: &str) -> bool {
    !value.trim().is_empty() && text(value)
}

fn text(value: &str) -> bool {
    value.len() <= 1024 && !value.chars().any(char::is_control)
}

fn day(value: &str) -> bool {
    value.len() == 10
        && value
            .parse::<Date>()
            .is_ok_and(|d| (1970..=2200).contains(&d.year()) && d.to_string() == value)
}

fn instant(seconds: i64) -> bool {
    (0..7_289_654_400).contains(&seconds)
}

fn image(value: &str) -> bool {
    value.len() <= 4096
        && !value.chars().any(char::is_control)
        && Url::parse(value).is_ok_and(|url| {
            url.scheme() == "https"
                && url.username().is_empty()
                && url.password().is_none()
                && url.port().is_none()
                && matches!(
                    url.host_str(),
                    Some(
                        "staticdelivery.nexusmods.com"
                            | "images.nexusmods.com"
                            | "avatars.nexusmods.com"
                    )
                )
        })
}

fn page(value: &str) -> bool {
    let Some((game, id)) = value
        .strip_prefix("https://www.nexusmods.com/")
        .and_then(|path| path.split_once("/mods/"))
    else {
        return false;
    };
    !game.is_empty()
        && game.len() <= 256
        && game
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        && id
            .parse::<u32>()
            .is_ok_and(|id| id > 0 && mod_url(game, id) == value)
}
