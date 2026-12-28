use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, header, method};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::{EndorsementBatch, NexusApi, NexusClient};
use crate::error::CoreError;

pub(super) const UID: &str = "7318624000001";

fn client(server: &MockServer) -> NexusClient {
    NexusClient::with_endpoint("1.2.3", &server.uri()).unwrap()
}

/// Answers every request with the same response.
pub(super) async fn answering(response: ResponseTemplate) -> (MockServer, NexusClient) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(response)
        .mount(&server)
        .await;
    let client = client(&server);
    (server, client)
}

pub(super) fn data(data: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "data": data }))
}

pub(super) fn variables(request: &Request) -> Value {
    let body: Value = serde_json::from_slice(&request.body).unwrap();
    body["variables"].clone()
}

fn mod_node(index: usize) -> Value {
    json!({
        "uid": format!("7318624{index:06}"),
        "modId": index, "name": format!("Mod {index}"), "version": "1.0",
        "downloads": 12, "endorsements": 3, "adultContent": false,
        "createdAt": "2026-01-02T03:04:05Z", "updatedAt": "2026-02-03T04:05:06Z",
        "thumbnailUrl": null, "pictureUrl": "https://example.com/picture.jpg",
        "modCategory": null,
        "game": { "name": "Some Game", "domainName": "somegame" }
    })
}

#[tokio::test]
async fn reads_an_account_and_identifies_the_application() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(header("Application-Name", "nexus-stats-desktop"))
        .and(header("Application-Version", "1.2.3"))
        .and(body_partial_json(
            json!({ "variables": { "name": "Some \"Author" } }),
        ))
        .respond_with(data(&json!({ "account": {
            "name": "Some Author", "memberId": 101, "avatar": "https://example.com/a.png",
            "modCount": 4, "uniqueModDownloads": "5000000000", "kudos": 5, "views": 6
        } })))
        .mount(&server)
        .await;
    let account = client(&server)
        .account_by_name("Some \"Author")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(account.member_id, 101);
    assert_eq!(account.nexus_status, None);
    assert_eq!(account.unique_downloads, 5_000_000_000);
    assert_eq!(
        account.profile_url,
        "https://www.nexusmods.com/profile/Some%20Author"
    );
}

#[tokio::test]
async fn reads_only_explicit_moderation_flags_by_name_and_id() {
    use crate::domain::NexusStatus::{Banned, Deleted, NotBanned};
    for (banned, deleted, expected) in [
        (Some(true), Some(false), Some(Banned)),
        (Some(false), Some(false), Some(NotBanned)),
        (Some(true), Some(true), Some(Deleted)),
        (Some(false), Some(true), Some(Deleted)),
        (None, Some(false), None),
        (Some(false), None, None),
    ] {
        let (server, api) = answering(data(&json!({"account":{
            "name":"Author","memberId":101,"modCount":0,"uniqueModDownloads":0,
            "kudos":0,"views":0,"banned": banned,"deleted": deleted
        }})))
        .await;
        for result in [
            api.account_by_name("Author").await,
            api.account_by_id(101).await,
        ] {
            assert_eq!(result.unwrap().unwrap().nexus_status, expected);
        }
        for request in server.received_requests().await.unwrap() {
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            let query = body["query"].as_str().unwrap();
            assert!(query.contains("banned") && query.contains("deleted"));
        }
    }
}

#[tokio::test]
async fn an_unknown_account_is_not_an_error() {
    let (_server, client) = answering(data(&json!({ "account": null }))).await;
    assert_eq!(client.account_by_name("nobody").await.unwrap(), None);
    assert_eq!(client.account_by_id(1).await.unwrap(), None);
}

#[tokio::test]
async fn any_graphql_error_is_a_failure_even_with_data() {
    for body in [
        json!({ "errors": [{ "message": "boom" }] }),
        json!({ "data": { "account": null }, "errors": [{ "message": "boom" }] }),
        json!({ "data": null }),
        json!({ "data": { "account": 12 } }),
    ] {
        let response = ResponseTemplate::new(200).set_body_json(&body);
        let (_server, client) = answering(response).await;
        let result = client.account_by_id(1).await;
        assert!(
            matches!(result, Err(CoreError::NexusUnavailable(_))),
            "{body}"
        );
    }
}

#[tokio::test]
async fn maps_http_failures() {
    let limited = ResponseTemplate::new(429).insert_header("Retry-After", "90");
    let (_server, client) = answering(limited).await;
    assert!(matches!(
        client.mods_of(1).await,
        Err(CoreError::RateLimited {
            retry_after_secs: Some(90)
        })
    ));

    for response in [
        ResponseTemplate::new(503),
        ResponseTemplate::new(403),
        ResponseTemplate::new(200).set_body_string("<html>maintenance</html>"),
    ] {
        let (_server, client) = answering(response).await;
        assert!(matches!(
            client.mods_of(1).await,
            Err(CoreError::NexusUnavailable(_))
        ));
    }

    let unreachable = NexusClient::with_endpoint("1.2.3", "http://127.0.0.1:1").unwrap();
    assert!(matches!(
        unreachable.mods_of(1).await,
        Err(CoreError::Network(_))
    ));
}

