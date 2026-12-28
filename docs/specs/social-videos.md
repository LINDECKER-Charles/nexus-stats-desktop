# Videos about the mods, and posts under them

Written on 2026-12-27, on top of version 0.2.1. Revised the same day: the figures of the videos are read automatically,
nobody types them. The reasons are in the decision records [5](../adr/0005-figures-typed-by-the-user.md),
[6](../adr/0006-read-videos-with-the-access-of-their-author.md) and [7](../adr/0007-let-an-agent-link-the-videos.md).

## Goal

1. Connect the YouTube channel, the Instagram account or the TikTok account of the author to a profile.
2. Pick all the videos to follow in one go, then say which mod each one is about. Several videos may be about one mod.
3. Follow their views, likes and comments like the figures of the mods: by themselves, with a history.
4. Be told when a video gets likes or comments.
5. Let an agent do the linking.

Posts under a mod stay typed by the user, on `/mods/posts`.

## Rules

- **Channel.** One per platform and per profile. Connecting another account of the same platform erases the former one.
- **Library.** Every video of the channel is stored, followed or not, and refreshed at each reading. One that the
  platform no longer lists was removed by its author: it goes, with its figures. A followed one goes after seven days,
  so that an incomplete answer does not cost its history.
- **Visibility.** Private videos are never read. Unlisted ones are, unless *Include unlisted videos* is turned off, for
  every profile. A video that is not read goes like one the platform no longer lists. Changing the setting reads the
  channels at once.
- **Followed.** Only a followed video has a history and alerts. It may have no mod. No longer following it erases its
  figures and its mods.
- **Reading of a day.** The last values read that day. `previous` is the last value of an earlier day.
- **Unknown is not zero.** A counter that the platform does not give is `null`, and counted apart in the totals.
- **No computed figure.** The UI never shows a difference, a rate or a sum over platforms. It shows `previous` as it is.
  Gains per day are those of `gained`, which YouTube gives, two or three days late.
- **Suggestions**, for a video linked to no mod, in this order: the tracked mods whose Nexus Mods address is in the
  description, else those whose whole name is in the title. Case and accents do not count. Never applied by itself.
- **Alerts.** The first reading of a video is silent. Then `videoActivity` fires each time the counter is higher than at
  the previous reading, `videoTotalReached` once, `videoMilestone` once per step. A rule with a mod watches the videos
  linked to it. The counter and its former value are given, not their difference.
- **Access lost.** `PlatformRefused` sets `erased_on` 30 days after the last accepted access, as
  the policies of YouTube ask. Everything read on that platform is erased that day if the access was not given again. A
  temporary failure changes nothing.
- **Disconnection.** The access is withdrawn at the platform when it can be, then everything read there is erased, at
  once.
- **Independence.** Videos are read after a synchronisation is due, at the same interval, in a task of their own, one
  profile at a time, with their own delay after a failure. They never touch the status of the synchronisation.

## Accesses

This version offers YouTube and TikTok. Instagram is not planned: its reading is written, never tried, and not offered.

| | YouTube | Instagram | TikTok |
|---|---|---|---|
| The user brings | Client of a Google project in Personal mode, type *desktop* | Token generated in the dashboard of their Meta application | Client key and secret of a sandbox of their own app, with Login Kit for *Desktop* |
| Then | Consent in the browser, PKCE `S256`, loopback `http://127.0.0.1:<port>` | Nothing | Consent in the browser, PKCE `S256` with a hexadecimal challenge, loopback `http://127.0.0.1:<port>/callback/`, registered as `http://127.0.0.1:*/callback/` |
| Scopes | `youtube.readonly`, `yt-analytics.readonly` | `instagram_business_basic`, `instagram_business_manage_insights` | `user.info.basic`, `user.info.profile` (the name of the account, for its address), `user.info.stats`, `video.list` |
| Renewal | Refresh token | The token itself, once 24 hours old | Refresh token, replaced at each use: the new one is kept before the access token is used |
| Withdrawal | The refresh token | Nothing: on the website | An access token, obtained for it, with the client |

