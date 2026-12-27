# Privacy

Nexus Stats Desktop has no server and no telemetry. What it records stays on your computer.

## What the app sends

Always:

| To | What | Why |
|---|---|---|
| `api.nexusmods.com` | The usernames or member numbers you follow, the identifiers of its mods, the name and version of the app | Read public figures |
| Nexus Mods' image servers | Requests for thumbnails and avatars | Display them |

Only if you connect an account of the platform:

| To | What | Why |
|---|---|---|
| Google: `accounts.google.com` (in your browser), `oauth2.googleapis.com`, `www.googleapis.com`, `youtubeanalytics.googleapis.com` | The access you created, the identifiers of your videos | Read your channel, your videos and their figures |
| Instagram: `graph.instagram.com` | The access you created, the identifiers of your videos | Read your account, your videos and their figures |
| The image servers of both | Requests for thumbnails | Display them |

As with any website, each of them sees your IP address and applies its own privacy policy: [Nexus Mods][nexus],
[Google][google], [Instagram][instagram]. The app uses YouTube API Services: by connecting a channel, you agree to the
[YouTube Terms of Service][youtube]. The app only reads: it cannot publish, change or delete anything there. It never asks for
a password. Links you click open in your browser.

## What the app stores

SQLite files, in the application data folder:

- `profiles/<member number>.db`, one per account you follow:
  - the account and its public mods, with their counters read over time;
  - the endorsements received: public name, member number, avatar address and time;
  - the activity feed and your alerts;
  - the number of posts of your mods, that you typed;
  - if you connected a platform: the channel, the title, description, address and thumbnail address of its videos, and
    the figures of those you follow;
- `app.db`: the list of those accounts and your settings. If it gets damaged, the app keeps it under the name
  `app.damaged-1.db` and starts a new one.

A `nexus-stats.db` file left by an earlier version becomes the file of its account at the first start.

| System | Folder |
|---|---|
| Windows | `%APPDATA%\io.github.lindecker-charles.nexus-stats\` |
| macOS | `~/Library/Application Support/io.github.lindecker-charles.nexus-stats/` |
| Linux | `~/.local/share/io.github.lindecker-charles.nexus-stats/` |

The accesses to the platforms are not in those files. The credential store of your system keeps them: Credential Manager
on Windows, Keychain on macOS, Secret Service on Linux. They are not part of a copy of the folder: connect again on
another computer.

If you let an agent link the videos, the app gives it the names of your profiles and mods, and the titles, descriptions
and addresses of your videos. It never gives it an access. What the agent does with them depends on the agent.

A log file kept by the app records errors, to help with bug reports. It is empty when all goes well. Read it before
sharing it.

## Erase everything

*Settings > Profiles > Stop following* deletes the file of that account: its statistics, its activity, its alerts, its
videos and their accesses. If another program holds the file at that moment, the app deletes it at its next start. The
settings and the other accounts are kept. To erase everything, disconnect the platforms, quit the app and delete the
folder above.

## Withdraw an access

*Settings > Platforms > Disconnect* withdraws the access and erases at once everything read with it. You can also
withdraw it at the platform: [Google](https://myaccount.google.com/connections), or *Settings > Website permissions* on
Instagram. The app then erases what it had read there within 30 days, unless you connect again.

[nexus]: https://help.nexusmods.com/article/20-privacy-policy
[google]: https://policies.google.com/privacy
[instagram]: https://privacycenter.instagram.com/policy
[youtube]: https://www.youtube.com/t/terms
