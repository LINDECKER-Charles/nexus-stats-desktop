use rusqlite::Connection;

use crate::domain::{ActivityFilter, ActivityPage};
use crate::error::CoreResult;
use crate::storage::activity::{self, ActivityCursor};

const PAGE: usize = 30;

/// `cursor` comes from the previous page.
pub fn page(
    conn: &Connection,
    filter: ActivityFilter,
    cursor: Option<&str>,
) -> CoreResult<ActivityPage> {
    let after = cursor.map(ActivityCursor::parse).transpose()?;
    // One more than displayed, to know whether another page follows.
    let mut items = activity::list(conn, filter, after, PAGE + 1)?;
    let has_more = items.len() > PAGE;
    items.truncate(PAGE);
    Ok(ActivityPage {
        next_cursor: items
            .last()
            .filter(|_| has_more)
            .map(|last| ActivityCursor::after(last).encode()),
        unread: activity::count_unread(conn)?,
        items,
    })
}
