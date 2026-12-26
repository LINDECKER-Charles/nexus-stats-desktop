# 4. One database per profile

Status: accepted (2026-12-26)

## Context

Some authors publish under several Nexus Mods accounts. The app has to follow them side by side, each with its own
figures, activity and alerts. Until now a single SQLite file held one account and the settings, and every query relied
on there being only one.

Removing an account must erase what was recorded about it, and an existing file must keep its history: past daily
downloads cannot be read again.

## Decision

- Each profile has its own file, `profiles/<member id>.db`. The schema, the queries and `StatsService` still know a
  single account.
- `app.db` holds what is shared: the list of profiles, the one on screen and the settings. It changes before the files
  do, and keeps track of those still to erase.
- That list is only an index. Each file names its own account, so a list that is lost is built again from the files. A
  file is erased when its erasure was asked for, and in no other case.
- The former `nexus-stats.db` becomes the file of its profile. It is moved, not copied.
- One synchronisation runs at a time. The rate limit and the requests for older statistics are shared.
- Ten profiles at most.

## Alternatives

- **One database with an account column.** A single file and transactions across profiles. But every query, index and
  cursor would have to name the account, and a forgotten filter would silently mix two authors. Removing a profile would
  leave free pages to clean up.
- **One folder per profile, settings included.** Simpler to move, but changing the language or the interval would have
  to be done in each.
- **A view of all the profiles together.** Not needed to follow them; it can be built on top by reading each file.

## Consequences

- Isolation does not depend on the queries. Erasing a profile is deleting its files.
- A damaged file only affects its profile. A damaged `app.db` is renamed, never deleted: the profiles come back, the
  settings return to their defaults.
- A file placed by hand in `profiles` is followed from the next start.
- No transaction spans `app.db` and a profile. Each operation is ordered so that an interruption can be resumed, and is
  tested that way.
- Windows refuses to delete an open file. Databases are closed first, and what resists is erased at the next start.
- Databases are opened when they are needed: a locked one neither delays the start nor stays out of reach.
- With many profiles, the history of each one takes longer to complete.
