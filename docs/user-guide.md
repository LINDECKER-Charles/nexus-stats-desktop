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
| **Dashboard** | Account totals, today's gains, the last days, monthly downloads and latest events. The daily summary says what each mod did, and how many kudos and views the profile gained; the arrows go from day to day. |
| **Mods** | Every public mod, as a grid or a table, with search, game filter and sorting. Open one for its history and latest endorsements. |
| **Videos** | Your videos about your mods, with their views, likes and comments. In a narrow window, reach it from **Mods**. |
| **Analytics** | Every figure over the period of your choice, for all your mods, one game or a selection. |
| **Activity** | Endorsements, mods published or updated, likes and comments on your videos, triggered alerts. |
| **Alerts** | Your alert rules. |
| **Settings** | Profiles, platforms, language, interval, notifications, startup. |

## Follow several profiles

Open the menu at the top right, on the name of the account.

- **Add a profile** follows another account, up to ten. The button is in the settings too. Its dashboard opens at once
  and fills in after the first synchronisation.
- **Choose a profile** to see its figures. The number beside the others counts what you have not read yet.
- **Stop following**, in the settings, erases everything recorded about that profile. The others are not touched.

All the profiles are read in the background, even those that are not on screen. Each has its own alerts and activity.
Language, interval and notification settings are shared.

With several profiles, notifications start with the name of the one concerned. The daily summary stays a single
notification, which lists the downloads and endorsements of those that gained something.

## Videos

Connect your YouTube channel or your Instagram account to a profile: the app then follows the views, likes and comments
of your videos by itself, like the figures of your mods. It reads your own account only, and cannot change anything
there.

### Connect YouTube

About 10 minutes, once. You need the Google account that owns the channel.

1. Open the [Google Auth Platform in Personal mode](https://console.cloud.google.com/auth/overview/personal), create a
   project if Google asks for one, and choose the Personal mode. This choice cannot be undone, so use a project made for
   this.
2. Create a client of type **Desktop app**. Keep its identifier and its secret at hand: the secret is shown only once.
3. Enable the [YouTube Data API v3](https://console.cloud.google.com/apis/library/youtube.googleapis.com) and the
   [YouTube Analytics API](https://console.cloud.google.com/apis/library/youtubeanalytics.googleapis.com) in the same
   project.
4. In the app, open *Settings > Platforms > Connect YouTube*, paste the identifier and the secret, then continue.
5. Your browser opens: choose the channel and accept both permissions, which are read-only.

### Connect Instagram

About 10 minutes, once. Your account has to be a Business or Creator account: a personal one cannot be read.

1. In [Meta for Developers](https://developers.facebook.com/apps/), create an application with the use case *Manage
   messaging and content on Instagram*.
2. In *API setup with Instagram login*, add your account, then choose **Generate token**.
3. In the app, open *Settings > Platforms > Connect Instagram* and paste the token. The app renews it by itself, as long
   as it runs at least once every 60 days.

### Choose the videos and link them

1. In **Videos**, choose **Add videos** and tick all those you want to follow.
2. Say which mod each one is about. The app suggests the mods whose link is in the description, or whose name is in the
   title: check them. A video may be about several mods, a mod may have several videos, and a video may stay without a
   mod.
3. Choose **Follow**. Nothing is saved before.

- **—** means that the platform does not give this counter: on YouTube, for instance, when you turned comments off or
  hid the likes.
- The app shows the previous reading rather than a gain: the terms of YouTube forbid computing one. The gains per day of
  the chart come from YouTube itself, two or three days late.
- A video that you delete on the platform disappears from the app too.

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

*Settings > Platforms > Disconnect* withdraws the access and erases the videos read with it, with their history. If an
access stops working, the app says so and erases them 30 days later, unless you connect again.

## Posts

No public access gives the number of posts under a mod: you read it on its page and type it. In **Mods**, choose
**Update the posts**. **Open the posts** leads to the page where you read the number, your answers included. A field
left empty keeps its last number.

- One value per day: the last one of the day replaces the others. So a mistake is corrected on the same day.
- The first number has no gain, since there is nothing to compare it with.

Posts trigger no alert and are not part of Analytics.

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
| **—** | Unknown: the app did not read this figure, the platform does not give it, or you have not typed it yet. It is not zero. |
| "Downloads counted since…", "Kudos and profile views counted since…" | The app was off for several days. The gain covers all of them. |
| A paler bar in Analytics | An estimate: the app was off, and the gain was spread evenly over those days. The total is exact. |
| Endorsements on a day without downloads | Endorsements are dated by Nexus Mods, so they are known even when the app was off. |
| A lower total | Nexus Mods corrected its counter, a mod was hidden, or a kudos was withdrawn. For a video: the platform corrected its counter, or a like or comment was withdrawn. For posts: the number you typed is lower than the previous one. |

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
