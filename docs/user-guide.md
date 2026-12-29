# User guide

**English** | [Français](user-guide.fr.md)

## First steps

1. Install the app from the [Releases](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases) page. Your
   system warns you that the publisher is unknown: the [README](../README.md#install) explains what to do.
2. Type your Nexus Mods username, or paste the link of your profile. After a change of username, only the new one works.
3. Check that it is the right account, then choose **Follow this account**.

The first synchronisation reads your public mods and your recent endorsements. From then on, the app reads your figures
every 30 minutes while it runs.

## What each screen shows

| Screen | Content |
|---|---|
| **Dashboard** | Account totals, today's gains, the last days, monthly downloads and latest events. The daily summary has one band per source: Nexus Mods (downloads, endorsements, kudos, profile views), then one folded line for the videos, with the views of each connected platform. Each mod's gains are listed below; the arrows go from day to day. |
| **Mods** | Every public mod, as a grid or a table, with search, game filter and sorting. Open one for its history and latest endorsements. |
| **Videos** | Your videos about your mods, with their views, likes and comments. In a narrow window, reach it from **Mods**. |
| **Analytics** | Every figure over the period of your choice, for all your mods, one game or a selection. |
| **Activity** | Endorsements, mods published or updated, likes and comments on your videos, triggered alerts. |
| **Alerts** | Your alert rules. |
| **Settings** | Profiles, platforms, videos, language, interval, notifications, startup. |

## Follow several profiles

Open the menu at the top right, on the name of the account.

- **Add a profile** follows another account, up to ten. The button is in the settings too. Its dashboard opens at once
  and fills in after the first synchronisation.
- **Choose a profile** to see its figures. The number beside the others counts what you have not read yet.
- **Stop following**, in the settings, erases everything recorded about that profile. The others keep theirs. Those that
  read a YouTube channel of the same Google account have to be connected again.

All the profiles are read in the background, even those that are not on screen. Each has its own alerts and activity.
Language, interval and notification settings are shared.

With several profiles, notifications start with the name of the one concerned. The daily summary stays a single
notification, which lists the downloads and endorsements of those that gained something.

Use **Check for updates** in **Settings** to check immediately. When an update is available,
the install button shows the new version number.

## Pair an Android phone

Download the [64-bit Android APK](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/latest) on your phone (ARM64 or x86-64).
Open the file to install it. For updates, install the new APK over the previous version.

If your PC is already paired, tap the cloud on the welcome screen and choose **Open website**.
Generate a new code in the same account and paste it into the app within five minutes.
Keep the app open during the first sync. Android may suspend background updates.

## Pair two computers

1. On the computer with your existing connections, open the cloud menu and choose **Open website**.
   Sign in, scan the QR code in your authenticator app and confirm a code.
2. Name this computer. The administrator can allow YouTube and TikTok sharing.
   Clear the checkbox to sync only Nexus. Generate a single-use code.
3. Paste it in the cloud menu within five minutes. Wait for the first sync before creating a new
   code for the second computer. On Linux, unlock your session keyring.
4. With sharing allowed on both PCs, the second one can reuse matching accounts. If a provider
   rejects the authorization, grant it again on one authorized computer.

Revoke lost computers on the website. Disconnecting a computer keeps its local data.
Disconnecting a shared platform removes that profile’s access on all authorized computers.
The server collects Nexus data while the PCs are offline. One authorized PC reads video statistics.
The server also collects shared channel statistics while all approved PCs are offline.
Since 0.7.2, the dashboard, profile menu and Settings show the latest public status reported by
[Nexus Mods](https://graphql.nexusmods.com/#definition-User) beside the profile name.
**Banned**, **Not banned** or **Deleted** is refreshed with each successful profile reading.
The status is unknown until Nexus supplies it. A connection error never implies a ban.
Update both computers to share this status.

Click **Server sync** below your profile, in its menu or at the top of Settings.
The cloud panel shows the account, two-factor status, device count and sync status. Upgrade both
PCs to 0.7.0 or later to share video history, selections, mod links and activity read status.
Alert rules, manual post counts and notification preferences follow your account. Startup and tray
options remain specific to each computer.

### Daily summary

Choose **Videos** and use the arrows to select a date. **Day**, **7 days** and **30 days** end
on that date. Each platform shows changes in views, likes and comments with totals below.
Click a platform logo to filter the ranking or click it again to restore all platforms.

Mods are ranked by their highest view gain on any one platform. Expand a mod to see thumbnails
and figures for each video or post. A post linked to two mods appears under both and counts
once in the platform total.

Daily platform reports take priority. Otherwise the app compares the last readings of consecutive
days. A longer period can use readings on either side of a gap without attributing the whole change
to a single day. A dash means unknown, an asterisk marks incomplete data or an older total, and
zero means no measured change. **Totals and followers** keeps the original readings for comparison.

## Videos

Connect your YouTube channel or your TikTok account to a profile: the app then follows the views, likes and comments of
your videos by itself, like the figures of your mods. It reads your own account only, and cannot change anything there.

### Connect YouTube

About 5 minutes, once. You need the Google account that owns the channel.

1. Open the [Personal mode of Google Auth Platform](https://console.cloud.google.com/auth/overview/personal). Leave
   *Create a project*, choose the type **Desktop app**, type a name, accept the policy of Google and continue. A window
   gives a client ID and a client secret: keep them at hand, the secret is shown only once.
2. Enable the [YouTube Data API v3](https://console.cloud.google.com/apis/library/youtube.googleapis.com) and the
   [YouTube Analytics API](https://console.cloud.google.com/apis/library/youtubeanalytics.googleapis.com) in the project
   that Google just created.
3. In the app, open *Settings > Platforms > Connect YouTube*, paste both values, then choose **Connect**.
4. Your browser opens: choose the channel and accept both permissions, which are read-only.

This access is yours: it works for your Google account only, without any review by Google, which deletes it after six
months without use. Other profiles of the app reuse it. Disconnecting one of them also cuts off those that read a
channel of the same Google account: connect them again.

### Connect TikTok

About 10 minutes, once. You need the TikTok account that publishes the videos.

1. Open [TikTok for Developers](https://developers.tiktok.com/apps) and log in with a developer account: it is created
   with an email address (**Sign up**), apart from your TikTok account. Choose **Connect an app**, then **Individual**,
   give it a name and keep the type **Other**.
2. Switch to **Sandbox**, choose **Create Sandbox** and name it. Fill in its details: a 1024 × 1024 px icon, a category,
   a description, the addresses of the terms of service and of the privacy policy, the **Desktop** platform and its
   address. The [license](../LICENSE), the [privacy policy](../PRIVACY.md) and the repository of the app will do.
3. In **Products**, choose **Add products**, then **Login Kit**. In the **Desktop** tab of **Redirect URI**, register
   `http://127.0.0.1:*/callback/`.
4. In **Scopes**, choose **Add scopes** and add `user.info.profile`, `user.info.stats` and `video.list`;
   `user.info.basic` is already there. Choose **Apply changes**.
5. In **Sandbox settings**, under **Target Users**, choose **Add account** and log in with the TikTok account that
   publishes the videos.
6. At the top of the sandbox page, under **Credentials**, show the **Client key** and the **Client secret**. In the app,
   open *Settings > Platforms > Connect TikTok*, paste them, then choose **Connect**. In the browser, log in with that
   account and accept.

TikTok reviews the apps that are published, and refuses those for personal use: a sandbox needs no review, and only
reads the accounts that you added to it. TikTok only lists public videos: a video that you make private leaves the app a
week later, with its figures. TikTok gives totals only, never the gains of a day.

### Choose the videos and link them

1. In **Videos**, choose **Add videos** and tick all those you want to follow.
2. Say which mod each one is about. The app suggests the mods whose link is in the description, or whose name is in the
   title: check them. A video may be about several mods, a mod may have several videos, and a video may stay without a
   mod.
3. Choose **Follow**. Nothing is saved before.

- **Unknown** means that the platform does not give this counter: on YouTube, for instance, when you turned comments off
  or hid the likes.
- A video's page keeps the previous reading. Its charts use daily gains supplied by the platform,
  which can arrive later.
- The chart icon of a video, in **Videos** or in the *Videos* tab of a mod, opens its page: one chart per counter.
- Private videos are never read. A video that you delete, or make private, disappears from the app a week later.
- Unlisted YouTube videos are read like public ones. To leave them out, turn off *Settings > Videos > Include unlisted
  videos*: those you followed lose their history a week later, unless you turn it back on before.

### Let an agent link the videos

The app contains an MCP server, for any agent that can use one. It reads your profiles, your mods and your videos, links
the videos to the mods and stops following some. It gives access to nothing else, neither to your platforms nor to your
settings.

Add it to the configuration of your agent, with the path of the app on your computer:

```json
{
  "mcpServers": {
    "nexus-stats": {
      "command": "C:\\Users\\you\\AppData\\Local\\Nexus Stats Desktop\\nexus-stats-desktop.exe",
      "args": ["--mcp"]
    }
  }
}
```

| System | Path |
|---|---|
| Windows | `%LOCALAPPDATA%\Nexus Stats Desktop\nexus-stats-desktop.exe`, written in full |
| macOS | `/Applications/Nexus Stats Desktop.app/Contents/MacOS/nexus-stats-desktop` |
| Linux | `/usr/bin/nexus-stats-desktop`, or the path of the `.AppImage` |

Then ask it, for instance: "Link my videos that have no mod yet, and tell me about those you are not sure of." The app
can stay open: it shows the changes at once.

### Disconnect

*Settings > Platforms > Disconnect* forgets the access and erases the videos read with it, with their history. The app
then asks Google to withdraw the access, which also cuts off the other profiles connected with the same Google account.

If an access stops working, the app says so and shows the day the videos will be erased: 30 days after Google last
accepted it. Connect again before that day to keep them. If the app did not run for longer than that, they are erased as
soon as Google refuses the access.

## Posts

Posts are not followed: neither API of Nexus Mods gives their number, even signed in, and an app may not read it on the
website. The numbers typed with an earlier version are kept, for the day Nexus Mods gives it.

## Alerts

An alert watches one mod or all of them. When it triggers, you get a system notification and an entry in the activity.

| Type | Triggers |
|---|---|
| New endorsement | Each time a member endorses |
| Gain in a day | When a day reaches the number of downloads or endorsements you chose, once a day per mod |
| Total reached | When the total reaches your goal, once |
| Milestones | At 10, 25, 50, 100, 250, 500, 1,000 and so on |
| New likes or comments | Each time the counter of a video goes up |
| Total reached, milestones of a video | The same as above, on the views, likes or comments |

Five alerts exist from the start: new endorsements, download milestones and endorsement milestones for all mods, new
likes and new comments for all videos. The first reading of a video triggers nothing.

The **daily summary** is a separate notification, sent at 20:00 by default. It also tells the kudos and profile views
gained when only one profile is concerned. Change the time or turn it off in the settings.

There is no alert on the kudos and views of the profile.

## Analyse your figures

**Analytics** opens on all your mods. Pick a period, a game or **Choose mods**. Choosing a mod in the comparison table,
or **Analyse this mod** on its page, shows it alone.

| Panel | It answers |
|---|---|
| Key figures | How much, how fast, and is it better than the period just before? Today is left out of that comparison, because the day is not over. |
| Evolution | When did it move? Marks under the bars show the mods published or updated. |
| Compare the mods, Breakdown | Which mod, game or category brings the most? |
| Endorsements | On which days and at what time do they arrive, and who endorsed several mods? |
| Before and after updates | What was the average on each side of an update? It is a comparison, not a proof that the update is the cause. |
| Whole account | Every month, unique downloads, kudos and profile views. Nexus Mods only publishes them for the account. |

A percentage appears only when there are enough figures for it to mean something. Otherwise the screen says why. The
table button of a chart gives its exact values.

Older endorsements and months load little by little, after each synchronisation. Until then, the screen says from which
day they are known.

## Get complete figures

The Nexus Mods API does not give past downloads, kudos and profile views per day. The app works them out by comparing
its own readings, so a day during which it did not run stays unknown.

- Turn on **Open at startup**.
- Leave **Keep running in the tray** on: closing the window then does not stop the readings.

## How to read the figures

| You see | It means |
|---|---|
| **—** or **Unknown** | The app did not read this figure, the platform does not give it, or you have not typed it yet. It is not zero. |
| "Downloads counted since…", "Kudos and profile views counted since…" | The app was off for several days. The gain covers all of them. |
| A paler bar in Analytics | An estimate: the app was off, and the gain was spread evenly over those days. The total is exact. |
| Endorsements on a day without downloads | Endorsements are dated by Nexus Mods, so they are known even when the app was off. |
| A lower total | Nexus Mods corrected its counter, a mod was hidden, or a kudos was withdrawn. For a video: the platform corrected its counter, or a like or comment was withdrawn. |

## Troubleshooting

**The account is not found.** Check the spelling, or paste the link of the profile. If you changed your username, use
the new one.

**A mod is missing.** Hidden, unpublished or moderated mods are not public, so the app cannot see them.

**The website shows a different number.** Nexus Mods refreshes its counters in batches. Wait for the next reading or
choose **Synchronise now**.

**A video platform says that the access has to be given again.** You withdrew it, changed your password, or did not
start the app for a long time. Use *Settings > Platforms*: your videos and their history are kept if you do it before
the date shown.

**No notification appears.** Use *Settings > Send a test*. If nothing shows up, allow notifications for the app in your
system and check that no focus or do-not-disturb mode is on.

**The app closes with its window on Linux.** Your desktop has no place for tray icons. On GNOME, an extension such as
AppIndicator adds one.

**Something else.** [Open an issue](../SUPPORT.md) and attach the log, after reading it:

| System | Log folder |
|---|---|
| Windows | `%LOCALAPPDATA%\io.github.lindecker-charles.nexus-stats\logs\` |
| macOS | `~/Library/Logs/io.github.lindecker-charles.nexus-stats/` |
| Linux | `~/.local/share/io.github.lindecker-charles.nexus-stats/logs/` |

## Back up, move, erase

Quit the app from its tray icon first.

- **Back up or move to another computer**: copy the data folder given in the [privacy page](../PRIVACY.md). The
  accesses to the platforms do not follow: connect them again.
- **Erase**: *Settings > Profiles > Stop following*, for each profile. Past daily downloads, the history of the
  videos and the posts you typed cannot be recovered afterwards.
