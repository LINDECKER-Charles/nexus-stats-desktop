//! Report of the `YouTube` Analytics API: one row per video and per day with activity.

use jiff::civil::Date;
use serde::Deserialize;
use serde_json::Value;

use crate::domain::VideoCounts;
use crate::error::{CoreError, CoreResult};
use crate::platforms::RemoteGain;

/// The documentation allows 500, which makes an address of 7 kB.
const MAX_VIDEOS: usize = 200;
/// How many rows an answer may hold is not documented, nor is an answer that is cut told apart.
const MAX_ROWS: usize = 10_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    column_headers: Vec<Column>,
    /// Left out when there is nothing to say.
    #[serde(default)]
    rows: Vec<Vec<Value>>,
}

#[derive(Deserialize)]
struct Column {
    name: String,
}

/// Videos to ask for at once, for a period of so many days.
pub fn videos_per_report(from: Date, to: Date) -> usize {
    let days = from.duration_until(to).as_hours() / 24 + 1;
    let days = usize::try_from(days).unwrap_or(1).max(1);
    (MAX_ROWS / days).clamp(1, MAX_VIDEOS)
}

impl Report {
    pub fn into_gains(self) -> CoreResult<Vec<RemoteGain>> {
        let column = |name: &str| {
            let position = self
                .column_headers
                .iter()
                .position(|column| column.name == name);
            position.ok_or_else(unexpected)
        };
        let (video, day) = (column("video")?, column("day")?);
        let (views, likes, comments) = (column("views")?, column("likes")?, column("comments")?);
        let read = |row: &Vec<Value>| {
            let text = |position: usize| row.get(position).and_then(Value::as_str);
            let count = |position: usize| row.get(position).and_then(whole);
            Some(RemoteGain {
                external_id: text(video)?.to_owned(),
                day: text(day)?.parse().ok()?,
                counts: VideoCounts {
                    views: count(views),
                    likes: count(likes),
                    comments: count(comments),
                },
            })
        };
        self.rows
            .iter()
            .map(|row| read(row).ok_or_else(unexpected))
            .collect()
    }
}

/// The documentation shows counts with a decimal point. One that goes down, when likes are taken
/// back, cannot be told.
fn whole(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_f64()?.to_string().parse().ok())
}

fn unexpected() -> CoreError {
    CoreError::PlatformUnavailable("unexpected report of YouTube Analytics".to_owned())
}
