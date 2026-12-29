# Nexus Stats Desktop

[![CI](https://github.com/LINDECKER-Charles/nexus-stats-desktop/actions/workflows/ci.yml/badge.svg)](https://github.com/LINDECKER-Charles/nexus-stats-desktop/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/LINDECKER-Charles/nexus-stats-desktop)](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/latest)

**English** | [Français](README.fr.md)

A desktop app that follows the downloads and endorsements of a Nexus Mods author's mods, the kudos and views of the
profile, sums up each day and alerts you when something happens. A username is all it needs: no API key, no login.
Videos are optional, and read with an access that you create and can withdraw.

> Unofficial project. Not affiliated with, endorsed by or sponsored by Nexus Mods; names and trademarks belong to
> their owners.

![Dashboard](docs/screenshots/dashboard.png)

| Analytics | Mods |
|---|---|
| ![Analytics](docs/screenshots/analytics.png) | ![Mods](docs/screenshots/mods.png) |

| Videos | Linking them to the mods |
|---|---|
| ![Videos](docs/screenshots/videos.png) | ![Linking the videos](docs/screenshots/videos-link.png) |

| Several profiles | Alerts |
|---|---|
| ![Profiles menu](docs/screenshots/profiles.png) | ![Alerts](docs/screenshots/alerts.png) |

These screens show sample data.

## Features

- Set up from a username or a profile URL.
- Several profiles side by side, each with its own figures, activity and alerts.
- Dashboard: account totals, today's gains, recent history and monthly downloads.
- Kudos and profile views: gain of the day, comparison with the day before and last 30 days.
- Daily summary: what each mod and the profile gained, day by day.
- Analytics over any period, for all mods, a game or a selection: trends, comparisons, breakdown, endorsement habits,
  before and after each update.
- Per-mod history and latest endorsements.
- YouTube and TikTok videos about your mods: connect your own account, pick the videos, link them to
  your mods, and follow their views, likes and comments.
- Activity feed: endorsements, mods published or updated, likes and comments on your videos, alerts.
- Alert rules, for one mod or all of them: new endorsement, daily gain, total reached, milestones. Others watch
  the likes and comments of your videos.
- System notifications and an optional daily digest.
- Automatic refresh (every 30 minutes by default), system tray, start with the system.
- An MCP server, so that an agent can link the videos to the mods for you.
- English and French.

## Install

For phones, see [Android](#android).

Download the installer for your system from the
[Releases](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases) page: Windows (`.exe`), macOS
(universal `.dmg`) or Linux (`.AppImage`, `.deb`, `.rpm`). Each release has a `SHA256SUMS` file.

**The installers are not signed by a registered publisher**, so your system will warn you:

- **Windows**: SmartScreen shows "Windows protected your PC" with an unknown publisher. Choose *More info*, then
  *Run anyway*.
- **macOS**: the app is only ad-hoc signed and not notarized, so Gatekeeper refuses the first launch because it cannot
  verify the developer. Open *System Settings > Privacy & Security* and choose *Open Anyway*.

Only do this for a file downloaded from this repository. If you would rather not, [build it yourself](#development).

## Desktop updates

At startup and every six hours, the app checks GitHub Releases. A download button appears next to
the cloud only for a newer stable release. Confirm to download the matching package. The app checks
its signature and version before installation. On Linux you may need to authorize the package manager.

## Privacy

- Data stays on this computer by default. There is no telemetry.
- For optional sync, use the cloud button to open the private portal. Enroll an authenticator, then
  create a separate pairing code for each PC. Only the administrator can create accounts. Paired PCs
  share followed Nexus profiles, public history and the collection interval. One PC collects on
  schedule. The server takes over when all paired computers are offline.
- The app talks to Nexus Mods: its public API (`api.nexusmods.com`) for figures and its CDN for images. As the
  API policy asks, requests carry the application name and version.
- YouTube and TikTok connections use the system credential store by default. The administrator
  can authorize sharing at pairing time. Pair the already connected PC first. The server verifies
  the channel and encrypts the refresh token. Approved PCs receive short-lived access tokens.
  Approved PCs also share video history, selections, mod links and read status. Open the daily
  summary and switch between Mods and Videos to see results by mod and platform.
- Links you click open in your browser.

What is stored, where, and how to erase it: [PRIVACY.md](PRIVACY.md).

## Development

Requirements: stable Rust (1.95 or newer), Node.js 22.22.2 or newer, npm (version pinned in `package.json`) and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) of your system.

```sh
npm ci
npm run app:dev    # desktop app with live reload, on data of its own
npm start          # UI alone in a browser, on sample data
npx tauri build    # installers
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the tests and conventions.

## Architecture

A Rust crate (`crates/core`) holds the domain: Nexus Mods client, SQLite storage, synchronisation and alert rules.
A Tauri 2 shell (`src-tauri`) adds scheduling, tray and notifications; the UI (`src`) is Angular 22 with Ionic 9 and
reaches them through a typed bridge. Details: [docs/architecture.md](docs/architecture.md).

## Known limits

- The macOS and Linux versions are built automatically but have not been tried on a real desktop yet. Reports are
  welcome.
- Hidden, unpublished and moderated mods are not visible without authentication, so they are not tracked.
- Unique downloads are published for the whole account only, not per mod.
- Posts are not followed: neither API of Nexus Mods gives their number, even signed in.
  [Why](docs/adr/0008-hide-the-posts.md).
- The API has no history of downloads: yours starts when you start using the app. If the app was off for several days,
  the gain is counted on the day it came back. [Why not read it from the website](docs/adr/0003-stay-within-the-api.md).
- The first synchronisation loads the last 30 days of endorsements. Older ones follow, a few pages at a time.
- Nexus Mods refreshes its counters in batches, so a download can take a while to show up.
- On Linux desktops without tray icons (GNOME without an extension), closing the window quits the app instead of keeping
  it in the background.
- The public API is not versioned: a change on Nexus Mods' side can break the app until it is updated.

## Android

Download the [64-bit Android APK](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/latest) on your phone (ARM64 or x86-64).
Open the file to install it. For updates, install the new APK over the previous version.

If your PC is already paired, tap the cloud on the welcome screen and choose **Open website**.
Generate a new code in the same account and paste it into the app within five minutes.
Keep the app open during the first sync. Android may suspend background updates.

## Documentation and community

- **Use it**: [user guide](docs/user-guide.md) · [privacy](PRIVACY.md) · [support](SUPPORT.md)
- **Take part**: [contributing](CONTRIBUTING.md) · [development guide](docs/development.md) ·
  [code of conduct](CODE_OF_CONDUCT.md) · [governance](GOVERNANCE.md)
- **Follow it**: [roadmap](ROADMAP.md) · [changelog](CHANGELOG.md) · [security policy](SECURITY.md)

Everything else is in the [documentation index](docs/README.md).

## License

[MIT](LICENSE). The installers include the notices of the third-party software they contain.
