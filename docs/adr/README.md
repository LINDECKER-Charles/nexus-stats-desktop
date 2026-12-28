# Decision records

One file per decision that is costly to change: its context, what was chosen, what was rejected and what follows.

| # | Decision | Status |
|---|---|---|
| [1](0001-read-public-data-without-credentials.md) | Read public data without credentials | Accepted |
| [2](0002-tauri-angular-ionic.md) | Tauri 2, Angular and Ionic on top of a Rust core | Accepted |
| [3](0003-stay-within-the-api.md) | Read figures from the API only, never from the website | Accepted |
| [4](0004-one-database-per-profile.md) | One database per profile | Accepted |
| [5](0005-figures-typed-by-the-user.md) | Let the user type the number of posts | Superseded by 8 |
| [6](0006-read-videos-with-the-access-of-their-author.md) | Read videos with the access of their author | Accepted |
| [7](0007-let-an-agent-link-the-videos.md) | Let an agent link the videos | Accepted |
| [8](0008-hide-the-posts.md) | Hide the posts until Nexus Mods gives their number | Accepted |

To add one, copy the headings of an existing record (*Context*, *Decision*, *Alternatives*, *Consequences*), take the
next number and list it here. A record is not rewritten when the decision changes: a new one replaces it, and the old
one gets the status "Superseded by".
