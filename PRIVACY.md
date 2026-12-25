# Privacy

Nexus Stats Desktop has no server, no account and no telemetry. What it records stays on your computer.

## What the app sends

| To | What | Why |
|---|---|---|
| `api.nexusmods.com` | The username or member number you follow, the identifiers of its mods, the name and version of the app | Read public figures |
| Nexus Mods' image servers | Requests for thumbnails and avatars | Display them |

As with any website, Nexus Mods sees your IP address and applies [its own privacy policy][nexus]. The app never asks for
a password or an API key. Links you click open in your browser.

## What the app stores

One SQLite file, `nexus-stats.db`, in the application data folder:

- the followed account and its public mods, with their counters read over time;
- the endorsements received: public name, member number, avatar address and time;
- the activity feed, your alerts and your settings.

| System | Folder |
|---|---|
| Windows | `%APPDATA%\io.github.lindecker-charles.nexus-stats\` |
| macOS | `~/Library/Application Support/io.github.lindecker-charles.nexus-stats/` |
| Linux | `~/.local/share/io.github.lindecker-charles.nexus-stats/` |

A log file kept by the app records synchronisations and errors, to help with bug reports. Read it before sharing it.

## Erase everything

*Settings > Stop following this account* erases the statistics, the activity and the alerts. To erase the settings too,
quit the app and delete the folder above.

[nexus]: https://help.nexusmods.com/article/20-privacy-policy
