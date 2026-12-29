# 6. Read videos with the access of their author

Status: accepted (2026-12-27)

## Context

Authors publish videos about their mods, and want their views, likes and comments followed like the figures of the
mods: by themselves, with a history and alerts. Typing them was ruled out by the user.

No platform gives these counters without a key or a login. Checked at the source on 2026-12-27:

- **YouTube.** Figures read without the consent of the channel owner may not be kept more than 30 days. With it, they
  may be kept as long as the consent is checked every 30 days, and erased when it is withdrawn.
  The Analytics API gives the gains of each day. A project in
  *Personal mode* only works for the Google account that created it, without verification nor expiry.
- **Instagram.** Business and Creator accounts can be read by their owner without a review, with a token of 60 days
  that the application can renew without any secret.
- **TikTok.** A sandbox reads up to ten accounts added to it, without any review. Checked again on 2026-12-28: the
  review of a published application refuses those for private or personal use, so the sandbox is the only way. Its
  documentation says neither how long a sandbox lasts nor that it gives the real figures.

## Decision

- [Record 1](0001-read-public-data-without-credentials.md) still holds for Nexus Mods. Videos are an option on top of
  it: whoever does not connect a platform sees no difference, and no request goes to it.
- Each user brings their own access: the client of their own project (YouTube, TikTok) or their own token (Instagram).
  Nothing secret is in the repository or in the installers.
- Only the account of the user is read, with read-only scopes.
- Accesses are kept in the credential store of the system, never in a database, a log or the UI.
- Updated 2026-12-29. Preserve original readings and reports. The private daily summary can
  also compare readings of the same counter on a video and total one platform at a time,
  following the [examples of acceptable metrics](https://developers.google.com/youtube/terms/developer-policies-guide#acceptable_metrics).
  Identify observed changes and missing data in the UI.
- What was read on a platform is erased when the user disconnects it, and 30 days after its last accepted access.
- Videos are read apart from Nexus Mods. A platform that fails never delays nor fails a synchronisation.

## Alternatives

- **Figures typed by the user.** No access to manage, but the user would have to do it every week.
- **One key for everybody.** It would have to be in an open source repository, and share one quota.
- **The websites, the RSS feed of YouTube or an undocumented address.** Forbidden by their terms or their
  `robots.txt`.

## Consequences

- Connecting YouTube takes a few minutes the first time. The guide of the application has to be exact.
- New hosts are contacted, only for the platforms that are connected: see `PRIVACY.md`.
- The privacy page has to say what is read, where it is kept and how to withdraw the access.
