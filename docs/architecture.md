# Architecture

```
┌──────────────────────── Tauri 2 (desktop today, Android / iOS later) ────────────────────────┐
│                                                                                              │
│  src/  Angular 22 + Ionic 9                src-tauri/  application shell                     │
│  ┌──────────────────────────┐   invoke    ┌──────────────────────────────┐                   │
│  │ pages ─► stores ─► bridge │ ──────────► │ commands, timer, tray,       │                   │
│  │        (signals)  (IPC)   │ ◄────────── │ notifications                │                   │
│  └──────────────────────────┘   events    └──────────────┬───────────────┘                   │
│                                                          ▼                                   │
│                                           crates/core/  domain, no Tauri                     │
│                                           ┌──────────────────────────────┐                   │
│                                           │ Profiles, SyncCoordinator    │                   │
│                                           │  └─ StatsService, 1/profile  │                   │
│                                           │     ├─ nexus/   GraphQL      │ ──► api.nexusmods │
│                                           │     ├─ storage/ SQLite       │                   │
│                                           │     ├─ sync/    diff, history│                   │
│                                           │     └─ alerts/  rule engine  │                   │
│                                           └──────────────────────────────┘                   │
└──────────────────────────────────────────────────────────────────────────────────────────────┘
```

| Layer | Knows about | Must not know about |
|---|---|---|
| `crates/core` | Nexus Mods, SQLite, statistics, alert rules | Tauri, windows, languages |
| `src-tauri` | Tauri, system integration, `Profiles`, `SyncCoordinator` | SQL, GraphQL |
| `src` | `NexusStatsApi` (the bridge) and the generated types | Tauri (outside `core/ipc`), the network |

The UI makes no network request except loading images from Nexus Mods' CDN and thumbnails from the
platforms that are connected: the content security policy enforces it.

## IPC contract

Types live in `crates/core/src/domain` and are generated in `src/app/core/ipc/bindings` by
`cargo test -p nexus-stats-core`. CI fails when the generated files are stale.

Commands reject with an `IpcError { code, message }`.

| Commands | About |
|---|---|
| `bootstrap`, `find_account`, `update_settings`, `send_test_notification` | The application |
| `profiles`, `add_profile`, `activate_profile`, `remove_profile` | The list of profiles, which they return |
| `dashboard`, `daily_summary`, `mods`, `mod_detail`, `analytics`, `activity`, `mark_activity_read`, `alert_rules`, `save_alert_rule`, `delete_alert_rule`, `sync_now` | One profile, named by its `memberId` |
| `videos`, `video_library`, `follow_videos`, `unfollow_videos`, `video_history`, `mod_videos`, `read_videos` | The videos of a profile, named the same way |
| `connect_platform`, `disconnect_platform` | The channel of a profile on a platform, named the same way |
| `platform_access`, `cancel_connection` | What can be connected, and the connection that waits for the user |
| `record_mod_posts` | The posts typed under the mods of a profile, named the same way |

Events: `sync-status-changed` (`SyncStatusChanged`) and `data-changed` (`DataChanged`). Both carry the
`memberId` of the profile concerned, whichever is on screen.

## Profiles

Up to ten accounts are followed side by side ([decision record 4](adr/0004-one-database-per-profile.md)).

| File | Content |
|---|---|
| `app.db` | List of profiles, the one on screen, settings, files still to erase |
| `profiles/<member id>.db` | Everything about one account |

`StatsService` knows a single account and opens a single database: no query can mix two of them.
`Profiles` owns the list, and opens, adds and removes them. `app.db` always changes first and files
follow, so that an interruption is resumed at the next start:

- **Starting** erases the files marked as "to erase", then puts back on the list every
  `profiles/*.db` that is missing from it: each names its own account. A damaged `app.db` is renamed
  `app.damaged-1.db` and replaced; its profiles come back this way, its settings do not. Neither do the marks: a removed
  profile whose file resisted until then comes back too.
- **Adding** marks the files of the profile as "to erase", creates them, then lifts the mark in the
  transaction that puts the profile on the list. A file that is already there without the mark holds
  a history that cannot be read again: it is resumed.
- **Removing** takes the profile off the list and marks its files in one transaction. The running
  synchronisation is interrupted, the database closed, the files erased. A file that resists, as an
  open one does on Windows, is erased at the next start; the profile never comes back. Only an
  earlier database of the same account that is in use prevents the removal.
- **A `nexus-stats.db`** left by a version that followed one account becomes the database of its
  profile: settings and profile are copied to `app.db` in one transaction, then the file is moved.
  The next step is deduced from what is on the disk. It never replaces the database of a profile.
  One left there by an older version started again is ignored, and erased with its profile.
- **Opening** the database of a profile waits until something is asked of it, and is tried again each
  time. One that is out of reach leaves its profile on the list, in error; the others go on. An
  account missing from its own database, after a power cut, is written again from the list.

