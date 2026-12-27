//! The UI parses these strings: their format is part of the IPC contract.

use jiff::Timestamp;
use jiff::civil::Date;
use serde_json::json;

use super::{ActivityItem, ActivityKind, ActivitySubject, AlertTrigger, DayPoint, Metric, ModRef};

#[test]
fn instants_are_rfc_3339_in_utc_and_days_are_iso_dates() {
    let day: Date = "2026-03-09".parse().unwrap();
    let occurred_at: Timestamp = "2026-03-10T14:05:06+02:00".parse().unwrap();
    let item = ActivityItem {
        id: 7,
        occurred_at,
        read: false,
        subject: ActivitySubject::Mod(ModRef {
            uid: "7318624000001".to_owned(),
            name: "Some Mod".to_owned(),
            game_name: "Some Game".to_owned(),
            url: "https://www.nexusmods.com/somegame/mods/1".to_owned(),
            thumbnail_url: None,
            adult_content: true,
        }),
        kind: ActivityKind::AlertTriggered {
            trigger: AlertTrigger::DailyGain {
                metric: Metric::Downloads,
                threshold: 5,
            },
            value: 12,
            since: Some(day),
        },
    };
    let expected = json!({
        "id": 7,
        "occurredAt": "2026-03-10T12:05:06Z",
        "read": false,
        "mod": {
            "uid": "7318624000001",
            "name": "Some Mod",
            "gameName": "Some Game",
            "url": "https://www.nexusmods.com/somegame/mods/1",
            "thumbnailUrl": null,
            "adultContent": true
        },
        "kind": {
            "type": "alertTriggered",
            "trigger": { "type": "dailyGain", "metric": "downloads", "threshold": 5 },
            "value": 12,
            "since": "2026-03-09"
        }
    });
    assert_eq!(serde_json::to_value(&item).unwrap(), expected);
    assert_eq!(
        serde_json::from_value::<ActivityItem>(expected).unwrap(),
        item
    );

    let point = DayPoint {
        day,
        downloads: None,
        endorsements: Some(1),
    };
    assert_eq!(
        serde_json::to_value(point).unwrap(),
        json!({ "day": "2026-03-09", "downloads": null, "endorsements": 1 })
    );
}
