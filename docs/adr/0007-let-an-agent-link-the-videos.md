# 7. Let an agent link the videos

Status: accepted (2026-12-27)

## Context

An author may have dozens of videos to link to their mods. They want an AI agent to be able to do it for them.

## Decision

- The executable is also an MCP server: started with `--mcp`, it answers on its standard input and output, without a
  window. Any agent that speaks this protocol can use it.
- It reads the profiles, the mods and the videos, and changes which videos are followed and linked. It cannot connect a
  platform, read an access, delete a profile or change a setting.
- It makes no request to the network and opens the same databases as the application, which notices the changes.
- Before any agent, the application suggests the mods itself, from the Nexus Mods links in the description of a video,
  then from its title. The user accepts or corrects them.

## Alternatives

- **A model called by the application.** It would need a key, cost money and send descriptions to a third party.
- **A local HTTP server.** Any page or program of the computer could reach it.

## Consequences

- No port is opened, and nothing runs unless the agent starts it.
- The databases are opened by two processes. Writes are short transactions, which SQLite already orders.
