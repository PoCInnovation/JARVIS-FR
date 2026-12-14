# Synthèse d'idéation — Projet Jarvis (`whelk`)

> Document mis au propre pour présentation.  
> **Branche** : `dev/chedli` | **Méthode** : Idéation guidée par preuves scientifiques & benchmarks.

---

## 1. Pitch oral (version courte — ~90 secondes)

> **À utiliser pour expliquer le projet à l'oral :**
>
> « Le projet consiste à concevoir **Jarvis**, un assistant personnel intelligent multimodal (voix, vision webcam/vidéo) et connecté à notre environnement (machines, domotique via Home Assistant, vie numérique).
>
> Plutôt que de faire un simple wrapper autour d'un gros LLM qui coûte cher et répond lentement, on s'appuie sur **trois principes scientifiques** :
> 1. **Une orchestration frugale par pool d'événements** : au lieu de faire tourner des gros LLM en continu, on fait tourner en local de **petits modèles spécialisés** ou des algorithmes (webcam, caméras de surveillance, watcher de trafic réseau, capteurs) qui surveillent en permanence et n'alertent le modèle principal que quand un événement le justifie.
> 2. **Une latence vocale minimale par exécution spéculative** : inspiré du papier *Heartbeat Thinking*, Jarvis commence à raisonner et à lancer des outils en lecture seule *pendant* que l'utilisateur est encore en train de parler, et on rend les briques STT/TTS totalement modulaires.
> 3. **Une amélioration continue hors-ligne et contrôlée** : la nuit ou sur temps mort, l'agent consolide ses compétences et ses modèles locaux (pistes *SkillOpt*, *Songe*, *Harness²*) uniquement si des tests de validation prouvent un gain réel.
>
> Techniquement, **tout le système est écrit en Rust avec une interface GPUI** pour garantir performance, stabilité et sûreté mémoire — indispensable car Jarvis dispose d'un accès administrateur multi-machines, de tunnels sécurisés (Tailscale/Headscale) et d'une transparence complète sur ses licences. »

---

## 2. Vue d'ensemble structurée

### 2.1 Problème & Positionnement

