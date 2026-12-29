# Development guide

Recipes for the usual changes. [CONTRIBUTING.md](../CONTRIBUTING.md) covers the setup, the checks and the conventions;
[architecture.md](architecture.md) explains the layers.

## Find your way

| Folder | Content |
|---|---|
| `crates/core/src/domain` | Types shared with the interface |
| `crates/core/src/nexus` | GraphQL client, behind the `NexusApi` trait |
| `crates/core/src/profiles` | List of profiles: opening, adding, removing, finding it again, taking over an earlier database |
| `crates/core/src/scheduling` | Which profile is synchronised and which channel is read, and when |
| `crates/core/src/platforms` | Clients of the video platforms, and the accesses that the user gives to them |
| `crates/core/src/videos` | Reading, comparing and recording the videos of a channel; suggested mods |
| `crates/core/src/agent.rs` | What an agent may read and change |
| `crates/core/src/sync` | Reading, comparing and recording a synchronisation |
| `crates/core/src/storage` | Tables, one file each, and migrations |
| `crates/core/src/queries` | What the screens read |
| `crates/core/src/alerts` | Alert rules |
| `src-tauri/src` | Commands, timer, tray, notifications, credential store, MCP server |
| `src/app/core` | Bridge to Rust, state stores, languages, formats |
| `src/app/shared` | Components without business knowledge |
| `src/app/features` | One folder per screen |
| `src/testing` | In-memory replacement of the Rust side |

## What happens during a synchronisation

```mermaid
sequenceDiagram
    participant S as Timer, events (src-tauri)
    participant K as SyncCoordinator (crates/core)
    participant C as StatsService of a profile
    participant N as Nexus Mods API
    participant D as SQLite
    participant U as Interface (src)
    S->>K: tick
    K->>K: which profile is due
    K-->>S: status
    S->>U: sync-status-changed
    K->>C: sync
    C->>N: account and public mods
    C->>N: new endorsements of the mods that moved
    C->>D: one transaction: counters, endorsements, activity, alerts
    C-->>K: report and notices
    K-->>S: data changed, notices
    S->>S: system notifications
    S->>U: data-changed
    U->>C: reload the open screen
```

## Run the app beside the installed one

`npm run app:dev` runs a test version, `Nexus Stats Desktop Test`: it has its own data folder and accesses, and never
starts with the system. `npm run app:test` builds it optimised, without an installer, in `target/release`. Never run
`npx tauri dev`: it would open, and migrate, the data of the installed version.

To try it on real data, quit the installed app and copy its folder to `io.github.lindecker-charles.nexus-stats.test`.

## Try the MCP server

```sh
npx @modelcontextprotocol/inspector target/debug/nexus-stats-desktop --mcp
```

It reads the data of the version it was built as: use the one that `npm run app:dev` built. Start the app once before,
since the server creates nothing.

## Work on the interface alone

`npm start` serves it with sample data. `?scenario=` picks a state: `default`, `onboarding`, `empty`, `error`,
`offline`, `first-day`, `edge-cases`, `two-profiles` or `ten-profiles`, where the last one cannot be read. For the
videos: `no-platform`, `access-lost`, `access-refused` and `first-reading-failed`. The accounts to search for are
`LanternSmith` and `PewterHeron`. The sample data lives in `src/testing/fake` and never ships: a build that contained it
would be a bug.

## Read a real account from the command line

```sh
cargo run -p nexus-stats-core --example live_sync -- <username or profile URL>
```

It uses the real API and a temporary folder. Tests never do: they use `wiremock` or an in-memory `NexusApi`.

To know whether Google accepts a YouTube client, without giving any consent, set `YOUTUBE_CLIENT_ID` and
`YOUTUBE_CLIENT_SECRET`, then run the example below. `invalid_grant` means that the client and its secret are right.

```sh
cargo run -p nexus-stats-core --example youtube_client
```

## Add a command

1. Write the logic and its tests in `crates/core`, and expose it on `StatsService`, or on `Profiles` when it is not
   about one account.
2. Put the types it returns in `crates/core/src/domain`, with `#[ts(export)]`.
3. Run `cargo test -p nexus-stats-core` to generate the TypeScript types. Commit them.
4. Declare the command in `src-tauri/src/commands.rs`, or in a file of its folder, and register it in its `handler`.
   About statistics, it takes the `member_id` of the profile.
5. Add it to `NexusStatsApi`, `TauriNexusStatsApi` and its spec, and to `FakeNexusStatsApi`.
6. List it in [architecture.md](architecture.md#ipc-contract).

## Add a text

Add the key to `src/app/core/i18n/en.json` **and** `fr.json`. Keys are typed, so a typo fails the build. Placeholders
are flat, such as `{{count}}`; nothing else is filled. Notifications are written in
`src-tauri/src/notifications/messages.rs`.

## Change the database

Add a file to `crates/core/src/storage/migrations` and list it in `migrations.rs`. Never edit a migration that was
released. Migrations run in a transaction when the app starts; an older app refuses a newer database.

## Load data in a screen

Create a store on top of `apiResource`: it reloads when data or the day changes, ignores late answers and keeps the
previous data while refreshing. Load it in `ionViewWillEnter`.

## Third-party licenses

`npm run licenses` writes the notices of everything that ships into `target/third-party-licenses.txt`. The release
workflow adds that file to the installers. `cargo deny check` refuses a license that is not allowed in `deny.toml`.

## Signed updates

Dispatch **Release** from main after merging the version bump. Tag runs only build packages.
The protected nsd-release environment is restricted to main. It supplies the private key only
to the signing step. Builds never receive it. Keep the corresponding public key in the desktop
configuration. Never rotate it without planning how existing installations will establish trust.
Check the draft, its platform mappings in latest.json and its SHA256SUMS before publication.
The updater verifies the version in the signed comment of each installer. This does not replace
Authenticode or Apple notarization.

## Debug

- In `npm run app:dev`, right-click the window and choose *Inspect* to open the developer tools.
- Logs go to the terminal and to the folder given in the [user guide](user-guide.md#troubleshooting).
- The database is a plain SQLite file. Work on a copy, or quit the app first.

## Android APK

Use JDK 21, the Android SDK (platform 37 and build tools 36), and NDK r28c. Set `JAVA_HOME`,
`ANDROID_HOME` and `NDK_HOME`. After `npm ci`, run `rustup target add aarch64-linux-android x86_64-linux-android`
and `npm run android:build`. This regenerates the Gradle project and installs the private Keystore plugin.
The APK under `src-tauri/gen/android/app/build/outputs/apk/universal/release/` is unsigned.
Only the protected draft release job signs and verifies it before computing SHA256SUMS.
