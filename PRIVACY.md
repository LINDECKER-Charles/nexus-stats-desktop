# Privacy

Nexus Stats Desktop works locally by default. There is no telemetry.

## Version checks

At startup and every six hours, the desktop app requests the latest stable manifest from
GitHub Releases, including in standalone mode. GitHub receives the request and your IP address.
No account, profile, pairing code, or social credential is included. Network errors leave the app
usable. Downloading and installing an update requires your confirmation.

## Optional server sync

The cloud button opens a private service at `https://nexus-stats.charles-lindecker.com/`.
Only the administrator creates accounts. Sign in in your browser and enroll an authenticator.
Generate a five-minute, single-use code for each computer. The app keeps its device token in
the operating system credential store. It receives neither your password nor your TOTP seed.

Pairing combines the public Nexus profiles on your computers, their public mod data, statistics,
endorsements (including public member names and IDs), public activity and collection interval.
Paired devices also share manual post counts, alert rules, read receipts, language, daily summary,
notifications and unlisted video preferences. Startup and tray settings stay local. Server
snapshots are encrypted at rest. The server
can read it to update it while your computers are offline. This is not end-to-end encryption.
The portal keeps the account email, password hash, encrypted TOTP seed, device names, token
hashes, sessions and rate limits. The HTTPS proxy processes IP addresses and request paths.

Disconnecting keeps your local data. You can also revoke computers from the portal. Collection
stops when there are no authorized devices. Removing a followed profile stops its replication
after the next exchange. Other computers retain their local copies. To delete the synced data
and revoke all devices, sign in and use the deletion control on the portal. This preserves the
login account. Local application data is managed separately as described below.

## Optional sharing of video accounts

An administrator can allow a trusted computer to use and manage shared YouTube and TikTok
connections when generating a pairing code. This also permits importing existing authorizations
for the configured clients. Clear that option to keep connections on the computer.

The service exchanges authorization codes with Google and TikTok or verifies a matching
refresh token and channel ID. It stores the profile and channel identifiers and encrypts
the tokens at rest with a separate key. After confirmed import the app removes the local
refresh token for that connection. The server renews access and supplies short-lived tokens
only to authorized devices. Client secrets stay on the server for new shared connections.
One approved PC reads video figures directly. Once video sync is active, the service reads
shared channels on schedule while approved PCs are offline. It needs an active grant and
at least one authorized device. The video reader receives only a temporary access token and
the profile data for that collection. It works in a temporary directory. Approved devices share channel and video metadata
(including descriptions, thumbnail addresses and unlisted videos when enabled), follower history,
daily readings and gains, selections, mod links and alert history. The service encrypts that data
with the social key, expires it after 30 days without renewed authorization and removes the
channel snapshot when the grant is removed. A local encrypted cache of the last shared data
allows offline edits to merge. Unpairing clears this cache. Video notifications may fetch images
from platform CDNs and store them in the system’s application cache.

Unpairing stops future requests from that computer. Previously
issued access tokens may still work until they expire. Disconnect the platform to remove the
shared grant, and check the provider’s settings to withdraw any remaining authorization.
Deleting synchronized data deletes the stored grants. Returning to local use may require consent again.

## What the app sends

Always:

| To | What | Why |
|---|---|---|
| `api.nexusmods.com` | The usernames or member numbers you follow, the identifiers of its mods, the name and version of the app | Read public figures |
| Nexus Mods' image servers | Requests for thumbnails and avatars | Display them |

Only if you connect a YouTube channel:

| To | What | Why |
|---|---|---|
| Google: `accounts.google.com` (in your browser), `oauth2.googleapis.com`, `youtube.googleapis.com`, `youtubeanalytics.googleapis.com` | The access you created, the identifiers of your videos | Read your channel, your videos and their figures |
| YouTube's image server: `i.ytimg.com` | Requests for thumbnails | Display them |

Only if you connect a TikTok account:

| To | What | Why |
|---|---|---|
| TikTok: `www.tiktok.com` (in your browser), `open.tiktokapis.com` | The access you created | Read your account, your public videos and their figures |
| TikTok's image servers: `*.tiktokcdn.com`, `*.tiktokcdn-eu.com`, `*.tiktokcdn-us.com` | Requests for thumbnails | Display them |

As with any website, each of them sees your IP address and applies its own privacy policy: [Nexus Mods][nexus],
[Google][google], [TikTok][tiktok]. The app uses YouTube API Services: by connecting a channel, you agree to the
[YouTube Terms of Service][youtube]. The app only reads: it cannot publish, change or delete anything there. It never asks
for a Google or TikTok password. Links you click open in your browser.

## What the app stores

SQLite files, in the application data folder:

- `profiles/<member number>.db`, one per account you follow:
  - the account and its public mods, with their counters read over time;
  - the endorsements received: public name, member number, avatar address and time;
  - the activity feed and your alerts;
  - the number of posts of your mods, that you typed;
  - if you connected YouTube or TikTok: the channel, the title, description, address and thumbnail address of its
    videos (none for TikTok), and the figures of those you follow;
- `app.db`: the list of those accounts and your settings. If it gets damaged, the app keeps it under the name
  `app.damaged-1.db` and starts a new one.

A `nexus-stats.db` file left by an earlier version becomes the file of its account at the first start.

| System | Folder |
|---|---|
| Windows | `%APPDATA%\io.github.lindecker-charles.nexus-stats\` |
| macOS | `~/Library/Application Support/io.github.lindecker-charles.nexus-stats/` |
| Linux | `~/.local/share/io.github.lindecker-charles.nexus-stats/` |

The accesses to the platforms are not in those files. For local connections, the credential store of your system keeps them: Credential Manager
on Windows, Keychain on macOS, Secret Service on Linux. They are not part of a copy of the folder: connect again on
another computer. Windows can carry them to the other computers of a company whose accounts follow their users.

If you let an agent link the videos, the app gives it the names of your profiles and mods, and the titles, descriptions
and addresses of your videos. It never gives it an access. What the agent does with them depends on the agent.

A log file kept by the app records errors, to help with bug reports. It is empty when all goes well. Read it before
sharing it.

## Erase everything

*Settings > Profiles > Stop following* deletes the file of that account: its statistics, its activity, its alerts, its
videos and their accesses. If another program holds the file at that moment, the app deletes it at its next start. The
settings and the other accounts are kept. To erase everything, stop following each profile, quit the app and delete the
folder above. Deleting the folder alone leaves the accesses in the credential store of your system.

## Withdraw an access

*Settings > Platforms > Disconnect* erases at once the access and everything the app read with it, then asks Google to
withdraw it. Nothing changes on YouTube. Offline, Google cannot be told: withdraw the access from the [security settings
of your Google account](https://security.google.com/settings/security/permissions).

- Google withdraws all the accesses that you gave to the app with the same Google account: connect the other profiles
  that use it again. The same goes when you stop following a profile.
- The client ID and secret are erased with the last profile that is connected.
- TikTok withdraws the app from your TikTok account: connect the other profiles that read it again. Offline, withdraw
  it from the settings of the TikTok app.

If you only withdraw the access from your Google or TikTok account, the app erases what it read 30 days after Google last accepted
the access, unless you connect again. If it did not run meanwhile, it does so at its next start.

## Questions

Ask them, or complain, through the [support page](SUPPORT.md).

[nexus]: https://help.nexusmods.com/article/20-privacy-policy
[google]: https://policies.google.com/privacy
[youtube]: https://www.youtube.com/t/terms
[tiktok]: https://www.tiktok.com/legal/privacy-policy
