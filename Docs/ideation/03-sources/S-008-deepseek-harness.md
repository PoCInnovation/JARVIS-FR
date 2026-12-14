# Fiche Source — [S-008] DeepSeek Harness (`dsh`)

- **Organisation** : DeepSeek AI
- **Dépôt officiel** : https://github.com/deepseek-ai/deepseek-harness (Licence : **MIT**)
- **Fondation conceptuelle** : Cordis (`arXiv:2608.25512` — *A Programming Paradigm for Spatiotemporal Composability*)
- **Vérifié le** : 2026-12-14 (lecture directe du dépôt cloné)
- **Question liée** : `Q-011` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))

---

## 1. Architecture observée

- **Everything-is-a-plugin** : tout (adaptateur LLM, boucle agent, registre d'outils, journal de session *append-only*, *guard*, *sandbox*, *connector*, *credentials*, *identity*, *browser-use*, *computer-use*, *mcp*, *schedule*) est un plugin monté sur un contexte partagé (`ctx`) avec effets réversibles au déchargement.
- **3 domaines d'événements** : *Session events* (durables), *Agent events* (`pre-step`, `request`, `assistant-stream`, `turn-stopping`) et *Capability events* (`fs/*`, `tools/*`, `telemetry/*`), avec pipeline d'outils gardé (`pre-execute` $\rightarrow$ `execute` $\rightarrow$ `post-execute`).
- **Stack réelle** : monorepo **TypeScript / Node.js / pnpm + Electron** (~26 000 fichiers), en *developer preview* (breaking changes annoncés).

## 2. Apport pour Jarvis (Verdict)

- **Fork direct écarté** : incompatible avec [`D-001`](../05-decisions/D-001-stack-rust-gpui.md) (Rust + GPUI) et non conçu nativement pour les flux temps réel audio/vidéo/sentinelles.
- **Référence d'architecture retenue** : modèle « noyau minimal + ports/plugins réversibles », 3 domaines d'événements, journal *append-only* et pipeline gardé `pre/execute/post` transposés en Rust dans [`architecture-core-ports.md`](../00-cadrage/architecture-core-ports.md).
