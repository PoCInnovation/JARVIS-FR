# `jarvis-client`

Client utilisateur de Jarvis. En v0, il s'agit d'un squelette exécutable relié à `jarvis-protocol`, sans dépendance graphique tant que le choix technique du client (`D-006`) n'est pas tranché.

## Arborescence

- `src/lib.rs` : `SERVICE_NAME` (`"jarvis-client"`) et `startup_banner() -> String`.
- `src/main.rs` : affiche la bannière de démarrage avec la version de la crate, `PROTOCOL_VERSION` et `DEFAULT_CORE_PORT`.
- `tests/startup.rs` : vérifie le contenu de `startup_banner()`.

## Commandes

```sh
cargo run -p jarvis-client
cargo test -p jarvis-client
```
