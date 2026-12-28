# 5. Let the user type the number of posts

Status: superseded by [8](0008-hide-the-posts.md)

## Context

Authors want to follow the posts under each mod. The API of Nexus Mods has no such number, and the website may not be
read instead ([record 3](0003-stay-within-the-api.md)).

## Decision

- The user types the number of posts of a mod. One value per local day; typing again on the same day replaces it.
- It is compared with the previous time it was typed, however old, and the screen always says since when. One that was
  never typed is unknown, not zero.

## Consequences

- These figures are only as regular as the user is. The screen where they are typed has to be fast.
- They never trigger an alert or a notification, and stay out of Analytics, whose comparisons need regular readings.
- If the API gains a counter of posts, it can fill the same table at each synchronisation.
