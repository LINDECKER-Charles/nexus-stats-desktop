# Architecture

```
┌──────────────────────── Tauri 2 (desktop today, Android / iOS later) ────────────────────────┐
│                                                                                              │
│  src/  Angular 22 + Ionic 9                src-tauri/  application shell                     │
│  ┌──────────────────────────┐   invoke    ┌──────────────────────────────┐                   │
│  │ pages ─► stores ─► bridge │ ──────────► │ commands, scheduler, tray,   │                   │
│  │        (signals)  (IPC)   │ ◄────────── │ notifications                │                   │
│  └──────────────────────────┘   events    └──────────────┬───────────────┘                   │
│                                                          ▼                                   │
│                                           crates/core/  domain, no Tauri                     │
│                                           ┌──────────────────────────────┐                   │
│                                           │ StatsService                 │                   │
│                                           │  ├─ nexus/    GraphQL client │ ──► api.nexusmods │
│                                           │  ├─ storage/  SQLite         │                   │
│                                           │  ├─ sync/     diff, backfill │                   │
│                                           │  └─ alerts/   rule engine    │                   │
│                                           └──────────────────────────────┘                   │
└──────────────────────────────────────────────────────────────────────────────────────────────┘
```

| Layer | Knows about | Must not know about |
|---|---|---|
| `crates/core` | Nexus Mods, SQLite, statistics, alert rules | Tauri, windows, languages |
| `src-tauri` | Tauri, system integration, `StatsService` | SQL, GraphQL |
| `src` | `NexusStatsApi` (the bridge) and the generated types | Tauri (outside `core/ipc`), the network |

The UI makes no network request except loading images from Nexus Mods' CDN: the content security
policy enforces it.

## IPC contract

Types live in `crates/core/src/domain` and are generated in `src/app/core/ipc/bindings` by
`cargo test -p nexus-stats-core`. CI fails when the generated files are stale.

Commands: `bootstrap`, `find_account`, `track_account`, `untrack_account`, `dashboard`,
`daily_summary`, `mods`, `mod_detail`, `activity`, `mark_activity_read`, `alert_rules`,
`save_alert_rule`, `delete_alert_rule`, `update_settings`, `send_test_notification`, `sync_now`.
They reject with an `IpcError { code, message }`.

Events: `sync-status-changed` (`SyncStatus`) and `data-changed` (no payload).

## How a synchronisation works

1. Fetch the account and all its public mods (80 per page). One or two requests for most authors.
2. Compare each mod with the stored counters. For the ones whose endorsement count moved, fetch the
   endorsements given after the last known cursor.
3. In a single transaction: update the counters and the row of the day, insert the endorsements and
   the activity items, evaluate the alert rules.
4. Return a report and the notices to display. The shell turns them into system notifications.

A failed synchronisation writes nothing. The scheduler retries with an exponential back-off and
honours the `Retry-After` of a rate limit, up to a day.

## How gains are computed

**Downloads** are a counter that Nexus Mods exposes without history, so the app diffs its own
observations. Each mod has one row per observed local day, holding the counter when the day opened
and when it was last seen. The opening value is the last one seen on a previous day, or the first
observation ever for a mod the app discovers. A mod created since the last look opens at zero, so
its first downloads count. When the app was off for several days, the gain is attributed to the day
it came back, and the summary says since when. A day without any reading has unknown downloads,
not zero: the UI shows a dash.

**Endorsements** come with their author and exact time. Gains per day are counted from those, which
makes them accurate even for days the app did not run. The first synchronisation loads the last
30 days.

Days are the user's local calendar days; instants are stored in UTC.

## Known limits

- Hidden, unpublished and moderated mods are not visible without authentication, so they are not
  tracked.
- Unique downloads are published for the whole account only, not per mod.
- Endorsements are read when the counter of a mod moves. One withdrawal and one new endorsement
  between two synchronisations cancel out: the new one shows up at the next move of the counter.
- Nexus Mods refreshes its counters in batches: a download can take a while to show up.

## Decisions

See [`docs/adr`](adr).