In the UI, `ActiveProfile` holds the profile on screen. Every request names it. When it changes, the
stores are emptied and the pages built again: each loads once. Dialogs close and messages go away.
An answer or an event of another profile is ignored, except to count its unread activity. A command
names the profile that was on screen when its form was opened, since two profiles have alerts with the
same numbers. Changes of profile are made one after the other: the core and the screen end on the
last one asked for. An addition waits for the network, so it holds nothing back: the list is read
again once it is made.

`add_profile` answers as soon as the account is on the list. Its dashboard opens at once and waits
for the first synchronisation, which goes on in the background and may fail like any other.

## How a synchronisation works

1. Fetch the account and all its public mods (80 per page). One or two requests for most authors.
2. Compare each mod with the stored counters. For the ones whose endorsement count moved, fetch the
   endorsements given after the last known cursor.
3. In a single transaction: update the counters and the row of the day, insert the endorsements and
   the activity items, evaluate the alert rules.
4. Return a report and the notices to display. The shell turns them into system notifications.

A failed synchronisation writes nothing. The scheduler retries with an exponential back-off and
honours the `Retry-After` of a rate limit, up to a day.

### Several profiles

`SyncCoordinator` runs one synchronisation at a time. Each profile has its own schedule and its own
back-off: one that fails does not delay the others. Among those that are due, the one whose last
attempt is the oldest goes first, once per tick. A rate limit concerns the computer, not an account:
it stops every automatic request, history included, until the delay is over, even if another
synchronisation succeeds meanwhile. One met while looking for an account counts as well.

*Refresh now* reads every profile once: asked again while it runs, it does nothing more, and it skips
a profile that was read in the meantime. The shell only provides the timers, one for the
synchronisations and one for the daily summary, and turns what it is told into events and
notifications.

### Reading the past

A successful synchronisation is followed by a separate task that completes the history: older months
first (20 per request, the most Nexus Mods returns whatever is asked), then older endorsements,
starting with the mod whose history is the shortest. All the profiles share 20 requests per
interval, that is up to 2,000 endorsements, split evenly; what a complete profile does not use goes
to the others, and refreshing them all renews them once. It stops at the first rate limit, and
leaves a profile at the first network failure. Each answer is recorded in its own transaction with
the cursor of the next one: an interruption loses at most the request in flight, and the next run
resumes there. A mod that fails is left for the next run. The synchronisation itself never waits for
this task, and does not start it when it met a rate limit itself.

A cursor that is refused is dropped, and the history of that mod is read again from its most recent
page. Refusals are counted per mod: the cursor is only dropped at the 1st, 2nd, 4th, 8th… in a row,
so that a mod that always fails costs one request per run instead of the whole budget. A refusal
cannot be told from an error of the server: a passing failure also costs a new reading.

## How gains are computed

**Downloads** are a counter that the API exposes without history, so the app diffs its own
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

**Account counters** (unique downloads, kudos, profile views) are diffed the same way, from one row
per observed day in `account_stats`. The dashboard and the daily digest read the gains of the kudos
and profile views there. The first day has no gain: it is unknown, not zero. A gain can be negative,
which the screens show and the digest leaves out.

## How the videos are read

A reading concerns one channel: a profile on a platform, reached with the access its author gave
([decision record 6](adr/0006-read-videos-with-the-access-of-their-author.md)). `crates/core/src/videos` makes it:

1. Ask `Connections` for a token, then read the channel, all its videos and, once a day, the gains of the followed ones:
   from their publication the first time, then from seven days before the last day asked, since YouTube publishes them
   late and corrects them. The database is not held meanwhile.
2. In a single transaction, check that the account and the channel are still the same, refresh the library, write the
   counters of the followed videos and the gains, evaluate the rules (`alerts/videos.rs`) and fill the activity feed.

A failure only marks the channel. Gains that fail for a passing reason do not cost the counters: they are asked again at
the next reading.

A video that is no longer listed was removed by its author. One that is followed is only erased when it stays missing
for seven days: an incomplete answer, or a video made private for a while, would otherwise cost its history.

An access that is refused, or no longer in the credential store, sets the day of the erasure: 30 days after the platform
last accepted it, as the policies of YouTube ask. Temporary failures met afterwards do not hide it. That day, the access
is tried a last time, then the channel and everything read on it are erased, and the access is forgotten. A token that
is refused is renewed first: it may only be out of date.

`VideoCoordinator` decides when. It has nothing in common with `SyncCoordinator` but the interval and the observer: one
channel at a time, each with its own back-off, without ever changing the status of a synchronisation. The accesses of a
profile are forgotten before the profile is removed, since nothing would tell afterwards that they are still there. The
client that the profiles share goes with the last channel that is read with it.

Following a video starts a reading: until then its figures are unknown.

