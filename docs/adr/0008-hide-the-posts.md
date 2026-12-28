# 8. Hide the posts until Nexus Mods gives their number

Status: accepted (2026-12-28)

## Context

Typing the number of posts by hand ([record 5](0005-figures-typed-by-the-user.md)) is a chore that authors do not want
to do. Checked on 2026-12-28 whether signing in would give it:

- The GraphQL API has `ForumTopic.postsCount`, but no field leads to a topic from a mod or a user. Only collections have
  a comment thread. Signing in gives more rights on the same schema, not more fields.
- The REST API, used with a personal key, has 18 routes. None is about posts, comments or forums.
- No query reads the notifications of an account.

Only the website shows the number, and its terms forbid reading it with automated tools, signed in or not
([record 3](0003-stay-within-the-api.md)).

## Decision

- Posts are hidden everywhere: the page to type them, the tile and chart of a mod, the column and sort of the table, the
  cell of the daily summary. A single switch, `POSTS_SHOWN`, controls it.
- What was typed stays in `mod_posts`, and so does the code that reads and shows it.
- Nexus Mods is asked to give the number in its API, or to allow reading it on the pages of the author's own mods.

## Alternatives

- **A headless browser signed in as the author**, reading the notifications or the pages of the mods. Against the
  terms, it puts the account at risk, and every user of the app would be doing it.
- **Storing every post of each mod.** Messages and names of other people, when only the number is wanted.
- **Removing the feature and its table.** Everything would have to be written again if Nexus Mods gives the number.

## Consequences

- Nothing about posts is visible. Alerts, notifications and analytics never had them.
- If the API gives the number, it is stored in `mod_posts` like the typed one, and the switch is turned on.
