use serde_json::json;

use super::NexusApi;
use super::client_tests::{UID, answering, data, endorsed, variables};
use crate::error::CoreError;

#[tokio::test]
async fn reads_one_page_of_months_oldest_first() {
    let (server, client) = answering(data(&json!({ "user": { "modAnalyticsByMonth": {
        "nodes": [
            { "month": 1, "year": 2026, "totalDownloads": "9007199254740993",
              "uniqueDownloads": "12" },
            { "month": 12, "year": 2025, "totalDownloads": "4", "uniqueDownloads": "3" }
        ],
        "pageInfo": { "hasNextPage": true }
    } } })))
    .await;
    let page = client.monthly_downloads(101, 3).await.unwrap();
    assert_eq!((page.months[0].year, page.months[0].month), (2025, 12));
    assert_eq!(page.months[1].downloads, 9_007_199_254_740_993);
    assert!(page.has_older);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(variables(&requests[0])["page"], 3);
}

/// Taken for an empty history, it would be the last answer ever asked for.
#[tokio::test]
async fn an_unknown_member_is_an_error_rather_than_an_empty_history() {
    let (_server, client) = answering(data(&json!({ "user": null }))).await;
    let error = client.monthly_downloads(101, 1).await.unwrap_err();
    assert!(matches!(error, CoreError::NexusUnavailable(_)));
}

/// The cut happens in the middle of a page: what it left out must still be reachable.
#[tokio::test]
async fn the_history_resumes_where_the_first_fetch_was_cut() {
    let (_server, client) = endorsed(7, 2).await;
    let since = "2026-01-05T00:00:00Z".parse().unwrap();
    let latest = client.latest_endorsements(UID, since).await.unwrap();
    let mut known: Vec<u32> = latest.items.iter().map(|item| item.member_id).collect();
    assert_eq!(known, [4, 5, 6]);

    let mut cursor = latest.history_cursor;
    while let Some(before) = cursor {
        let page = client
            .endorsements_before(UID, Some(&before))
            .await
            .unwrap();
        assert_eq!(page.oldest_at, Some(page.items[0].endorsed_at));
        known.extend(page.items.iter().map(|item| item.member_id));
        cursor = page.older;
    }
    known.sort_unstable();
    known.dedup();
    assert_eq!(known, [0, 1, 2, 3, 4, 5, 6]);
}

#[tokio::test]
async fn the_history_starts_from_the_latest_endorsement_without_a_cursor() {
    let (_server, client) = endorsed(3, 2).await;
    let page = client.endorsements_before(UID, None).await.unwrap();
    let members: Vec<u32> = page.items.iter().map(|item| item.member_id).collect();
    assert_eq!(members, [1, 2]);
    assert_eq!(page.older.as_deref(), Some("1"));
}

/// Nobody can be named for a deleted account, but its endorsement still tells how far the page goes.
#[tokio::test]
async fn a_deleted_member_still_dates_the_page() {
    let (_server, client) = answering(data(&json!({ "modEndorsers": {
        "edges": [
            { "endorsedAt": "2026-01-01T00:00:00Z", "node": null },
            { "endorsedAt": "2026-01-02T00:00:00Z",
              "node": { "name": "Member", "memberId": 1, "avatar": null } }
        ],
        "pageInfo": { "hasNextPage": false, "hasPreviousPage": false,
                      "startCursor": "0", "endCursor": "1" }
    } })))
    .await;
    let page = client.endorsements_before(UID, None).await.unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(
        page.oldest_at,
        Some("2026-01-01T00:00:00Z".parse().unwrap())
    );
    assert_eq!(page.older, None);
}

#[tokio::test]
async fn a_history_that_does_not_progress_is_a_failure() {
    let (_server, client) = answering(data(&json!({ "modEndorsers": {
        "edges": [],
        "pageInfo": { "hasNextPage": false, "hasPreviousPage": true,
                      "startCursor": "4", "endCursor": "4" }
    } })))
    .await;
    assert!(client.endorsements_before(UID, Some("4")).await.is_err());
}
