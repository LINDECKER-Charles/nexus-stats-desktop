# Videos and social accounts

Status: **ready to build with option A**. Options B and C need the answer to [the open decision](#the-open-decision) first.
Written on 2026-12-27, on top of version 0.2.1.

## Goal

A mod author also publishes videos about their mods. They want to:

1. attach a YouTube channel, a TikTok account and an Instagram account to a followed profile;
2. attach videos to mods: "all these videos are about that mod";
3. see what those videos achieved, per mod and for the whole profile, day after day.

The app remains a Nexus Mods tracker. Videos explain the figures of a mod; they do not become a second product.

## What the platforms allow

Checked on 2026-12-27 against the official documentation. **No platform gives counters through an official access without a
key or a login**, so what works for Nexus Mods cannot simply be repeated.

| | Without key or login | With credentials of the user |
|---|---|---|
| YouTube | oEmbed: title, author, thumbnail of a video. No counter. | Data API v3, free key: views, likes, comments, subscribers (3 significant digits). 10,000 units a day, 1 unit per call. |
| TikTok | oEmbed: embed code, nothing usable for figures. | Display API has the counters, but needs a client secret and a review that [refuses apps for personal use][tt-review]. |
| Instagram | oEmbed: embed code, and [analytics use is prohibited][ig-oembed]. | Business or Creator accounts only. Followers, likes, comments, and views through insights. Token of 60 days. |

Traps already found:

- The YouTube RSS feed (`/feeds/videos.xml`) does return the views of the last 15 entries, but
  [robots.txt][yt-robots] disallows it and the [terms][yt-terms] forbid automated access against robots.txt. Same reasoning
  as [decision record 3](../adr/0003-stay-within-the-api.md): not used.
- Statistics read with a YouTube key may not be stored more than 30 days, unless the owner of the channel authorised the
  access ([developer policies][yt-policies]). A daily history, the point of this app, does not fit a simple key.
- The same policies restrict derived metrics and totals mixing sources. A total of views per mod made of YouTube API data has
  to be checked against them before it is coded.
- Credentials of the app cannot be shipped in an open source repository.

## The open decision

| Option | What the user does | Cost |
|---|---|---|
| **A. Figures typed by the user** (recommended, default) | Pastes the link of a video, picks the mods, types the counters when they want a reading | Not automatic. Works for the three platforms, no secret, no term broken, [decision record 1](../adr/0001-read-public-data-without-credentials.md) holds. |
| **B. A, plus automatic readings with the credentials of the user** | Also creates a Google project, or an Instagram token | Secrets to protect, a 30-day limit to solve for YouTube, a new decision record replacing number 1 for these platforms. TikTok stays manual. |
| **C. Links only** | Attaches videos to mods, without any figure | Smallest. Only fulfils points 1 and 2 of the goal. |

A is a strict subset of B: nothing built for A is lost if B comes later. **Without an answer, build A and stop there.** Reading
the websites, the RSS feed or any undocumented endpoint is not an option.

## Scope of option A

In:

- Social accounts of a profile: platform, link, optional name. Several per platform are allowed. Follower count typed by hand.
- Videos: link, title, publication day, optional account, zero to many mods.
- Readings: one row per video and per day with views, likes and comments, each optional. Typing twice on the same day replaces.
- Title and thumbnail of a YouTube video filled in from its oEmbed address. If that request fails, the user types the title.
- A panel on the page of a mod, a *Videos* screen, totals per mod and for the profile.

Out: automatic readings, alerts and notifications about videos, videos in Analytics, import of files, publishing anything.

## Rules

- **Unknown is not zero.** A counter that was not typed is unknown and shows a dash, as everywhere in the app.
- A gain is the difference between two readings. The first reading has none. When readings are several days apart, the
  screen says since when, like downloads (`summary.accountSince` is the model).
- A counter can go down: show it.
- The total of a mod adds the **latest known** reading of each of its videos and says how many videos have no figure.
- A video attached to two mods counts for both, but only once in the total of the profile. Never add up totals of mods.
- Never add views to downloads, nor suggest that a video caused downloads. Both can be shown side by side by date.
- Deleting a video deletes its readings: ask for confirmation. Detaching it from a mod does not.
- Following a profile stops: its database file goes, and all of this with it. Nothing goes to `app.db`.

## Data

Migration `0004_videos.sql` of the database of a **profile** (`crates/core/src/storage/migrations.rs`). It only adds tables:

```sql
CREATE TABLE social_accounts (
    id       INTEGER PRIMARY KEY AUTOINCREMENT,
    platform TEXT    NOT NULL CHECK (platform IN ('youtube', 'tiktok', 'instagram')),
    url      TEXT    NOT NULL UNIQUE,
    name     TEXT    NOT NULL
) STRICT;

CREATE TABLE social_account_stats (
    account_id INTEGER NOT NULL REFERENCES social_accounts (id) ON DELETE CASCADE,
    day        TEXT    NOT NULL,
    followers  INTEGER NOT NULL,
    PRIMARY KEY (account_id, day)
) STRICT, WITHOUT ROWID;

CREATE TABLE videos (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    platform      TEXT    NOT NULL CHECK (platform IN ('youtube', 'tiktok', 'instagram')),
    -- Identifier in the canonical link, so that two forms of a link are one video.
    external_id   TEXT    NOT NULL,
    url           TEXT    NOT NULL,
    title         TEXT    NOT NULL,
    thumbnail_url TEXT,
    published_on  TEXT,
    account_id    INTEGER REFERENCES social_accounts (id) ON DELETE SET NULL,
    UNIQUE (platform, external_id)
) STRICT;

CREATE TABLE video_mods (
    video_id INTEGER NOT NULL REFERENCES videos (id) ON DELETE CASCADE,
    mod_uid  TEXT    NOT NULL REFERENCES mods (uid) ON DELETE CASCADE,
    PRIMARY KEY (video_id, mod_uid)
) STRICT, WITHOUT ROWID;

CREATE INDEX video_mods_by_mod ON video_mods (mod_uid);

-- One row per local day, holding the last values given that day. NULL is unknown.
CREATE TABLE video_stats (
    video_id INTEGER NOT NULL REFERENCES videos (id) ON DELETE CASCADE,
    day      TEXT    NOT NULL,
    views    INTEGER,
    likes    INTEGER,
    comments INTEGER,
    PRIMARY KEY (video_id, day)
) STRICT, WITHOUT ROWID;
```

A database opened by 0.3.0 cannot be reopened by 0.2.x: say so in the changelog.

## Core

- `domain/social.rs`: types exported to the interface with `ts-rs`.
- `social/links.rs`: a pure function from a pasted link to platform, kind (account or video), identifier and canonical link.
  Forms to accept: `youtube.com/watch?v=`, `youtu.be/`, `/shorts/`, `/live/`, `/@handle`, `/channel/UC…`;
  `tiktok.com/@name/video/<id>`, `/@name`; `instagram.com/reel/<code>`, `/p/<code>`, `/<name>`; with or without `www`, `m.` and
  tracking parameters. Short TikTok links (`vm.tiktok.com`) are refused with a message asking for the full link: following them
  would be a request to the website.
- `social/previews.rs`: trait `VideoPreviews`, one method, implemented over `https://www.youtube.com/oembed`. It is called only
  when the user adds a video, never in the background. Fixed host, short timeout, bounded answer, no redirect to another host.
- `storage/social.rs`, `queries/social.rs`: writes and reads. Reuse `counters::difference`, and follow `queries/account_gains.rs` for gains.
- Validation in the core, not only in the interface: `https` links of the known hosts, counters from 0 to 2^53, title of 1 to 200
  characters, no reading in the future.

## Commands

As described in the [development guide](../development.md#add-a-command). All take `memberId` first.

| Command | Returns |
|---|---|
| `social_overview` | accounts with their latest followers, videos with latest reading, gain and mods, totals |
| `save_social_account`, `delete_social_account`, `record_followers` | the account, or nothing |
| `preview_video(link)` | platform, canonical link, title and thumbnail when known |
| `save_video(id?, draft)`, `delete_video` | the video, or nothing |
| `record_video_stats(readings[])` | nothing. One transaction for the whole table of the screen |
| `mod_videos(modUid)` | the videos of a mod with their history, and its totals |

`dataChanged` is emitted after each write, so that open screens refresh.

## Interface

- **Videos** screen, route `videos`, between Mods and Analytics in the sidebar. List with thumbnail, title, platform, mods,
  latest figures and gain; filter by mod and by platform. Main action: *Add a video*. The tab bar of the phone layout already has six
  entries: reach the screen from Mods there instead of adding a seventh.
- **Add a video** (dialog): paste the link, check the title, tick the mods, type the first figures if wanted.
- **Update the figures**: one table with a row per video and three fields, prefilled with nothing, the previous value beside each.
  Tab goes from field to field, one button saves everything. This is the screen used every week: it has to be fast.
- **Page of a mod**: a *Videos* panel under the endorsements, with totals, the list, and *Attach a video*.
- **Social accounts**: in *Settings > Profiles*, under each profile.
- Empty states say what to do. Everything works at 390 px and with the keyboard. All texts exist in English and French.
- Thumbnails: the content security policy (`src-tauri/tauri.conf.json`, `img-src`) only knows Nexus Mods. Add `https://i.ytimg.com`
  and nothing else. Other platforms show an icon. No embedded player: it would load trackers.

## Work packages

The first one fixes the contract; two and three then run side by side, each in its own worktree and branch.

| # | Package | Owns | Difficulty |
|---|---|---|---|
| 1 | Contract: decision record 5, migration, domain types, command signatures returning errors, generated bindings, `NexusStatsApi` methods | `crates/core/src/domain`, `storage/migrations`, `src/app/core/ipc` | Demanding |
| 2 | Core: links, previews, storage, queries, commands, tests | the rest of `crates/core`, `src-tauri` | Standard, links and totals need care |
| 3 | Interface: sample data first (`src/testing/fake`), then screens, texts, tests | `src` except `core/ipc` | Standard |
| 4 | Assembly on a copy of a real database, documentation in both languages, screenshots, changelog, version 0.3.0 | documentation, version files | Standard |
| 5 | Independent review of the whole: rules above, migration, privacy, links given by the user | nothing | Demanding |

With little time, stop after a first useful version: packages 1 and 2 without social accounts, then the panel on the page of a mod
and the table to update the figures.

## Done when

- Two forms of the same link give one video; a link of another site is refused with a clear message.
- A mod with two videos, one without figures, shows the total of the other and "1 video without figures".
- A video attached to two mods counts once in the total of the profile.
- An existing 0.2.1 database opens, keeps every row, and moves to `user_version` 4. Tested in `storage/migrations.rs` as before.
- Adding a video works offline, with a title typed by hand. No test uses the network.
- The only new host contacted is `www.youtube.com`, on an action of the user, plus `i.ytimg.com` for images.
  `PRIVACY.md`, the README and the user guides say so.
- The checks of [CONTRIBUTING.md](../../CONTRIBUTING.md) pass.

## Before starting

- Try builds under another identifier **and** another product name, on a copy of the data:
  `--config '{"productName":"Trial","identifier":"io.github.lindecker-charles.nexus-stats.trial"}'`. The name is the key of the start
  with the system.
- The `audit` check of the CI fails because of `RUSTSEC-2026-0724`: `zbus` 5.x, used by three Tauri plugins on Linux, has no
  fixed version. It turns green when they move on; look for updates of these plugins first.

## Not verified

- Whether the exported files of YouTube Studio, TikTok Studio and Instagram could replace typing. Worth a look after A.
- Whether an Instagram token created by hand can be renewed without the secret of the app (option B).
- Whether the YouTube policies allow totals per mod for the owner of the channel (option B).

[yt-robots]: https://www.youtube.com/robots.txt
[yt-terms]: https://www.youtube.com/t/terms
[yt-policies]: https://developers.google.com/youtube/terms/developer-policies
[tt-review]: https://developers.tiktok.com/doc/app-review-guidelines
[ig-oembed]: https://developers.facebook.com/docs/instagram-platform/oembed