| Limite des assistants actuels | Réponse architecturale de Jarvis |
| :--- | :--- |
| **Latence vocale élevée** (attente de la fin de parole avant d'agir) | Exécution spéculative pendant l'écoute ([`S-001` Heartbeat Thinking](./03-sources/S-001-heartbeat-thinking.md)), restreinte aux outils en lecture seule/idempotents |
| **Multi-LLM à la volée coûteux et lent** | **Pool d'événements** alimenté par des **sentinelles spécialisées locales** (petits modèles *on-device* type [`S-004` Desert Ant](./03-sources/S-004-desertant-models.md) + algorithmes) qui ne réveillent le modèle frontière API que sur alerte |
| **Appels d'outils unitaires lents & verbeux** | **Code Mode** (scripts complets type *Pagent*), agent web spécialisé rapide, et compression de tokens type **RTK** customisé |
| **Mémoire soit trop coûteuse, soit imprécise** | Mémoire hybride : contexte global $O(1)$ ([`Memorilla`](./03-sources/Memorilla.md)) + mémoire factuelle exacte (RAG/graphe) + rétention type *RMS agent* |
| **Sécurité faible sur accès étendus** | Séparation planification / exécution, registre d'utilisateurs par reconnaissance faciale/vocale, watcher réseau, snapshots 24h & logs immuables |

---

### 2.2 Stack technique & Décisions actées

- **Schéma détaillé Core / Ports / Fédération** : [`architecture-core-ports.md`](./00-cadrage/architecture-core-ports.md) (topologie Rust 3 rôles, QUIC `:7700`, fédération 0-token, sync mémoire *append-only*, user stories).
- **Langage & UI ([`D-001`](./05-decisions/D-001-stack-rust-gpui.md))** : **100 % Rust** pour le cœur et les services ; interface visuelle en **GPUI**.
- **Modèles & Inférence** :
  - **Cœur décisionnel principal** : modèle frontière via **API**.
  - **Sentinelles, STT & TTS** : exécutables en **local ou en remote**, avec sélecteur modulaire et annuaire/supervision inspirés de [`S-005` Handy](./03-sources/S-005-handy.md).
- **Réseau & Mobilité** : natif sur réseau local (LAN) ; accès distant via **Tailscale / Headscale** avec tunnel **SSH bidirectionnel** (type Orca) ou HTTP.
- **Domotique & Système** : intégration **Home Assistant** (appareils, capteurs, caméras) + accès administrateur multi-machines + connecteurs vie numérique multi-comptes (piste *Composio* vs maison).
- **Conformité** : vue dédiée dans l'application GPUI exposant **toutes les licences** (code, modèles, services).

---

### 2.3 Cartographie des fonctionnalités (`F-01` à `F-27`)

> Détail complet dans [`features-possibles.md`](./00-cadrage/features-possibles.md).

1. **Interface, Voix, Vision & Identité (`F-01`–`F-07`)** : vision webcam temps réel par modèles spécialisés, registre d'utilisateurs avec permissions par user, vidéo continue, sélecteurs modulaires STT/TTS, voix faible latence, HUD GPUI.
2. **Décision & Temps réel (`F-08`–`F-10`)** : exécution spéculative pendant la parole, modèle de déclenchement avant fin de parole, alertes proactives.
3. **Mémoire & Personnalité (`F-11`)** : mémoire hybride (*RMS agent* + *Memorilla* + RAG/graphe).
4. **Vie numérique & Exécution rapide (`F-12`–`F-15`)** : connecteurs multi-comptes (agenda, mail, notes, messageries), agent web rapide, *Code Mode* (scripts complets), copilote R&D/simulation.
5. **Orchestration, Domotique & Réseau (`F-16`–`F-20`)** : Home Assistant, pool d'événements + sentinelles locales, architecture hybride Local/Remote/API, LAN + Tailscale/Headscale SSH bidirectionnel, télémétrie.
6. **Sécurité, Résilience & Frugalité (`F-21`–`F-27`)** : accès admin multi-machines, watcher de trafic réseau entrant/sortant, cloisonnement par capacités, snapshots 24h & logs immuables, auto-diagnostic/réparation/amélioration hors-ligne, compression tokens type RTK, exposition des licences.

---

### 2.4 Base scientifique & Ressources vérifiées (`03-sources/`)

| ID | Ressource | Apport principal pour Jarvis |
| :--- | :--- | :--- |
| [`S-001`](./03-sources/S-001-heartbeat-thinking.md) | **Heartbeat Thinking** (`arXiv:2610.26233v1`) | Exécution spéculative pendant la parole (-36,4 % latence) ; impose de bloquer les actions non-idempotentes en spéculation. |
| [`Memorilla`](./03-sources/Memorilla.md) | **Memorilla** (Stanford, `arXiv:2610.21375`) | Contexte global en 16 tokens ($O(1)$), mais échoue sur les faits exacts $\rightarrow$ à coupler avec RAG/graphe. |
| [`S-002`](./03-sources/S-002-skillopt.md) | **SkillOpt** (Microsoft, NeurIPS 2026) | Optimise les *skills* hors-ligne (`SkillOpt-Sleep`) derrière validation *held-out* sans toucher aux poids. |
| [`S-003`](./03-sources/S-003-songe.md) | **Songe** (`sous-labs/songe`) | Fine-tuning LoRA local sur *idle compute* (*Quick/Deep Dream*) avec rollback. |
| [`S-004`](./03-sources/S-004-desertant-models.md) | **Desert Ant Models** | Catalogue de petits modèles *on-device* spécialisés par tâche (`Face`, `Ear`, `Clear`, `Redact`, etc.). |
| [`S-005`](./03-sources/S-005-handy.md) | **Handy** (`cjpais/Handy`) | Architecture Rust de référence pour l'annuaire de modèles et la supervision de workers d'inférence. |
| [`S-006`](./03-sources/S-006-harness2.md) | **Harness²** (Google Research, `arXiv:2610.14224`) | Découpage en 8 composants + *Experience Reflector* hors-ligne retenu ([`C-001`](./04-conclusions/C-001-harness2-usage-jarvis.md)) ; *Propose–Probe–Compose* écarté du temps réel. |
| [`S-007`](./03-sources/S-007-openui.md) | **OpenUI** (`thesysdev/openui`, MIT) | Langage *OpenUI Lang* pour Generative UI en streaming (-52,8 % à -67,1 % de tokens vs JSON) ; piste à adapter vers GPUI (`F-07`). |

---

### 2.5 Évaluation & Prochaines étapes

- **Métriques définies** ([`metriques-evaluation.md`](./00-cadrage/metriques-evaluation.md)) : latence vocale/perception, faux positifs des sentinelles, frugalité tokens & ratio local/API, exactitude mémoire (*Buried Clue*), sûreté (0 action mutante spéculative) et MTTR.
- **Recherches en attente (RLEM)** : 6 prompts prêts ([`P-001`](./01-prompts/P-001-interface-multimodalite-temps-reel.md) à [`P-006`](./01-prompts/P-006-securite-cloisonnement-resilience.md)) et 12 questions ouvertes ([`questions-ouvertes.md`](./00-cadrage/questions-ouvertes.md)) à traiter et convertir en conclusions (`04-conclusions/`) puis décisions (`05-decisions/`).
- **Répartition d'équipe ([CR de réunion](./00-cadrage/compte_rendu_de_r_union_projet_jarvis_ai.md))** :
  - **Lucas & Kévin (Chedli)** — Architecture & Core (noyau, ports pluggables, *daemons/workers*, instance mère).
  - **Édouard** — Intelligence & Mémoire (*Heartbeat thinking*, `Harness²`, mémoire).
  - **Triomphe** — Manipulation — Gestes (*side track*, état de l'art gestes simples).
  - **Pierre** — Coordination & Produit (vision hybride OS / UI générative).
