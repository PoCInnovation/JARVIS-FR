# Fiche Source — [S-005] Handy (cjpais/Handy)

- **Dépôt officiel** : https://github.com/cjpais/Handy
- **Vérifié le** : 2026-11-30 (lecture directe du dépôt cloné)
- **Question liée** : `Q-001` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))

---

## 1. Contenu de la ressource

Application desktop **open-source, offline et écrite en Rust** (backend `src-tauri/src/`) dédiée à la transcription vocale (STT) locale :
- Filtrage du silence par **VAD** (Silero).
- Modèles supportés : **Whisper** (Small/Medium/Turbo/Large avec accélération GPU) et **Parakeet V3** (optimisé CPU).
- Architecture Rust particulièrement utile à réutiliser comme référence :
  - **Annuaire de modèles** : `src-tauri/src/catalog/catalog.json` et `catalog/mod.rs`.
  - **Gestion des modèles & métadonnées** : `managers/model.rs`, `managers/model_capabilities.rs`, `managers/gguf_meta.rs`.
  - **Supervision de moteurs d'inférence** : `engine_supervisor/` (`supervisor.rs`, `worker.rs`, `protocol.rs`).

## 2. Apport pour Jarvis

- Référence directe en **Rust** (`D-001`) pour concevoir notre **annuaire de modèles locaux/remote (`F-04`, `F-05`, `F-18`)**, leur téléchargement, la détection de capacités et leur lancement/supervision en processus isolés.
