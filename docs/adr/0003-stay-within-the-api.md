# 3. Read figures from the API only, never from the website

Status: accepted (2026-12-25)

## Context

The public API has no history of downloads per mod. The website does: the "Stats" tab of a mod page draws its daily
downloads and page views from a JSON file served without authentication by `staticstats.nexusmods.com`. Reading it would
give complete charts from the first day.

The [terms of service][tos] of Nexus Mods (section 11, read on 2026-12-25) forbid collecting data from the site with
automated tools, whatever the purpose. The site is defined there with all its subdomains. An exemption can be requested
from their support.

## Decision

The app reads figures from `api.nexusmods.com` only. It builds the daily history of downloads from its own readings and
uses what the API dates itself: endorsements and monthly account downloads.

## Alternatives

- **Read the file anyway, once a day per mod.** Light and public, but against the terms, and every user of the app would
  be doing it.
- **Let the user import the figures by hand.** Possible later, if there is demand.

## Consequences

- Daily downloads start on the first day of tracking and have gaps when the app does not run.
- Page views per mod are not available.
- With a written agreement from Nexus Mods, the file would become another source behind the `NexusApi` trait.

[tos]: https://help.nexusmods.com/article/18-terms-of-service
