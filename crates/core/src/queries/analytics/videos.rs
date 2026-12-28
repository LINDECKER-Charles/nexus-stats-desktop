//! Gains of the videos about the mods of the scope, as each platform gave them. Weeks and months
//! add up the days the platform gave, as its own reports do; nothing is compared nor accumulated.

use std::collections::BTreeMap;

use jiff::civil::Date;
use rusqlite::{Connection, named_params};

use super::scope::Scope;
use super::series;
use crate::domain::{
    AnalyticsScope, DayRange, Granularity, VideoCounts, VideoGainPoint, VideoGainSeries, VideoGains,
};
use crate::error::CoreResult;
use crate::storage::channels::{self, StoredChannel};
use crate::storage::convert::{count, optional_count, optional_day};

/// Followed videos of a channel about one of the mods, or all of them when `:uids` is null.
const SCOPED: &str = "WITH scoped AS (
    SELECT v.id FROM videos v
    WHERE v.channel_id = :channel AND v.followed AND (:uids IS NULL OR EXISTS (
        SELECT 1 FROM video_mods m JOIN json_each(:uids) j ON j.value = m.mod_uid
        WHERE m.video_id = v.id)))";

pub fn gains(
    conn: &Connection,
    asked: &AnalyticsScope,
    scope: &Scope,
    range: DayRange,
) -> CoreResult<Vec<VideoGains>> {
    let uids = match asked {
        AnalyticsScope::All => None,
        AnalyticsScope::Game { .. } | AnalyticsScope::Mods { .. } => Some(scope.uids.as_str()),
    };
    channels::all(conn)?
        .iter()
        .map(|channel| of_channel(conn, channel, uids, range))
        .collect()
}

fn of_channel(
    conn: &Connection,
    channel: &StoredChannel,
    uids: Option<&str>,
    range: DayRange,
) -> CoreResult<VideoGains> {
    let params = named_params! { ":channel": channel.id, ":uids": uids };
    let (videos, given_until) = conn
        .prepare_cached(&format!(
            "{SCOPED} SELECT (SELECT COUNT(*) FROM scoped) AS videos,
                 (SELECT MAX(day) FROM video_gains WHERE video_id IN scoped) AS given_until"
        ))?
        .query_row(params, |row| {
            Ok((count(row, "videos")?, optional_day(row, "given_until")?))
        })?;
    let days = given_days(conn, channel.id, uids, range)?;
    let series = if days.is_empty() {
        Vec::new()
    } else {
        series::offered(range.length())
            .into_iter()
            .map(|granularity| VideoGainSeries {
                granularity,
                points: points(range, granularity, &days, given_until),
            })
            .collect()
    };
    Ok(VideoGains {
        platform: channel.platform,
        videos: u32::try_from(videos).unwrap_or(u32::MAX),
        given_until,
        series,
    })
}

/// Gains of the scoped videos added up per day, for the days the platform gave.
fn given_days(
    conn: &Connection,
    channel: i64,
    uids: Option<&str>,
    range: DayRange,
) -> CoreResult<BTreeMap<Date, VideoCounts>> {
    let mut statement = conn.prepare_cached(&format!(
        "{SCOPED} SELECT day, SUM(views) AS views, SUM(likes) AS likes, SUM(comments) AS comments
         FROM video_gains
         WHERE video_id IN scoped AND day BETWEEN :first AND :last
         GROUP BY day"
    ))?;
    let params = named_params! {
        ":channel": channel,
        ":uids": uids,
        ":first": range.first.to_string(),
        ":last": range.last.to_string(),
    };
    let rows = statement.query_map(params, |row| {
        let counts = VideoCounts {
            views: optional_count(row, "views")?,
            likes: optional_count(row, "likes")?,
            comments: optional_count(row, "comments")?,
        };
        Ok(optional_day(row, "day")?.map(|day| (day, counts)))
    })?;
    Ok(rows
        .filter_map(Result::transpose)
        .collect::<rusqlite::Result<_>>()?)
}

fn points(
    range: DayRange,
    granularity: Granularity,
    days: &BTreeMap<Date, VideoCounts>,
    given_until: Option<Date>,
) -> Vec<VideoGainPoint> {
    let mut points: Vec<VideoGainPoint> = series::steps(range, granularity)
        .map(|step| VideoGainPoint {
            range: step,
            gained: days
                .range(step.first..=step.last)
                .fold(VideoCounts::default(), |sum, (_, counts)| add(sum, *counts)),
            incomplete: given_until.is_none_or(|until| step.last > until),
        })
        .collect();
    // Before, the videos did not exist yet: there is nothing to draw.
    let first = points
        .iter()
        .position(|point| point.gained != VideoCounts::default())
        .unwrap_or(points.len());
    points.split_off(first)
}

fn add(sum: VideoCounts, counts: VideoCounts) -> VideoCounts {
    let plus = |left: Option<u64>, right: Option<u64>| match (left, right) {
        (None, None) => None,
        _ => Some(left.unwrap_or(0).saturating_add(right.unwrap_or(0))),
    };
    VideoCounts {
        views: plus(sum.views, counts.views),
        likes: plus(sum.likes, counts.likes),
        comments: plus(sum.comments, counts.comments),
    }
}
