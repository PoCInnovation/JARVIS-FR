# Architecture Core, Ports Pluggables & Fédération — Projet Jarvis

> **Pôle** : Architecture & Core (Lucas & Chedli)  
> **Statut** : Proposition structurée pour confrontation d'architecture  
> **Références** : [`D-001` Stack Rust + GPUI](../05-decisions/D-001-stack-rust-gpui.md) | [`S-005` Handy](../03-sources/S-005-handy.md) | [`S-008` DeepSeek Harness](../03-sources/S-008-deepseek-harness.md) | [`compte_rendu_de_r_union_projet_jarvis_ai.md`](./compte_rendu_de_r_union_projet_jarvis_ai.md)

---

## 1. Principes directeurs (Pourquoi ces choix ?)

| Choix architectural | Justification |
| :--- | :--- |
| **1 workspace Rust, 3 rôles combinables (`Core`, `Node`, `Client`)** | Unification du protocole (`jarvis-protocol`), sûreté mémoire, latence minimale et zéro duplication de code. |
| **`jarvis-core` agnostique (Docker par défaut en prod, natif en dev)** | N'expose qu'**un seul port réseau (`:7700` en QUIC)** : l'OS hôte reste propre (pas 50 ports ouverts) et ses services internes (mémoire, passerelle HA) restent isolés dans le réseau privé Docker. |
| **Connexions sortantes uniquement côté `jarvis-node`** | Chaque machine pilotée initie le tunnel vers `:7700`. **Zéro port entrant à ouvrir** sur les machines (fonctionne derrière NAT/box/pare-feu, en LAN ou via **Tailscale / Headscale**). |
| **QUIC multi-streams + Sentinelles locales** | Évite le *Head-of-Line Blocking* (la vidéo ne bloque jamais la voix). La vidéo brute est analysée sur place par le `Node` ; **seules les alertes légères** remontent au `Core`. |
| **Fédération frugale à 0 token** | Un `Core A` accède directement aux **ports déterministes** d'un `Core B` sans réveiller le LLM de `Core B` (évite de payer 2× les tokens et 2× la latence). |
| **Transposition de `dsh` (`S-008`) en Rust** | Noyau minimal + ports/plugins réversibles, 3 domaines d'événements (*Session*, *Agent*, *Capability*) et pipeline gardé (`pre-execute` $\rightarrow$ `execute` $\rightarrow$ `post-execute`). |

---

## 2. Schémas d'architecture & Interactions réseau

### 2.1 Topologie globale (Multi-machines & Multi-maisons)

```mermaid
flowchart LR
    subgraph ClientPoste["Poste Utilisateur (Natif OS)"]
        UI["jarvis-client (GPUI / CLI)"]
    end

    subgraph MaisonA["Maison A — Instance Principale"]
        subgraph DockerCoreA["Docker Compose (Réseau privé)"]
            CoreA["jarvis-core A\n(Port unique :7700 QUIC)"]
            MemA[("Mémoire + Journal\nAppend-Only")]
            HAA["Pont Home Assistant A\n(:8123)"]
            CoreA --- MemA
            CoreA --- HAA
        end
        NodeA["jarvis-node A (Natif)\nMicro, Webcam, Admin, Watcher réseau"]
    end

    subgraph MaisonB["Maison B — Site Autonome (Fédéré)"]
        CoreB["jarvis-core B (:7700 QUIC)\nCerveau de secours + Ports"]
        MemB[("Mémoire répliquée")]
        HAB["Home Assistant B"]
        NodeB["jarvis-node B (Natif)\nCaméras, Admin local"]
        CoreB --- MemB
        CoreB --- HAB
        NodeB -->|"Tunnel sortant QUIC"| CoreB
    end

    UI -->|"Stream QUIC (:7700)"| CoreA
    NodeA -->|"Tunnel sortant QUIC (:7700)"| CoreA
    CoreA <-->|"Tailscale / QUIC :7700\nAccès direct ports (0 token) + Sync mémoire"| CoreB
```

### 2.2 Flux réseau : Voix spéculative, Alerte sentinelle & Fédération 0-token

