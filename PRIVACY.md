# Privacy

Nexus Stats Desktop has no server, no account and no telemetry. What it records stays on your computer.

## What the app sends

| To | What | Why |
|---|---|---|
| `api.nexusmods.com` | The usernames or member numbers you follow, the identifiers of its mods, the name and version of the app | Read public figures |
| `api.nexusmods.com` | The link of a YouTube video, when you add it | Find its title and thumbnail |
| Nexus Mods' image servers | Requests for thumbnails and avatars | Display them |
| `i.ytimg.com` (YouTube) | Requests for the thumbnails of the YouTube videos you added | Display them |

As with any website, Nexus Mods sees your IP address and applies [its own privacy policy][nexus]. So does YouTube, with
[the one of Google][google], as soon as a thumbnail is displayed. Nothing is sent to TikTok or Instagram. The app never asks for
a password or an API key. Links you click open in your browser.

## What the app stores

SQLite files, in the application data folder:

- `profiles/<member number>.db`, one per account you follow:
  - the account and its public mods, with their counters read over time;
  - the endorsements received: public name, member number, avatar address and time;
  - the activity feed and your alerts;
  - what you typed: posts of your mods, social accounts, videos and their figures;
- `app.db`: the list of those accounts and your settings. If it gets damaged, the app keeps it under the name
  `app.damaged-1.db` and starts a new one.

A `nexus-stats.db` file left by an earlier version becomes the file of its account at the first start.

| System | Folder |
|---|---|
| Windows | `%APPDATA%\io.github.lindecker-charles.nexus-stats\` |
| macOS | `~/Library/Application Support/io.github.lindecker-charles.nexus-stats/` |
| Linux | `~/.local/share/io.github.lindecker-charles.nexus-stats/` |

A log file kept by the app records errors, to help with bug reports. It is empty when all goes well. Read it before sharing it.

## Erase everything

*Settings > Profiles > Stop following* deletes the file of that account: its statistics, its activity, its alerts and everything
you typed about it. If
another program holds the file at that moment, the app deletes it at its next start. The settings and the other accounts
are kept. To erase everything, quit the app and delete the folder above.

[nexus]: https://help.nexusmods.com/article/20-privacy-policy
[google]: https://policies.google.com/privacy