Accesses are `Secret` values: they print as `Secret(..)`, so that neither a log nor an error can show one.

`Accesses` (`crates/core/src/platforms`) implements `Connections`. It opens the consent page in the browser, waits for
the answer on 127.0.0.1, checks the access by reading the channel, and only then stores it through `SecretStore`. Only
the refresh token and the client are stored; the tokens that read the platform stay in memory. `src-tauri` provides the
credential store of the system and the browser. YouTube and TikTok are offered: the Instagram client was never tried
with a real account.

Both are read with a consent: `Authority` follows the same flow for each, and a `Dialect` holds what sets them apart
(names of the fields, separator of the scopes, encoding of the PKCE challenge, path of the loopback, revocation).
TikTok replaces its refresh token at each use and the former one stops working: the new one is written before the token
that it brought is used, and a failure to write it fails the reading.

Counters are stored as they were read, once per day. No gain nor rate is computed from them: the UI gets the reading and
the previous one, and only adds up the videos of a group, which YouTube allows. `video_gains` holds the gains that
YouTube itself gives.

## The agent

`nexus-stats-desktop --mcp` serves an agent instead of opening the window
([decision record 7](adr/0007-let-an-agent-link-the-videos.md)). It is another process, that the agent starts and ends:

- it opens the databases for the time of a call, and never creates, migrates nor repairs one;
- it has no network and no credential store: its five tools go through `AgentDesk`, which offers nothing else;
- the running application looks at the `data_version` of its databases every two seconds, and announces `data-changed`
  when another process wrote to one.

## Posts typed by the user

Hidden in the UI since [decision record 8](adr/0008-hide-the-posts.md), behind `POSTS_SHOWN`: what follows is kept for the
day Nexus Mods gives the number.

No public access gives the posts under a mod ([decision record 5](adr/0005-figures-typed-by-the-user.md)). `mod_posts`
holds one value per local day, apart from `daily_stats`, whose rows only exist for days with a synchronisation.

- A gain is the difference with the previous value, and always comes with its day.
- A table is recorded in one transaction. A field left empty writes nothing.
- A total adds the latest known values and says how many mods have none. Mods removed from the public list are left out.

## Analytics

`analytics` takes a period (last days, last year, everything, two dates) and a scope (all mods, a
game, some mods), and returns the whole screen in one answer. `crates/core/src/queries/analytics`
loads the rows of the period with a fixed number of indexed queries, whatever the number of days or
mods, and computes everything in memory.

- A figure is either known or carries the reason why it is not. The same goes for its comparison
  with the previous period.
- A comparison only covers days that are over, against as many days just before the period. The
  figures displayed do count today, and the screen says that the comparison does not.
- A percentage of change needs a base of 20, an endorsement rate 50 downloads, a habit 30
  endorsements. Below, the difference or the reason is given instead.
- A reading covers every day since the previous one of the same mod. Mods read on the same day may
  start from different ones, so gains are kept apart by day and by origin: the bars of a chart
  always add up to the gain of the period.
- A reading that catches up several days is never the best day. Charts draw it spread over the days
  it covers, marked as an estimate; the count actually read stays in the tooltip and the table.
  Gains whose days are uncertain are ignored below 1% of the total: one small mod does not make a
  whole account incomparable.
- The average per day covers complete days: neither today nor the first day of tracking. When it
  rests on a reading that started before the period, the screen says since when.
- Days count from the first release of the selection to the day before its last mod was removed, and
  no further than the last synchronisation. Others are not missing readings.
- A mod whose endorsements are not all known, because its counter moved since or because it was
  removed before they were read, is left out of every count of endorsements, and reported. It does
  not hold back the day from which those of the other mods are known.
- An update is judged on the same number of days on each side, 3 to 7. It is a comparison: nothing
  says that the update is the cause. The 20 most recent ones are detailed, the others counted.
- Months and account counters exist for the whole account only: they do not follow the scope. The
  months do not follow the period either.

## Known limits

- Posts are only known for the days they were typed. They are left out of alerts, notifications and analytics.
- Videos are left out of analytics. Their figures start when they are followed, except the gains per day of YouTube.
- Hidden, unpublished and moderated mods are not visible without authentication, so they are not
  tracked.
- Unique downloads are published for the whole account only, not per mod.
- Endorsements are read when the counter of a mod moves. One withdrawal and one new endorsement
  between two synchronisations cancel out: the new one shows up at the next move of the counter.
- Downloads per day are unknown before the app started tracking the account, and Nexus Mods only
  publishes past months for the whole account. Monthly figures per mod require signing in.
- The endorsement history of a large account takes several synchronisations to be complete. The
  analytics screen says from which day it is known. That of a mod removed meanwhile stays partial.
- Nexus Mods refreshes its counters in batches: a download can take a while to show up.

## Decisions

See [`docs/adr`](adr).
