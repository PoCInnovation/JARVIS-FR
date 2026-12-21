# `jarvis-core`

Noyau serveur de Jarvis. En v0, il expose un serveur HTTP/TCP minimal en `std::net` sur le port `7700` afin de valider le socle et le conteneur Docker sans préjuger de la décision transport `D-002`.

## Pourquoi HTTP/TCP en v0 ?

Ce choix est volontairement minimal et provisoire :

- **Décisions `D-002` et `D-006` encore ouvertes** : le transport définitif (`D-002`) doit être tranché avec l'équipe, et la technologie client (`D-006` : GPUI vs webview/Tauri) n'est pas encore fixée. Or ni QUIC brut ni gRPC natif ne sont directement consommables par une webview.
- **Zéro friction en mono-machine** : HTTP/TCP en `std::net` n'ajoute aucune dépendance externe, se teste immédiatement sous Linux (`curl`) et Windows 11 (`Invoke-RestMethod`), et évite dès l'issue #1 la gestion TLS/UDP (QUIC) ou la duplication `.proto` / `protoc` (gRPC).
- **Remplacement facile** : `jarvis-protocol` reste indépendant du transport et la couche réseau est isolée dans `src/http.rs` et `src/server.rs`. Pour les flux bidirectionnels du POC, WebSocket pourra s'appuyer sur le même port `:7700` ; QUIC reste pertinent pour la phase multi-machines post-POC.

## Arborescence

### Code (`src/`)

- `src/lib.rs` : déclarations de modules, `SERVICE_NAME` (`"jarvis-core"`) et ré-exports publics (`ConfigError`, `CoreConfig`, `CoreServer`, `ConnectionPermit`, `check_health`, `verify_health_response`).
- `src/main.rs` : point d'entrée CLI (serveur ou sonde `--healthcheck`).
- `src/config.rs` : `CoreConfig`, `ConfigError`, lecture UTF-8 stricte de l'environnement (`env::var_os`) et formatage hôte/port IPv6 (`format_host_port`).
- `src/http.rs` : `HttpResponse`, lecture bornée de la ligne de requête (`4096` octets max), parsing strict (`HTTP/1.0` ou `HTTP/1.1`, séparateur espace ASCII), routage et drainage à la fermeture.
- `src/health.rs` : `verify_health_response` (validation stricte du statut et du corps JSON attendu) et `check_health` (client TCP avec timeout de `2` s).
- `src/server.rs` : `ConnectionPermit` (limite RAII à `64` connexions concurrentes), `configure_stream` (timeout `5` s) et `CoreServer` (`bind`, `local_addr`, `serve_one`, `run` avec `thread::Builder` et backoff de `50` ms sur erreur `accept()`).

### Tests (`tests/`)

- `tests/common/mod.rs` : helper `start_ephemeral_server` sur port éphémère `127.0.0.1:0`.
- `tests/config.rs` : valeurs par défaut, hôtes custom, wildcards (`0.0.0.0`, `::`), IPv6 (`::1`) et rejet des ports invalides ou `0`.
- `tests/http.rs` : `GET /health` (`200`), en-têtes non-UTF-8 après la ligne de requête, `POST /health` (`405`), chemin inconnu (`404`) et requêtes malformées (`400`).
- `tests/health.rs` : rejet des réponses spoofées ou non-`200`, `check_health` sur serveur actif vs port fermé.
- `tests/server.rs` : limite et libération de `ConnectionPermit`, requêtes concurrentes synchronisées par `Barrier` sur `CoreServer::run`.

## Endpoints HTTP (v0)

| Requête | Statut | En-tête notable | Corps |
| :--- | :--- | :--- | :--- |
| `GET /health` | `200 OK` | `Content-Type: application/json` | `{"status":"ok","service":"jarvis-core","protocol_version":"0.1.0"}` |
| Autre méthode sur `/health` | `405 Method Not Allowed` | `Allow: GET` | `{"error":"method_not_allowed"}` |
| Autre chemin | `404 Not Found` | `Content-Type: application/json` | `{"error":"not_found"}` |
| Requête malformée | `400 Bad Request` | `Content-Type: application/json` | `{"error":"bad_request"}` |

## Configuration et CLI

| Variable | Défaut | Description |
| :--- | :--- | :--- |
| `JARVIS_CORE_HOST` | `127.0.0.1` (`0.0.0.0` dans Docker) | Adresse d'écoute TCP (IPv4 ou IPv6). Une valeur non-UTF-8 est rejetée. |
| `JARVIS_CORE_PORT` | `7700` | Port d'écoute TCP (`1..=65535`). Une valeur invalide, vide, `0` ou non-UTF-8 est rejetée. |

Mode sonde utilisé par le `HEALTHCHECK` Docker :

```sh
jarvis-core --healthcheck
```

## Commandes

```sh
cargo run -p jarvis-core
cargo test -p jarvis-core
```

Pour le lancement conteneurisé, utiliser `docker compose up --build` depuis la racine du dépôt (voir [`../../compose.yaml`](../../compose.yaml) et [`../../Dockerfile`](../../Dockerfile)).
