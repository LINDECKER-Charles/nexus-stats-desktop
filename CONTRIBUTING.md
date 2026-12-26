# Contributing

Bug reports, ideas and pull requests are welcome. Security issues are reported privately, never in a public issue: see
[SECURITY.md](SECURITY.md). Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md).

Step-by-step recipes (add a command, a text, a table, a screen) are in the
[development guide](docs/development.md).

## Prerequisites

- Stable Rust, 1.95 or newer. `rust-toolchain.toml` adds `clippy` and `rustfmt`.
- Node.js 22.22.2 or newer, with the npm version pinned in `package.json`
  (`npm install --global npm@<version>`).
- The system libraries of [Tauri](https://v2.tauri.app/start/prerequisites/):
  - **Windows**: Microsoft C++ Build Tools ("Desktop development with C++") and WebView2 (part of Windows 11).
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`).
  - **Linux** (Debian, Ubuntu):

    ```sh
    sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev \
      libayatana-appindicator3-dev librsvg2-dev
    ```

## Run

```sh
npm ci
npx tauri dev   # or `cargo tauri dev` if you installed tauri-cli
```

To work on the interface only, `npm start` serves it at <http://localhost:4200> with sample data instead of the Rust
core. Add `?scenario=<name>` to the URL to display a particular state: `default`, `onboarding`, `empty`, `error`,
`offline`, `first-day`, `edge-cases`, `two-profiles` or `ten-profiles` (see `src/testing/fake/scenario.ts`). The accounts
to search for are `LanternSmith` and `PewterHeron`.

## IPC types

The types of `crates/core/src/domain` are generated into `src/app/core/ipc/bindings` by:

```sh
cargo test -p nexus-stats-core
```

Commit the result. Never edit these files by hand: CI fails when they are stale.

## Before a pull request

```sh
npm run format:check
npm run lint
npm run test:ci
npm run build
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI also audits dependencies (`cargo deny check`, `npm audit --omit=dev --audit-level=high`).

## Conventions

- **Commits** follow [Conventional Commits](https://www.conventionalcommits.org/), **written in French**, with the verb
  in the infinitive, a lowercase first letter, no final period and a subject of 72 characters at most:
  `feat(ui): ajouter le tri des mods`.
- **Scopes**: `core` (`crates/core`), `app` (`src-tauri`), `ui` (`src`), `i18n` (translations), `docs`. CI, build and
  maintenance commits (`ci`, `build`, `chore`) take no scope.
- **Branches**: `type/short-description` in kebab-case, without accents (`feat/mod-sorting`).
- One branch, one topic. Open the pull request against `main`.
- Keep `crates/core` free of Tauri, and Tauri imports inside `src/app/core/ipc`: see
  [docs/architecture.md](docs/architecture.md).
- New user-facing text exists in English and French.
- A decision that is costly to change gets a [decision record](docs/adr/README.md).
- By contributing, you agree that your work is published under the [MIT license](LICENSE).

## Releases

Set the same version in `Cargo.toml` and `package.json`, date its section in `CHANGELOG.md`, merge, then push the tag
`v<version>`. The `Release` workflow builds the installers with the third-party notices and prepares a draft release,
published by hand.
