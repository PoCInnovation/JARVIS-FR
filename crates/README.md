# Workspace Rust (`crates/`)

Ce dossier regroupe les 4 crates du workspace Rust défini dans [`../Cargo.toml`](../Cargo.toml).

## Conventions communes (v0)

- **Édition Rust** : `2024` (testé avec `rustc 1.95.0`).
- **Dépendances externes** : aucune en v0 (bibliothèque standard uniquement).
- **Lints workspace** : `unsafe_code = "forbid"`, `clippy::all = "deny"`.
- **Séparation code / tests** : `src/` ne contient que le code du projet ; tous les tests vivent dans le sous-dossier `tests/` de chaque crate.

## Crates

| Crate | Type | Dépendance interne | Rôle (v0) |
| :--- | :--- | :--- | :--- |
| [`jarvis-protocol`](./jarvis-protocol/README.md) | Bibliothèque | — | Contrat partagé indépendant du transport (version, port, domaines d'événements, statut de santé). |
| [`jarvis-core`](./jarvis-core/README.md) | Bibliothèque + binaire | `jarvis-protocol` | Noyau serveur exposant un endpoint HTTP/TCP minimal `/health` sur `:7700`. |
| [`jarvis-node`](./jarvis-node/README.md) | Binaire + bibliothèque | `jarvis-protocol` | Squelette de l'agent natif local (capture et actions OS dans les phases suivantes). |
| [`jarvis-client`](./jarvis-client/README.md) | Binaire + bibliothèque | `jarvis-protocol` | Squelette du client utilisateur (choix UI ouvert en `D-006`). |

## Commandes workspace

```sh
cargo build --workspace
cargo test --workspace
make verify
```

`make verify` enchaîne `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` et `cargo build --workspace`.
