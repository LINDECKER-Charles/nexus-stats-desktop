//! Titles of the platforms that have none, or leave them empty.

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// Long enough to tell videos apart in a list.
const MAX_TITLE_LENGTH: usize = 100;

/// The first line of the caption, else the platform and the day.
pub(super) fn title(platform: &str, caption: &str, published_at: Timestamp) -> String {
    let line = caption.lines().map(str::trim).find(|line| !line.is_empty());
    let Some(line) = line else {
        let day = published_at.to_zoned_datetime(TimeZone::UTC).date();
        return format!("{platform}, {day}");
    };
    if line.chars().count() <= MAX_TITLE_LENGTH {
        return line.to_owned();
    }
    let cut: String = line.chars().take(MAX_TITLE_LENGTH - 1).collect();
    format!("{}…", cut.trim_end())
}
