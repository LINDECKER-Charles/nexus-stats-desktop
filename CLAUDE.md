# Nexus Stats Desktop

Application desktop (Tauri 2, Rust, Angular 22, Ionic 9) qui suit les téléchargements et endorsements des mods Nexus Mods
d'un auteur à partir de son pseudo. Voir `README.md`, `docs/architecture.md` et `docs/adr/`.

- Non officielle : API publique uniquement, ni clé ni login (ADR 1). Dépôt open source : aucun secret.
- `crates/core` ignore Tauri ; `src` ne parle à Tauri que dans `core/ipc` ; aucun accès réseau côté UI hors images.
- Types IPC générés par `cargo test -p nexus-stats-core` : les committer, ne jamais les éditer.
- UI seule sur données fictives : `npm start` (`?scenario=`). Application : `npm run app:dev`,
  version de test à part (nom, données, accès) ; jamais `npx tauri dev`, qui ouvrirait les vraies données.
- Tout texte visible existe en français et en anglais (UI et notifications).

## commit

Carte `chemin → scope` (Conventional Commits en français). Les tests prennent le scope du code testé.

| Chemin | Scope |
|---|---|
| `crates/core/**` | `core` |
| `src-tauri/**` | `app` |
| `src/app/core/i18n/**` | `i18n` |
| `src/**` (autres), `public/**` | `ui` |
| `docs/**`, `*.md` | `docs` |
| `.github/workflows/**`, `.github/dependabot.yml` | `ci` (sans scope) |
| `scripts/**`, `Cargo.toml`, `Cargo.lock`, `package*.json`, `angular.json`, `tsconfig*.json`, `rust-toolchain.toml` | `build` (sans scope) |
| Configuration restante (`deny.toml`, `.editorconfig`, `.gitattributes`, `.github/ISSUE_TEMPLATE/**`…) | `chore` (sans scope) |

## Standards de code

- DRY, KISS, SOLID : une responsabilité par module, dépendances vers des abstractions (`NexusApi`, `Clock`,
  `NexusStatsApi`).
- Fichiers < 300 lignes, fonctions < 40 lignes (hors fichiers générés).
- Commentaires seulement pour le pourquoi.

## Tests

- Toute logique nouvelle ou corrigée est testée : `cargo test --workspace`, `npm run test:ci`.
- Aucun test ne touche le réseau réel (`wiremock`, doublures) ni l'horloge système (`Clock`).
- Avant de livrer : les contrôles de `CONTRIBUTING.md`.
