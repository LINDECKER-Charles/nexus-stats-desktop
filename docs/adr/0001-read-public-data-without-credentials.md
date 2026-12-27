# 1. Read public data without credentials

Status: accepted (2026-12-25)

## Context

The app needs the download and endorsement counts of the mods of one author. Three ways in:

| Option | What it takes | Verdict |
|---|---|---|
| Personal API key pasted by the user | A secret to store. The [acceptable use policy][aup] lists personal keys in a public-facing application as unacceptable outside testing. | Rejected |
| Nexus Mods SSO | An application slug issued by Nexus Mods after they review a test build. | Possible later |
| Public GraphQL API (`/v2/graphql`) | A username. | **Chosen** |

Measured on the public API without any credential: every public mod of a member with its counters,
the list of endorsers with the exact time, account totals and downloads per month.

## Decision

The app tracks an account from its username and never asks for a key or a password. Requests carry
`Application-Name` and `Application-Version`, as the policy asks. All access goes through the
`NexusApi` trait.

## Consequences

- No secret to protect: nothing to leak, nothing to revoke. Onboarding is one field.
- Any public account can be tracked, not only one's own.
- Hidden mods and per-mod unique downloads stay out of reach. They would need the SSO: a second
  `NexusApi` implementation sending the key, plus a slug from Nexus Mods.
- The policy asks public applications to contact Nexus Mods support with a test build. Done on
  2026-12-26 with version 0.1.0. Support answered on 2026-12-27 that the GraphQL API can be used
  without registering when no file is downloaded: the app needs no registration and no slug.
- The schema of the public API is not versioned. The client only requests the fields it uses and
  reports any GraphQL error instead of guessing.

[aup]: https://help.nexusmods.com/article/114-api-acceptable-use-policy
