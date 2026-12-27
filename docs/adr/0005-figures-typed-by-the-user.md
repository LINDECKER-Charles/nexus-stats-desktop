# 5. Let the user type what no public access gives

Status: accepted (2026-12-27)

## Context

Authors also publish videos about their mods, and want to see what these achieved next to the figures of the mods.
They want to follow the posts under each mod as well.

None of this can be read like the rest ([record 1](0001-read-public-data-without-credentials.md), [record
3](0003-stay-within-the-api.md)). Checked on 2026-12-27:

- YouTube, TikTok and Instagram give no counter through an official access without a key or a login.
- The API of Nexus Mods has no number of posts for a mod. It does give the title and thumbnail of a YouTube video.

## Decision

- The user types these figures: posts, followers, and the views, likes and comments of a video. One value per local
  day; typing again on the same day replaces it.
- A counter is compared with the previous time it was typed itself, however old, and the screen always says since
  when. One that was never typed is unknown, not zero.
- A pasted link is understood without asking any platform. Those that only a website can resolve, such as
  `vm.tiktok.com`, are refused with an explanation.
- The title and thumbnail of a YouTube video come from the API of Nexus Mods, once, when the user adds the video.
  Without an answer, the user types the title.
- Thumbnails of YouTube are loaded from `i.ytimg.com`. No player is embedded: it would load trackers.

## Alternatives

- **Automatic readings with credentials of the user.** Views, likes and comments would come by themselves for YouTube
  and Instagram. But each user would have to create a project and protect a key, figures read with a YouTube key may
  not be kept more than 30 days, and TikTok refuses apps for personal use. It can still be added on top: nothing would
  be lost.
- **Links without figures.** Simpler, but does not say what a video achieved.
- **The websites, the RSS feed of YouTube or an undocumented address.** Forbidden by their terms or their
  `robots.txt`.

## Consequences

- Record 1 still holds: no key, no login, and it works for the three platforms.
- These figures are only as regular as the user is. The screen where they are typed has to be fast.
- They never trigger an alert or a notification, and stay out of Analytics, whose comparisons need regular readings.
- One more host is contacted, `i.ytimg.com`, and the link of a YouTube video goes to `api.nexusmods.com`.
- If the API gains a counter of posts, it can fill the same table at each synchronisation.
