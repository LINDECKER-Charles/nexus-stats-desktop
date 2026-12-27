# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.3.0] - 2026-12-27

### Added

- Posts of each mod: the number shown on its page, typed by hand since the API does not give it. Total and gain on the page
  of the mod, in its chart, in the table of mods and in the daily summary.
- Videos about the mods, from YouTube, TikTok and Instagram: attach a video to one or several mods, type its views, likes
  and comments, and see its gains and the totals of each mod and of the profile. The title and thumbnail of a YouTube video
  come from the API of Nexus Mods.
- One table to update every figure in one go.
- Social accounts of a profile, with their followers.

### Changed

- The app also contacts `i.ytimg.com`, for the thumbnails of YouTube videos, and only once one was added.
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

[Unreleased]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/tag/v0.1.0
