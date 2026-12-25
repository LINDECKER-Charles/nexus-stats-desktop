## What and why

<!-- One topic per pull request. Link the issue it closes. -->

## Checks

- [ ] `npm run format:check`, `npm run lint`, `npm run test:ci` and `npm run build` pass
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass
- [ ] The generated IPC types are committed if a type of `crates/core/src/domain` changed
- [ ] New user-facing text exists in English and French
- [ ] Screenshots attached for a visual change
- [ ] `CHANGELOG.md` updated for a user-facing change
