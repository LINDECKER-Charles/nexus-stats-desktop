//! Videos of the channels, followed or not.

use rusqlite::Row;

use crate::domain::VideoRef;

/// Expects the columns of `videos` under the names given by the activity feed.
pub fn reference_from_row(row: &Row<'_>, id: i64) -> rusqlite::Result<VideoRef> {
    Ok(VideoRef {
        id,
        platform: row.get("platform")?,
        url: row.get("video_url")?,
        title: row.get("title")?,
        thumbnail_url: row.get("video_thumbnail_url")?,
    })
}
