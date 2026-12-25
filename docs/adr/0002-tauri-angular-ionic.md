# 2. Tauri 2, Angular and Ionic on top of a Rust core

Status: accepted (2026-12-25)

## Context

Desktop first, with a phone version likely later. The app must poll in the background and raise
system notifications while using little memory.

## Decision

- **Tauri 2** hosts the UI in the system web view and targets Windows, macOS, Linux, Android and iOS
  from the same project.
- **The domain lives in its own crate** (`crates/core`) without any Tauri dependency, so it is tested
  without a window and reused as is on mobile.
- **Angular 22 + Ionic 9** for the UI: responsive layouts and touch-friendly controls, restyled with
  our own design tokens.
- **Types cross the IPC boundary through `ts-rs`**: Rust is the source of truth.

Desktop-only features (tray, start with the system, single instance) sit behind `#[cfg(desktop)]`.

## Alternatives

- **Electron + Capacitor**: two shells to maintain and a heavier runtime.
- **Tauri 3**: still in alpha.

## Consequences

- Rendering depends on the system web view: check Windows (WebView2), macOS (WebKit) and Linux
  (WebKitGTK).
- On mobile the operating system decides when background work runs, so the scheduler will need a
  platform-specific implementation there.