/// Serves mods 80 per page at most, whatever the client asks for.
async fn listing(announced: usize, available: usize) -> (MockServer, NexusClient) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(move |request: &Request| {
            let offset = usize::try_from(variables(request)["offset"].as_u64().unwrap()).unwrap();
            let nodes: Vec<_> = (offset..available.min(offset + 80)).map(mod_node).collect();
            data(&json!({ "mods": { "totalCount": announced, "nodes": nodes } }))
        })
        .mount(&server)
        .await;
    let client = client(&server);
    (server, client)
}

#[tokio::test]
async fn follows_the_pages_of_mods() {
    let (server, client) = listing(170, 170).await;
    let mods = client.mods_of(101).await.unwrap();
    assert_eq!(mods.len(), 170);
    assert_eq!(mods[169].mod_id, 169);
    assert_eq!(mods[0].category, None);
    assert_eq!(
        mods[0].thumbnail_url.as_deref(),
        Some("https://example.com/picture.jpg")
    );
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(variables(&requests[0])["memberId"], "101");
}

#[tokio::test]
async fn an_incomplete_list_of_mods_is_a_failure() {
    let (_server, client) = listing(170, 100).await;
    assert!(matches!(
        client.mods_of(101).await,
        Err(CoreError::NexusUnavailable(_))
    ));
}

#[tokio::test]
async fn an_account_can_have_no_mod() {
    let (_server, client) = listing(0, 0).await;
    assert!(client.mods_of(101).await.unwrap().is_empty());
}

/// Serves endorsements given on the first days of January 2026, one a day and `size` per page.
/// Cursors are indexes.
pub(super) async fn endorsed(count: usize, size: usize) -> (MockServer, NexusClient) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(move |request: &Request| {
            let asked = variables(request);
            let index = |name: &str| asked[name].as_str().map(|c| c.parse::<usize>().unwrap());
            let (start, end) = if let Some(after) = index("after") {
                (after + 1, count.min(after + 1 + size))
            } else {
                let end = index("before").unwrap_or(count);
                (end.saturating_sub(size), end)
            };
            let edges: Vec<_> = (start..end)
                .map(|i| {
                    json!({
                        "endorsedAt": format!("2026-01-{:02}T00:00:00Z", i + 1),
                        "node": { "name": format!("Member {i}"), "memberId": i, "avatar": null }
                    })
                })
                .collect();
            let cursor = |i: usize| (start < end).then(|| i.to_string());
            data(&json!({ "modEndorsers": {
                "edges": edges,
                "pageInfo": {
                    "hasNextPage": end < count, "hasPreviousPage": start > 0,
                    "startCursor": cursor(start), "endCursor": cursor(end.saturating_sub(1))
                }
            } }))
        })
        .mount(&server)
        .await;
    let client = client(&server);
    (server, client)
}

#[tokio::test]
async fn walks_back_through_the_endorsements_up_to_a_date() {
    let cases = [
        ("2026-01-04T00:00:00Z", vec![3, 4, 5, 6], true, 3),
        ("2026-01-01T00:00:00Z", vec![0, 1, 2, 3, 4, 5, 6], false, 4),
        ("2026-02-01T00:00:00Z", vec![], true, 1),
    ];
    for (since, members, truncated, requests) in cases {
        let (server, client) = endorsed(7, 2).await;
        let batch = client
            .latest_endorsements(UID, since.parse().unwrap())
            .await
            .unwrap();
        let received: Vec<_> = batch.items.iter().map(|item| item.member_id).collect();
        assert_eq!(received, members, "{since}");
        assert_eq!(batch.truncated, truncated, "{since}");
        assert_eq!(batch.cursor.as_deref(), Some("6"), "{since}");
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            requests,
            "{since}"
        );
    }
}

#[tokio::test]
async fn a_mod_without_endorsement_has_no_cursor() {
    let (_server, client) = endorsed(0, 2).await;
    let since = "2026-01-01T00:00:00Z".parse().unwrap();
    let batch = client.latest_endorsements(UID, since).await.unwrap();
    assert_eq!(batch, EndorsementBatch::default());
}

#[tokio::test]
async fn resumes_after_a_cursor() {
    let (_server, client) = endorsed(6, 2).await;
    let batch = client.endorsements_after(UID, "0").await.unwrap();
    assert_eq!(batch.items.len(), 5);
    assert_eq!(batch.cursor.as_deref(), Some("5"));

    let nothing_new = client.endorsements_after(UID, "5").await.unwrap();
    assert!(nothing_new.items.is_empty());
    assert_eq!(nothing_new.cursor.as_deref(), Some("5"));
}

#[tokio::test]
async fn stops_when_the_pagination_does_not_progress() {
    let (_server, client) = answering(data(&json!({ "modEndorsers": {
        "edges": [],
        "pageInfo": { "hasNextPage": true, "hasPreviousPage": true,
                      "startCursor": null, "endCursor": null }
    } })))
    .await;
    let since = "2026-01-01T00:00:00Z".parse().unwrap();
    assert!(client.latest_endorsements(UID, since).await.is_err());
    assert!(client.endorsements_after(UID, "0").await.is_err());
}
