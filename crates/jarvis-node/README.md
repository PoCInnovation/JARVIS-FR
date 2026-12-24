# `jarvis-node`

Agent natif exécuté sur la machine utilisateur. En v0, il s'agit d'un squelette exécutable relié à `jarvis-protocol`, prêt à accueillir la capture locale et les actions OS dans les phases suivantes.

## Arborescence

- `src/lib.rs` : `SERVICE_NAME` (`"jarvis-node"`) et `startup_banner() -> String`.
- `src/main.rs` : affiche la bannière de démarrage avec la version de la crate, `PROTOCOL_VERSION` et `DEFAULT_CORE_PORT`.
- `tests/startup.rs` : vérifie le contenu de `startup_banner()`.

## Commandes

```sh
cargo run -p jarvis-node
cargo test -p jarvis-node
```