```mermaid
sequenceDiagram
    participant U as Utilisateur
    participant N as jarvis-node (Local)
    participant C1 as jarvis-core A (Cerveau)
    participant C2 as jarvis-core B (Passerelle Ports)
    participant HA as Home Assistant B

    Note over N: Sentinelle locale analyse webcam/caméras (0 octet envoyé au repos)
    U->>N: Parle ("Vérifie la caméra du garage de Maison B et allume la lumière")
    N->>C1: Stream QUIC #1 (Audio/STT partiel en temps réel)
    activate C1
    Note over C1: Heartbeat Thinking (toutes les 500ms) : lecture seule uniquement
    C1->>C2: Stream QUIC #2 : lecture port camera://garage (0 LLM sur Core B)
    C2-->>C1: Snapshot / Extrait vidéo
    U->>N: Fin de parole (VAD)
    N->>C1: Transcript final
    C1->>C2: Pipeline gardé (pre -> execute) : port ha://lumiere_garage (0 LLM sur Core B)
    C2->>HA: Commande locale (:8123)
    HA-->>C2: OK
    C2-->>C1: Résultat exécution
    C1-->>U: Réponse vocale (TTS) + UI générative vers jarvis-client (GPUI)
    deactivate C1
```

---

## 3. User Stories

1. **US-01 — Bureau sans clavier ni souris & Plan B instantané**
   - *En tant qu'*utilisateur à mon bureau, *je veux* piloter mes tâches à la voix et adapter mon écran en langage naturel (UI générative GPUI), *afin de* travailler sans friction — tout en pouvant bouger la souris à tout instant pour reprendre la main si l'IA se trompe.
2. **US-02 — Continuité en mobilité (hors domicile)**
   - *En tant qu'*utilisateur en déplacement, *je veux* que mon téléphone/PC portable se connecte via Tailscale/SSH bidirectionnel au port unique `:7700` de mon `jarvis-core`, *afin de* retrouver exactement le même contexte, ma mémoire et mes machines.
3. **US-03 — Pilotage multi-maisons à coût nul côté distant**
   - *En tant qu'*utilisateur ayant Jarvis dans Maison A et Maison B, *je veux* commander les appareils ou caméras de Maison B depuis Maison A sans que Core B ne réveille son LLM, *afin de* ne pas doubler la consommation de tokens ni la latence.
4. **US-04 — Résilience en cas de coupure réseau ou panne d'un Core**
   - *En tant qu'*utilisateur, *si* Maison B perd Internet (ou si le Core de Maison A tombe en panne), *je veux* que Maison B continue de gérer sa sécurité/domotique localement, et que l'autre Core possède déjà une copie complète de ma mémoire.
5. **US-05 — Surveillance passive sans saturation réseau**
   - *En tant qu'*utilisateur, *je veux* que mes caméras et mon trafic réseau soient surveillés en permanence par des sentinelles locales sur mes `jarvis-node`, *afin que* Jarvis ne soit réveillé que sur anomalie avérée, sans saturer mon réseau ni mon budget API.

---

## 4. Mémoire & Maintenance : Synchronisation et Tolérance aux pannes

### 4.1 Pourquoi pas du RAID entre deux machines ?
Le **RAID** (RAID 1, 5, 10) protège uniquement contre la panne d'un **disque dur physique sur une même machine** (au niveau bloc). Il ne fonctionne pas entre deux sites distants (Maison A et Maison B) et ne protège pas contre la perte complète d'une machine, un crash système ou une corruption applicative.

Pour que **« si un des cerveaux meurt, l'autre garde la totalité »** avec un protocole simple et robuste, on adopte une **réplication applicative asynchrone sur journal *append-only*** :

### 4.2 Stratégie de synchronisation (Simple, robuste, tolérante aux coupures)

1. **Journal d'événements *append-only* + SQLite (Source de vérité)** :
   - Toute écriture mémoire (faits, préférences, registre utilisateurs, historique de session) est enregistrée dans un **journal *append-only*** horodaté (avec ID monotone + identifiant du Core émetteur) et matérialisée dans une base locale légère (ex. SQLite).
