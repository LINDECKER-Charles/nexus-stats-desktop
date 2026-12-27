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
| **Videos** | Your videos about your mods, their figures and those you update. In a narrow window, reach it from **Mods**. |
| **Analytics** | Every figure over the period of your choice, for all your mods, one game or a selection. |
| **Activity** | Endorsements, mods published or updated, triggered alerts. |
| **Alerts** | Your alert rules. |
| **Settings** | Profiles and their social accounts, language, interval, notifications, startup. |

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

## Posts, videos and social accounts

No public access gives these figures: you read them on their pages and type them. The app keeps the history, works out the
gains and always says since which day.

1. **Add a video**, in **Videos** or on the page of a mod: paste its YouTube, TikTok or Instagram link, check the title, tick
   the mods it shows. The title of a YouTube video fills in by itself when you are online.
2. **Update the figures** gathers everything in one table: views, likes and comments of each video, then, in the **Mods** tab,
   the number of posts of each mod. **Open the posts** leads to the page where you read it. The Tab key goes from field to
   field. A field left empty keeps its last number.
3. **Social accounts**, in *Settings > Profiles*: add your accounts and their number of followers.

- One value per day and per figure: the last one of the day replaces the others. So a mistake is corrected on the same day,
  with the right number.
- The first number has no gain, since there is nothing to compare it with.
- A video attached to two mods counts for each, but only once in the total of the profile.
- **Posts** are those on the page of the mod, your answers included. **Comments** are those of a video.
- A shortened link, such as those of `vm.tiktok.com`, is refused: open it in a browser and copy the full address.

These figures trigger no alert and no notification, and are not part of Analytics.

## Alerts

An alert watches one mod or all of them. When it triggers, you get a system notification and an entry in the activity.

| Type | Triggers |
|---|---|
| New endorsement | Each time a member endorses |
| Gain in a day | When a day reaches the number of downloads or endorsements you chose, once a day per mod |
| Total reached | When the total reaches your goal, once |
| Milestones | At 10, 25, 50, 100, 250, 500, 1,000 and so on |

Three alerts exist from the start, for all mods: new endorsements, download milestones and endorsement milestones.

The **daily summary** is a separate notification, sent at 20:00 by default. It also tells the kudos and profile views
gained when only one profile is concerned. Change the time or turn it off in the settings.

Alerts watch mods: there is none on the kudos and views of the profile.

## Analyse your figures

**Analytics** opens on all your mods. Pick a period, a game or **Choose mods**. Choosing a mod in the comparison table, or
**Analyse this mod** on its page, shows it alone.

| Panel | It answers |
|---|---|
| Key figures | How much, how fast, and is it better than the period just before? Today is left out of that comparison, because the day is not over. |
| Evolution | When did it move? Marks under the bars show the mods published or updated. |
| Compare the mods, Breakdown | Which mod, game or category brings the most? |
| Endorsements | On which days and at what time do they arrive, and who endorsed several mods? |
| Before and after updates | What was the average on each side of an update? It is a comparison, not a proof that the update is the cause. |
| Whole account | Every month, unique downloads, kudos and profile views. Nexus Mods only publishes them for the account. |

A percentage appears only when there are enough figures for it to mean something. Otherwise the screen says why. The table
button of a chart gives its exact values.

Older endorsements and months load little by little, after each synchronisation. Until then, the screen says from which day
they are known.

## Get complete figures

The Nexus Mods API does not give past downloads, kudos and profile views per day. The app works them out by comparing its
own readings, so a day during which it did not run stays unknown.

- Turn on **Open at startup**.
- Leave **Keep running in the tray** on: closing the window then does not stop the readings.

## How to read the figures

| You see | It means |
|---|---|
| **—** | Unknown: the app did not read this figure, or you have not typed it yet. It is not zero. |
| "Downloads counted since…", "Kudos and profile views counted since…" | The app was off for several days. The gain covers all of them. |
| A paler bar in Analytics | An estimate: the app was off, and the gain was spread evenly over those days. The total is exact. |
| Endorsements on a day without downloads | Endorsements are dated by Nexus Mods, so they are known even when the app was off. |
| A lower total | Nexus Mods corrected its counter, a mod was hidden, or a kudos was withdrawn. For a video, an account or posts: the number you typed is lower than the previous one. |

## Troubleshooting

**The account is not found.** Check the spelling, or paste the link of the profile. If you changed your username, use the
new one.

**A mod is missing.** Hidden, unpublished or moderated mods are not public, so the app cannot see them.

**The website shows a different number.** Nexus Mods refreshes its counters in batches. Wait for the next reading or
choose **Synchronise now**.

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

- **Back up or move to another computer**: copy the data folder given in the [privacy page](../PRIVACY.md).
- **Erase**: *Settings > Profiles > Stop following*, for each profile. Past daily downloads and the figures you
  typed cannot be recovered afterwards.
