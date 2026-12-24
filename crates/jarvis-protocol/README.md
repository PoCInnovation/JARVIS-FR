# `jarvis-protocol`

Bibliothèque de contrat partagé entre `jarvis-core`, `jarvis-node` et `jarvis-client`. Elle reste indépendante du transport tant que la décision `D-002` n'est pas tranchée.

## API publique

- `PROTOCOL_VERSION: &str` (`"0.1.0"`) : version courante du contrat.
- `DEFAULT_CORE_PORT: u16` (`7700`) : port d'écoute par défaut de `jarvis-core`.
- `EventDomain` : énumération des 3 domaines d'événements (`Session`, `Agent`, `Capability`), avec `as_str(&self)` (`"session"`, `"agent"`, `"capability"`) et `Display`.
- `HealthStatus` : structure `{ status, service, protocol_version }` avec :
  - `HealthStatus::ok(service: &'static str) -> Self`
  - `HealthStatus::to_json(&self) -> String` (avec échappement JSON des guillemets, antislashs et caractères de contrôle).

## Arborescence

- `src/lib.rs` : constantes, `EventDomain`, `HealthStatus` et échappement JSON.
- `tests/protocol.rs` : tests des domaines d'événements, de la sérialisation JSON et de l'échappement.

## Tests

```sh
cargo test -p jarvis-protocol
```
