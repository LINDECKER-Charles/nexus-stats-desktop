# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.8.0] - 2026-12-29

### Added

- Install Nexus Stats on Android from the signed 64-bit APK. Pair a phone with an existing
  account from the welcome screen to sync profiles, history and video activity.
- Protect Android credentials using Android Keystore and adapt the navigation and pairing
  dialog to small screens. Keep the app open during sync.

## [0.7.4] - 2026-12-29

### Changed

- Rank video activity by mod and platform for the selected day or the last 7 or 30 days.
  Expand a mod to inspect each publication. Platform totals count shared videos once.
- Prefer reported daily figures and use observed changes between comparable readings
  where needed. Distinguish incomplete periods, unknown counters and actual zeroes.

## [0.7.3] - 2026-12-28

### Added

- Show the thumbnail and platform logo with each video in the daily summary. Keep the
  platform icon and statistics visible when a thumbnail is unavailable.

## [0.7.2] - 2026-12-28

### Added

- Show the public Nexus Mods ban or deletion status beside each profile name. The last
  observation is available offline and shared between paired devices. Older clients
  can continue to sync while they upgrade.
- Label the server connection separately from the Nexus Mods profile.

## [0.7.1] - 2026-12-28

### Changed

- Check for updates in Settings and install an available version with confirmation.
  Show when the update service could not be reached.
- Show the sync account status directly on the dashboard, in the profile menu and at the top
  of Settings. The account role, paired PC count and two-factor status are visible before
  opening the cloud dialog. Keep the email inside the dialog.

## [0.7.0] - 2026-12-28

### Added

- Switch the daily summary between mods and videos grouped by mod and platform.
- See the account, two-factor status, paired devices and video sync status in the cloud menu.
- Share video selections, history, mod links and activity between authorized computers.
  Sync alert rules, read receipts, manual post counts and notification preferences.
- Show a thumbnail and platform logo on video alerts when supported. Reveal the password
  on demand and copy a pairing code from the portal.

### Fixed

- Clear the Linux launcher badge and close active profile alerts when the last item is read,
  including when read on another computer.

## [0.6.0] - 2026-12-28

### Added

- The app checks for stable releases at startup and every six hours. When a newer version is
  available, a download button appears next to the cloud. The app asks before installing and
  verifies the signed version and package.

### Fixed

- Portal sign-in, pairing and account forms retain their same-site origin for CSRF validation.

## [0.5.1] - 2026-12-28

### Added

- Administrator-controlled YouTube and TikTok sharing between paired computers.
  Existing matching connections can be transferred once. The server encrypts the grants
  and coordinates renewal. Each computer can also keep its connections local.

## [0.5.0] - 2026-12-28

### Added

- Optional private sync for public Nexus profiles, history and the collection interval.
- One scheduled collector across paired PCs with server fallback, mandatory TOTP on the portal,
  short-lived pairing codes and per-device revocation. Standalone use remains the default.

## [0.4.0] - 2026-12-28

### Added

- TikTok videos: connect the account with the client of a sandbox of your own TikTok app, then follow its public videos
  like those of YouTube. TikTok gives totals only, and thumbnails whose address is renewed at each reading.
- The daily summary has a band for Nexus Mods, then one folded line *Videos* with the views of each connected platform.
  Unfolded, each platform has its band with the views, likes, comments and followers of the followed videos. Gains of a
  platform appear only once it gives them.
- Each video of a list leads to its charts through a chart icon, from **Videos** or from the *Videos* tab of a mod.
- *Settings > Videos > Include unlisted videos*: turned off, unlisted videos are no longer read.

### Changed

- Private videos are no longer read: they leave the library like deleted ones.
- **A database opened by this version cannot be opened by 0.3.0 again.** Copy the
  [data folder](PRIVACY.md#what-the-app-stores) first if you may want to go back.
- The chart of a video says that the gains of each day come two or three days later, while it shows the values at the
  end of each day.

### Removed

- Posts are no longer shown nor typed: neither API of Nexus Mods gives their number, even signed in
  ([why](docs/adr/0008-hide-the-posts.md)). The numbers already typed are kept.

### Security

- Linux: `zbus` 5.19.1, used by three Tauri plugins, now fixes
  [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724) too.

## [0.3.0] - 2026-12-28

### Added

- Videos about the mods, from the YouTube channel of the author. Connect the channel, pick all
  the videos to follow at once, then say which mod each one is about. Views, likes and comments are then read by
  themselves, with their history ([how to connect](docs/user-guide.md#videos)).
- Alerts on videos: new likes or comments, total reached, milestones. Two rules exist from the start.
- An agent can link the videos to the mods, through an MCP server built into the app
  ([how to set it up](docs/user-guide.md#let-an-agent-link-the-videos)).
- Posts of each mod: the number shown on its page, typed by hand since the API does not give it. Total and gain on the
  page of the mod, in its chart, in the table of mods and in the daily summary.

### Changed

- On Windows, only one version can be installed: the installer removes the former one wherever it is, and the `.msi` is
  no longer published.
- Once a channel is connected, the app also contacts Google. The access is kept by the credential store of the
  system ([privacy](PRIVACY.md)).
- **A database opened by this version cannot be opened by 0.2.x again.** Copy the
  [data folder](PRIVACY.md#what-the-app-stores) first if you may want to go back.

## [0.2.1] - 2026-12-27

### Fixed

- Windows: the start with the system comes back at the next launch when the installer of a new version
  removed it. An entry turned off in the task manager stays off.

## [0.2.0] - 2026-12-27

### Added

- Daily tracking of the kudos and profile views of the account: gain of the day in the header and the
  daily summary, comparison with the day before, last 30 days in the chart of the dashboard. The
  readings already recorded by 0.1.0 are used.
- Kudos and profile views in the evening digest, when it concerns a single profile, and in the message
  that follows a synchronisation.

### Changed

- The number of mods moves from a tile of the dashboard to the line under the name of the account.

### Security

- Linux: `zbus` 6.9.0 for [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724). The
  5.x version used by three Tauri plugins has no fix yet.

## [0.1.0] - 2026-12-26

First version.

### Added

- Tracking of a Nexus Mods author from a username or profile URL, without key or login.
- Several profiles, up to ten, each with its own statistics, activity and alerts. All are kept up to
  date in the background; the account menu switches from one to the other.
- Dashboard, daily summary, per-mod history and activity feed.
- Analytics of the whole account, a game or a selection of mods over any period: comparison with the
  previous period, evolution by day, week or month, mods side by side, breakdown, endorsement
  habits, members who endorsed, gains before and after updates, account counters and every month.
- Endorsement and monthly history completed little by little after each synchronisation.
- Alert rules: new endorsement, daily gain, total reached and milestones.
- System notifications, daily digest, system tray and start with the system.
- English and French.
- License notices of the third-party software in the installers.
- User guide in English and French, privacy page and development guide.

[Unreleased]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.8.0...HEAD
[0.8.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.7.4...v0.8.0
[0.7.4]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.7.3...v0.7.4
[0.7.3]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.7.2...v0.7.3
[0.7.2]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.4.0...v0.7.0
[0.6.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.4.0...v0.6.0
[0.5.1]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/tag/v0.1.0
