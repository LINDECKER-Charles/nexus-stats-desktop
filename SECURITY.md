# Security policy

## Reporting a vulnerability

Report it privately through GitHub:
**[Report a vulnerability](https://github.com/LINDECKER-Charles/nexus-stats-desktop/security/advisories/new)**
(Security tab of the repository). Do not open a public issue or pull request.

Include the app version, your operating system, what happened and how to reproduce it. You will get an answer within
7 days. Please keep the issue private until a fixed release is published, or for 90 days after that answer, whichever
comes first. You will be credited in the advisory unless you prefer otherwise.

## Scope

In scope:

- The application (`crates/core`, `src-tauri`, `src`): for instance content from Nexus Mods (mod or member names,
  images, links) or from a video platform (titles, descriptions) executing code or escaping the content security policy,
  a link opened outside the allowed addresses, or a file written outside the application folders.
- The accesses to the video platforms: anything that would let one leave the credential store of the system, be written
  to a file or a log, or be obtained by another program during the consent in the browser.
- The MCP server: anything it would let an agent do beyond its five tools.
- The release pipeline (`.github/workflows/`): anything that could ship a tampered installer.

Out of scope: Nexus Mods and its API (report to Nexus Mods), and the absence of code signing, which is documented in
the README.

## Supported versions

Only the latest release gets fixes.