What TikTok gives sets its videos apart:

- **Public only.** A video made private is no longer listed: it goes like a removed one.
- **Thumbnails that expire.** Their address lasts six hours: each reading brings a new one. An expired one shows the
  mark of the platform, as a missing one does. Only those of TikTok's image servers are kept.
- **No title** most of the time: the first line of the description stands for it, else the platform and the day.
- **No gains per day.**
- **Account** known by its `union_id`, the same for every app of a developer: `open_id` changes with each sandbox.

Names in the credential store: `client/<platform>`, shared by the profiles, and `access/<memberId>/<platform>`.

## Commands

| Command | Answer |
|---|---|
| `videos(memberId)` | `VideosOverview` |
| `videoLibrary(memberId)` | `Video[]`: every video of the channels, most recently published first |
| `followVideos(memberId, links)` | Follows each video and replaces its mods. All or nothing |
| `unfollowVideos(memberId, videoIds)` | All or nothing |
| `videoHistory(memberId, videoId)` | `VideoHistory` |
| `modVideos(memberId, modUid)` | `ModVideos` |
| `readVideos(memberId)` | Reads the platforms now, then answers |
| `platformAccess()` | `PlatformAccess[]`: the platforms that this version can read |
| `connectPlatform(memberId, platform, grant)` | `Channel`, once the user agreed in the browser and the library was read |
| `cancelConnection()` | The pending `connectPlatform` rejects with `connectionInterrupted` |
| `disconnectPlatform(memberId, platform)` | |
| `recordModPosts(memberId, readings)` | All or nothing, for the current day |

Every change is announced by `data-changed`.

## Interface

- **Videos** (`/videos`). Without a channel: what it does and a button per platform that can be connected. With one: totals per platform, filters
  by mod and platform, the followed videos with their three counters, *Add videos* and *Update now*. A banner says how
  many videos are not followed, when an access has to be given again and when its figures will be erased.
- **Adding** (`/videos/add`), two steps on one page. *1. Pick*: the library with check boxes, *Pick all*, search and
  platform, those already followed left out. *2. Link*: one line per picked video with its mods, filled with the
  suggestions and marked as such. One mod can be given to several picked lines at once. A video may stay without a mod.
  Nothing is saved before *Follow N videos*.
- **Video** (`/videos/:id`). Counters, mods to edit, and a chart per counter: the gains of each day when the platform
  gives them, else the value at the end of each day, with a note that the gains come later. Each row of a list leads
  there through its chart icon.
- **Mod**, tab *Videos*: the videos about it and their totals.
- **Dashboard**, daily summary: after the band of Nexus Mods, one folded line *Videos* with the views of the followed
  videos of each connected platform, side by side, never added together; nothing else, no label. Unfolded, one band per
  platform: totals of the followed videos at the end of the day and the previous total as it is, never their difference;
  the gains of the day only when the platform gives them; how many videos the previous total leaves out; followers.
- **Alerts**: a rule may be about the videos. **Activity**: a filter *Videos*.
- **Settings**, *Platforms*: connect, state of each channel, disconnect with a confirmation that says what is erased.
- **Connecting**: a dialog with the numbered steps for that platform, a link to the page to open, the fields, then
  *Waiting for your consent in the browser*, which can be cancelled. It links to the YouTube terms of service, to the
  privacy policy of Google and to the page that withdraws the access.

## Agent

`nexus-stats-desktop --mcp` is an MCP server on the standard input and output. Tools: `list_profiles`, `list_mods`,
`list_videos` (with description, suggestions, and a filter on those without a mod), `link_videos`, `unfollow_videos`.

## Done when

- A 0.2.1 database keeps every row and moves to `user_version` 4.
- Nothing secret appears in a database, a log, an error, a `Debug` output or an IPC answer. A test looks for it.
- Every rule above has a test that fails without it. No test reaches a real platform or the clock.
- The guides say, in both languages, how to connect each platform, step by step.