2. **Réplication asynchrone delta sur Tailscale (protocole rudimentaire, fiable et sélectif)** :
   - Tant que `Core A` et `Core B` se voient sur Tailscale, ils s'envoient leurs nouveaux événements par delta (ex. réplication de WAL type `Litestream` / sync incrémentale sur stream QUIC dédié).
   - **Synchronisation granulaire (« Tout » ou à la carte)** : chaque événement du journal porte un **scope** (`memory.facts`, `users.registry`, `skills.evolved`, `config.system`, `snapshots.state`, `alerts.local`, `credentials.vault`). Depuis l'UI GPUI, l'utilisateur peut soit **cocher « Tout synchroniser »**, soit **cocher/décocher finement** ce qu'il veut partager ou garder strictement local à une machine/maison.
   - **Pourquoi asynchrone et non synchrone ?** En mode synchrone, si Maison B perd Internet, Maison A serait bloqué à chaque écriture mémoire. En mode **asynchrone**, chaque Core écrit immédiatement en local (latence ~0 ms) et **rattrape automatiquement le retard** dès que la connexion revient.
   - En cas de conflit sur un même fait (hors-ligne simultané), résolution déterministe par horodatage logique (*Last-Write-Wins* / fusion CRDT simple).
3. **Maintenance, Snapshots 24h (`F-24`) & Auto-amélioration (`F-25`)** :
   - **Snapshots 24h** : chaque Core génère un snapshot quotidien chiffré (état + base + configs) et le pousse en miroir sur le Core pair (et/ou stockage de sauvegarde).
   - **Propagation contrôlée des améliorations (`SkillOpt` / `Songe` / `Harness²`)** : les nouveaux *skills* ou adaptateurs LoRA entraînés hors-ligne ne sont répliqués vers l'autre Core **qu'après passage de la barrière de validation *held-out***, afin de ne jamais propager une régression sur les deux cerveaux simultanément.

---

## 5. Matrice de répartition des features (`F-01` à `F-31`)

Comment l'ensemble des fonctionnalités envisagées ([`features-possibles.md`](./features-possibles.md)) s'emboîte dans les 3 briques sans redondance :

| Brique | Rôle | Features hébergées |
| :--- | :--- | :--- |
| **`jarvis-node`** *(natif par machine)* | Capter, filtrer localement et exécuter | `F-01` (modèles webcam), `F-03` (vidéo continue), `F-04`/`F-05` (STT/TTS local ou remote), `F-14` (Code Mode), `F-17` (sentinelles locales), `F-19` (tunnel sortant QUIC/Tailscale/SSH bidirectionnel), `F-20` (télémétrie), `F-21` (droits admin locaux), `F-22` (watcher réseau), `F-28` (détection Plan B souris), `F-29` (gestes *side track*). |
| **`jarvis-core`** *(Docker `:7700` QUIC)* | Décider, protéger, mémoriser, connecter et fédérer | `F-02` (registre users/droits), `F-08` (*Heartbeat Thinking* lecture seule), `F-09` (modèle de déclenchement), `F-10` (alertes proactives), `F-11` (mémoire hybride), `F-12` (connecteurs multi-comptes), `F-13` (agent web rapide), `F-15` (R&D/solveurs), `F-16` (pont Home Assistant), `F-17` (pool d'événements), `F-18` (modèle frontière API + arbitrage Local/Remote), `F-23` (cloisonnement + `pre/execute/post`), `F-24` (snapshots 24h + journal *append-only*), `F-25` (auto-amélioration nocturne), `F-26` (compression tokens type RTK), `F-30` (fédération 0-token), `F-31` (sync granulaire par scopes). |
| **`jarvis-client`** *(app native GPUI)* | Afficher dynamiquement et garder l'humain maître | `F-04`/`F-05` (sélecteurs STT/TTS), `F-06` (retour vocal fluide & ton), `F-07` (UI générative GPUI type *OpenUI Lang*), `F-27` (vue dédiée licences), `F-28` (Plan B souris), `F-31` (cases à cocher de sync granulaire). |

### Parcours bout-en-bout type
1. **Arrivée au bureau** : `jarvis-node` identifie l'utilisateur (`F-01`) $\rightarrow$ `jarvis-core` applique ses permissions (`F-02`).
2. **Interaction vocale** : `jarvis-node` streame la voix (`F-04`) $\rightarrow$ `jarvis-core` pré-charge en spéculatif (`F-08`) via connecteurs (`F-12`) ou port d'un Core pair à **0 token** (`F-30`), puis compresse les sorties type RTK (`F-26`).
3. **Réponse & reprise en main** : `jarvis-client` affiche l'UI générée en streaming (`F-07`) et joue le TTS (`F-05`/`F-06`) ; un mouvement de souris reprend la main instantanément (`F-28`).
4. **Cycle nocturne (24h)** : `jarvis-core` génère son snapshot (`F-24`), valide ses améliorations *held-out* (`F-25`) et réplique uniquement les scopes cochés (`F-31`) vers le Core de secours.
