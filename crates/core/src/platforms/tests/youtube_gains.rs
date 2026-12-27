use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, Request};

use super::support::{ACCESS_TOKEN, Stage, google_error, ok, secret};
use crate::domain::{Platform, VideoCounts};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteGain};
use crate::tests::support::day;

async fn gains(
    stage: &Stage,
    ids: &[String],
    from: &str,
    to: &str,
) -> CoreResult<Option<Vec<RemoteGain>>> {
    let reader = stage.accesses.reader(Platform::Youtube);
    let token = secret(ACCESS_TOKEN);
    reader.gains(&token, ids, day(from), day(to)).await
}

fn ids(count: usize) -> Vec<String> {
    (0..count).map(|index| format!("v{index}")).collect()
}

#[tokio::test]
async fn reads_the_gains_whatever_the_order_of_the_columns() {
    let stage = Stage::new().await;
    let report = json!({
        "columnHeaders": [
            { "name": "day" }, { "name": "video" }, { "name": "comments" },
            { "name": "views" }, { "name": "likes" }
        ],
        "rows": [["2026-03-01", "v0", 1, 20, 3], ["2026-03-02", "v1", 0.0, 5.0, -1]]
    });
    Mock::given(method("GET"))
        .and(path("/analytics/reports"))
        .and(query_param("ids", "channel==MINE"))
        .and(query_param("filters", "video==v0,v1"))
        .and(query_param("dimensions", "video,day"))
        .and(query_param("metrics", "views,likes,comments"))
        .and(query_param("startDate", "2026-03-01"))
        .and(query_param("endDate", "2026-03-07"))
        .respond_with(ok(&report))
        .mount(&stage.server)
        .await;
    let gains = gains(&stage, &ids(2), "2026-03-01", "2026-03-07").await;
    let gain = |id: &str, date: &str, views, likes, comments| RemoteGain {
        external_id: id.to_owned(),
        day: day(date),
        counts: VideoCounts {
            views: Some(views),
            likes,
            comments: Some(comments),
        },
    };
    let expected = [
        gain("v0", "2026-03-01", 20, Some(3), 1),
        gain("v1", "2026-03-02", 5, None, 0),
    ];
    assert_eq!(gains.unwrap().unwrap(), expected);
}

#[tokio::test]
async fn splits_long_requests() {
    for (count, to, sizes) in [
        (450, "2026-03-07", vec![200, 200, 50]),
        (60, "2027-02-28", vec![27, 27, 6]),
        (0, "2026-03-07", vec![]),
    ] {
        let stage = Stage::new().await;
        let headers = ["video", "day", "views", "likes", "comments"];
        let headers: Vec<_> = headers.iter().map(|name| json!({ "name": name })).collect();
        // No rows at all when there is nothing to say.
        let report = ok(&json!({ "columnHeaders": headers }));
        stage.answers("GET", "/analytics/reports", report).await;
        let gains = gains(&stage, &ids(count), "2026-03-01", to).await;
        assert_eq!(gains.unwrap(), Some(Vec::new()));
        let videos = |request: &Request| {
            let mut pairs = request.url.query_pairs();
            let filter = pairs.find(|(name, _)| name == "filters").unwrap().1;
            filter.split(',').count()
        };
        let requests = stage.requests("/analytics/reports").await;
        assert_eq!(requests.iter().map(videos).collect::<Vec<_>>(), sizes);
    }
}

#[tokio::test]
async fn names_the_api_to_enable() {
    let stage = Stage::new().await;
    let disabled = google_error(403, "accessNotConfigured");
    stage.answers("GET", "/analytics/reports", disabled).await;
    let error = gains(&stage, &ids(1), "2026-03-01", "2026-03-02").await;
    let error = error.unwrap_err();
    assert!(matches!(error, CoreError::PlatformUnavailable(_)));
    assert!(
        error.to_string().contains("'YouTube Analytics API'"),
        "{error}"
    );
}

#[tokio::test]
async fn refuses_a_report_it_does_not_understand() {
    for report in [
        json!({ "columnHeaders": [{ "name": "video" }], "rows": [] }),
        json!({
            "columnHeaders": [
                { "name": "video" }, { "name": "day" }, { "name": "views" },
                { "name": "likes" }, { "name": "comments" }
            ],
            "rows": [["v0", "someday", 1, 2, 3]]
        }),
    ] {
        let stage = Stage::new().await;
        stage
            .answers("GET", "/analytics/reports", ok(&report))
            .await;
        let error = gains(&stage, &ids(1), "2026-03-01", "2026-03-02").await;
        assert!(matches!(error, Err(CoreError::PlatformUnavailable(_))));
    }
}
