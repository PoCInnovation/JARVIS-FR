# Jarvis (`whelk`) : plan du POC

> **Statut** : proposition v1 du 14/12/2026, à valider en point d'avancement. Le [compte rendu de réunion](../ideation/00-cadrage/compte_rendu_de_r_union_projet_jarvis_ai.md) fait foi.
> **Liens** : [synthèse critique (les bonnes idées de chacun)](00-synthese-critique.md), [fonctionnalités primaires](01-fonctionnalites-primaires.md), [organisation GitHub](03-github-project.md), [architecture core/ports](../ideation/00-cadrage/architecture-core-ports.md).

---

## 1. Équipe et rôles

Rôles issus du CR, et tâches de la semaine issues du second point d'équipe.

| Personne | Pôle (CR) | Cette semaine (Sprint 1, du 14/12) |
|---|---|---|
| **Pierre** | Coordination et produit (hors équipe de 4) | Arbitrages ; consolidation de la vision hybride OS / UI générative |
| **Lucas** | Architecture et Core | Première boucle de réflexion et Docker, en binôme avec Chedli |
| **Chedli** | Architecture et Core | Première boucle de réflexion et Docker, en binôme avec Lucas |
| **Édouard** | Intelligence et mémoire | Auto-amélioration et harness |
| **Triomphe** | Manipulation : gestes (piste parallèle) | Cartographier la complexité des gestes et la précision des modèles de l'état de l'art pour chaque type de geste |

> **Répartition proposée dans le binôme**, à ajuster entre eux : **Chedli sur `jarvis-core`** (protocole, boucle, pipeline gardé), **Lucas sur `jarvis-node` et l'infra** (Docker, capture native, souris en plan B). C'est cohérent avec le modèle *Daemons & Workers* proposé par Lucas.
>
> **Trous de responsabilité** à combler au prochain point :
> - **Voix FR** (F-04, F-05, F-06) : aucun responsable.
> - **Client** (UI générative F-07 et layers F-32) : aucun responsable de l'implémentation. Pierre porte la vision, pas le code.
>
> Ce sont deux P0 de la démo.

## 2. Architecture du POC

C'est la version **une seule machine** de [`architecture-core-ports.md`](../ideation/00-cadrage/architecture-core-ports.md). La fédération, le multi-maisons et Tailscale viennent après le POC.

```mermaid
flowchart LR
  subgraph POSTE["Poste utilisateur (natif)"]
    NODE["jarvis-node : micro, webcam, STT/TTS, gestes, souris plan B"]
    CLIENT["jarvis-client (GPUI ou webview, D-006) : layer passif / layer actif"]
  end
  subgraph DOCKER["Docker : port unique :7700 (transport D-002)"]
    CORE["jarvis-core : boucle agent + réflexion, pipeline gardé pre/execute/post"]
    JOURNAL[("Journal append-only")]
    HARNESS["Harness 8 composants (versionné)"]
  end
  API["Modèle frontière (API)"]
  REF["Experience Reflector (hors ligne)"]
  NODE -- "transcriptions, gestes, plan B" --> CORE
  CORE -- "UI générée en streaming + état des layers" --> CLIENT
  CLIENT -- "interactions" --> CORE
  CORE <--> API
  CORE --> JOURNAL --> REF
  REF -- "harness v+1 si validation held-out OK" --> HARNESS
  HARNESS --> CORE
```

Points structurants :

1. **Le chemin critique ne contient aucune boucle coûteuse.** La réflexion est conditionnelle. *Propose–Probe–Compose* est exclu du temps réel ([C-001](../ideation/04-conclusions/C-001-harness2-usage-jarvis.md)). L'amélioration se fait hors ligne.
2. **Capture et rendu en natif, core en Docker** : c'est déjà le choix de l'architecture. Sous Windows, ça évite le passthrough webcam et micro vers un conteneur Linux. Un spike en Sprint 1 doit le confirmer.
3. **Seuls des événements légers remontent** (sentinelles locales). Le node envoie des gestes et des transcriptions, pas des images.
4. **Les annulations et les refus de confirmation sont des signaux d'apprentissage.** Ils sont écrits dans le journal et alimentent le Reflector. C'est la vérité terrain implicite d'une interface sans clavier.
5. **Le core, le node et le protocole sont en Rust** ([D-001](../ideation/05-decisions/D-001-stack-rust-gpui.md)). La technologie du client est rouverte (D-006, voir la [synthèse critique](00-synthese-critique.md)). Un modèle de gestes ou de STT disponible seulement en Python est soit exporté (ONNX, exécuté depuis Rust), soit encapsulé dans un worker supervisé derrière le protocole.

## 3. Décisions à acter

Chaque décision suit le circuit de [`Docs/ideation`](../ideation/README.md) : question, puis sources, puis conclusion, puis décision dans `05-decisions/`, avec le statut « Proposée » puis « Acceptée ». **Les numéros sont provisoires** : on prend le prochain libre au moment de la rédaction.

| Décision | Question | Recommandation de départ | Responsable | Sprint |
|---|---|---|---|---|
| D-002 | Protocole et transport de `jarvis-protocol` (Q-011) | Les 3 domaines d'événements, dans un **contrat indépendant du transport**. QUIC sur `:7700` (proposition de Lucas et Chedli) si son intégration reste simple. Sinon, un transport local plus simple pour le POC, et QUIC au passage multi-machines. | Lucas & Chedli | 1 |
| D-003 | Format du journal *append-only* | Un événement par ligne avec `trace_id`, horodatage, domaine, étape, latence, tokens, signal utilisateur. Rejouable par le Reflector. | Édouard, avec Lucas & Chedli | 1 |
| D-004 | Politique d'auto-amélioration (C-001 vers une décision) | Le Reflector peut modifier seul skills, tool guidance, prompt et mémoire. Les **guardrails** passent toujours par une revue humaine. Aucune adoption sans la barrière held-out. | Édouard | 1 (design), 3 |
| D-005 | Vocabulaire de gestes du POC (Q-012) | 3 à 8 gestes, mesurés dans nos conditions | Triomphe | 1 (v0), 2 (mesuré) |
| D-006 | **Technologie du client** (réouverture partielle de D-001), grammaire des layers et composants autorisés (F-07, F-32) | **Spike comparatif entre GPUI et une webview** (par exemple Tauri : backend Rust, rendu web), sur le même prototype (zone passive, zone active, un composant généré). Critères : temps d'affichage d'un composant généré, latence, mémoire, vitesse de développement, fenêtres transparentes, compatibilité OpenUI. | Responsable du client | 2 |
| D-007 | STT et TTS en français pour le POC (F-04, F-05) | Choisir sur des **mesures maison** (taux d'erreur par mot, latence au premier mot), pas sur les benchmarks publiés | Responsable de la voix | 2 |
| D-008 | Modèle frontière et passerelle API (F-18) | Passerelle neutre, pour que le fournisseur reste interchangeable | Lucas & Chedli | 2 |

## 4. Sprints

Chez PoC Innovation, **un sprint = un milestone** (voir [getting-started](../../.github/getting-started.md)). Les sprints durent une semaine. **Sprint 1 = semaine du 14/12** ; les dates suivantes sont à caler selon les congés et la date de démo.

| Milestone | Objectif (critère de sortie) |
|---|---|
| **Sprint 1 : Fondations** | Workspace Rust (protocole, core, node, client) et CI. `jarvis-core` démarre dans Docker sur `:7700`. Boucle de réflexion v0 en mode texte. Harness v0 et schéma de journal. Cartographie des gestes v0. |
| **Sprint 2 : Boucle bout en bout (texte)** | Une commande texte déclenche une action réelle via un port, et le journal est complet. Passerelle API. Jeu d'évaluation et baseline. Gestes mesurés dans nos conditions. Décisions D-002 à D-008 tranchées. |
| **Sprint 3 : Perception branchée** | Voix FR et au moins 3 gestes reçus par le core. Le client affiche le passif et l'actif. Plan B souris opérationnel. |
| **Sprint 4 : Layers et UI générative** | UI générée en streaming dans le layer actif ; promotion et rétrogradation ; confirmation et annulation. **SC-1 et SC-3 passent.** |
| **Sprint 5 : Intelligence et performance** | Reflector v0 avec barrière held-out ; Heartbeat Thinking v0 en lecture seule ; latence mesurée. **SC-2 passe.** **Test comparatif avec clavier et souris** réalisé. |
| **Sprint 6 : Démo POC** | SC-1 à SC-4 passent de façon répétable ; vidéo et rapport de mesures ; release. |

**Si l'échéance est plus courte**, on coupe dans cet ordre : F-08 (Heartbeat), puis F-33 (déixis), puis F-17 (sentinelles), puis la démo SC-4 en live (remplacée par une démo sur journal enregistré). On ne coupe aucun P0.

## 5. Feuille de route par personne

### Chedli : `jarvis-core` (protocole, boucle, pipeline gardé)

| Sprint | Étapes | Livrable |
|---|---|---|
| **1** | Workspace Cargo (`jarvis-protocol`, `jarvis-core`, `jarvis-node`, `jarvis-client`). `jarvis-protocol` v0 avec les 3 domaines *Session*, *Agent* et *Capability*. **Boucle de réflexion v0** en mode texte : interprétation, plan, outil factice, vérification, réponse. Chaque outil passe par `pre` / `execute` / `post`. | D-002 (avec Lucas), boucle v0 démontrable |
| **2** | Brancher la boucle sur de vrais ports (*Capability*). Réflexion **conditionnelle**. Écrire dans le journal (D-003). Pile d'annulation v0. | Une commande texte produit une action réelle |
| **3** | Recevoir les transcriptions et les gestes du node. Exposer l'état des layers au client. | La voix pilote la boucle |
| **4** | Confirmation des actions sensibles via le pipeline gardé. **Fusion déictique** (F-33) avec Triomphe. | SC-3 |
| **5** | Streaming de bout en bout et réflexion asynchrone. Intégrer le Heartbeat d'Édouard et le harness v+1 (rechargement à chaud). | Budget de latence tenu, ou écarts documentés |
| **6** | Robustesse face aux erreurs de perception ; stabilisation de la démo. | Démo |

### Lucas : `jarvis-node` et infra

| Sprint | Étapes | Livrable |
|---|---|---|
| **1** | `compose.yaml` : `jarvis-core` dans Docker sur le port unique `:7700`. CI (build, test, clippy, fmt). **Spike `jarvis-node` natif sous Windows** : capture micro et webcam, connexion sortante vers le core. | Lancement en une commande ; spike documenté |
| **2** | Passerelle vers le modèle frontière (D-008). Port d'actions OS v0 (ouvrir ou basculer une application, ouvrir un document, créer une note). **Souris en plan B** : un mouvement de souris émet un événement de reprise en main et désactive les gestes. | Actions réelles ; plan B |
| **3** | **Voix**, si elle lui est attribuée : audio en streaming du node vers le core, STT FR (D-007). | La voix est branchée |
| **4** | TTS ; interruption par la parole (*barge-in*) si possible ; envoi simulé pour SC-3. | SC-1 complet à la voix |
| **5** | Profilage de la latence côté infra : chargement des modèles, démarrage à froid, réseau QUIC local. | Rapport de latence |
| **6** | Packaging de la démo : script de lancement, poste de démo ; release. | Démo |

### Édouard : harness, auto-amélioration, puis Heartbeat et mémoire

| Sprint | Étapes | Livrable |
|---|---|---|
| **1** | Harness en **8 composants** (C-001), sous forme de dossier versionné. **Schéma du journal** (D-003) avec Lucas et Chedli, en y incluant les signaux utilisateur. **Design de l'auto-amélioration** (D-004) : Experience Reflector (S-006), SkillOpt-Sleep (S-002), barrière held-out. | Harness v0, D-003, D-004 proposée |
| **2** | **Jeu d'évaluation** (SC-1 à SC-3 en texte, avec des variantes, un jeu d'entraînement et un jeu held-out). **Outil de rejeu** qui note une version du harness (`Pass@1`, tokens par tâche, latence). **Baseline.** | Baseline chiffrée sur nos scénarios |
| **3** | **Experience Reflector v0** hors ligne : il lit le journal, extrait des leçons et propose un diff sur les composants modifiables. | Premières propositions |
| **4** | **Barrière held-out** : adoption ou rejet ; versionnage et retour arrière du harness. Ajustement des seuils de confiance des gestes à partir des faux positifs (avec Triomphe). Lecture et design de **Heartbeat Thinking** (S-001, F-08). | Boucle d'amélioration fermée |
| **5** | **Heartbeat v0** : Thinker en lecture seule pendant l'écoute, **sur un petit modèle local** (sinon, coût en appels API mesuré avant adoption), avec blocage des actions mutantes à 100 %. Mesure de la Final Response Latency par rapport à la baseline. Mémoire de session minimale (F-11). | SC-4 préparé, gain de latence mesuré |
| **6** | Démo SC-4 ; rapport (gains, limites, coût en tokens). Note d'architecture mémoire (Q-008) pour l'après-POC. | Démo |

### Triomphe : gestes (piste parallèle), puis grammaire des layers

| Sprint | Étapes | Livrable |
|---|---|---|
| **1** | Formuler Q-012 en **prompt RLEM** (format R-C-T-C-F). **Taxonomie des gestes par complexité** (format ci-dessous). **État de l'art** : pour chaque type de geste, modèles et jeux de données, précision publiée **avec la source et les conditions**, latence, matériel. Une fiche `S-0xx` par source retenue. **Recommandation v0** des gestes et de leur correspondance avec les actions et les layers. | `02-recherches/`, fiches S-0xx, conclusion C-00x v0 |
| **2** | **Banc de test dans nos conditions** : nos webcams, plusieurs éclairages, distances et mains. Mesurer la précision, les faux positifs par minute et la latence. | D-005 avec des mesures |
| **3** | Module gestes dans `jarvis-node` (Rust ; modèle exporté en ONNX ou worker supervisé, conformément à D-001). Mécanisme d'engagement. Désactivation par la souris (plan B). | Au moins 3 gestes branchés |
| **4** | **Grammaire gestes × layers** avec le responsable du client : ce qui est permis en passif et en actif, gestes continus (défilement). Pointage pour la fusion (F-33). | SC-1 au geste |
| **5** | **Test comparatif**, avec Pierre pour le volet produit : des novices réalisent SC-1 à SC-3 avec Jarvis puis au clavier et à la souris (temps, erreurs, SUS, fatigue). Données de faux positifs transmises à Édouard. | Rapport de test : la thèse est confirmée ou réfutée |
| **6** | Synthèse « quels gestes, dans quels cas » : C-00x finale. | Démo |

#### Format suggéré pour la cartographie (livrable Sprint 1 de Triomphe)

Axes de complexité à croiser :

- **Nature** : posture statique, geste dynamique (trajectoire) ou manipulation continue.
- **Fonction** (taxonomie de Karam & schraefel, 2005) : déictique, manipulatif, sémaphorique, gesticulation.
- **Mains** : une ou deux. **Finesse** : doigts, ou main et bras.
- **Coûts humains** : fatigue (*gorilla arm*), apprentissage, risque d'activation involontaire.

| Type de geste | Exemple | Modèles et jeux de données | Précision publiée (source, conditions) | Latence et matériel | Faux positifs | Fatigue | Verdict POC |
|---|---|---|---|---|---|---|---|
| Posture statique, une main | pouce levé | *à remplir* | *à remplir* | | | | |
| Dynamique, une main | balayage | | | | | | |
| Manipulation continue | pincer-glisser | | | | | | |
| Déictique | pointer un élément | | | | | | |
| Deux mains | écarter pour zoomer | | | | | | |

Pistes de départ, à vérifier : MediaPipe Hands et Gesture Recognizer ; les standards Meta cités dans le CR ; les jeux de données HaGRID, Jester, EgoGesture, IPN Hand, NVGesture. **N'inscrire que des chiffres sourcés.**

## 6. Interfaces entre personnes

| Livrable | De | À | Échéance |
|---|---|---|---|
| `jarvis-protocol` v0 | Chedli & Lucas | tous | fin Sprint 1 |
| Schéma du journal (D-003) | Édouard, avec Chedli & Lucas | tous | fin Sprint 1 |
| Cartographie des gestes v0 | Triomphe | équipe et Pierre | fin Sprint 1 |
| `docker compose up` documenté | Lucas | tous | fin Sprint 1 |
| Jeu d'évaluation et outil de rejeu | Édouard | tous (non-régression) | Sprint 2 |
| Événements gestes conformes au protocole | Triomphe | Chedli | Sprint 3 |
| État des layers exposé par le core | Chedli | responsable du client | Sprint 3 |
| Faux positifs par geste | Triomphe | Édouard | Sprints 4 et 5 |
| Harness v+1 validé, Heartbeat v0 | Édouard | Chedli | Sprint 5 |

## 7. Risques et parades

| Risque | Parade |
|---|---|
| **Personne n'implémente le client ni la voix**, alors que ce sont des P0 | Attribution au prochain point d'avancement |
| Le client GPUI entre en tension avec l'UI générative (les LLM génèrent du web ; OpenUI est en TypeScript), et GPUI est un framework jeune et peu documenté | Spike comparatif GPUI contre webview au Sprint 2 (D-006) |
| **Sur-ingénierie** : fédération, QUIC, multi-maisons, synchronisation, au détriment de l'interaction | Séparer « POC » et « vision long terme » dans l'architecture. Tout ce qui ne sert pas SC-1 à SC-4 est reporté. |
| Latence cumulée (STT, API frontière, réflexion) | Réflexion conditionnelle, streaming, Heartbeat en Sprint 5, mesure dès le Sprint 2 |
| Faux positifs gestuels (*Midas touch*) | Engagement, seuil par geste, confirmation, plan B souris |
| Écart entre l'état de l'art publié et nos conditions réelles | Banc de test en Sprint 2, avant de figer D-005 |
| L'auto-amélioration régresse ou touche aux guardrails | Barrière held-out ; guardrails hors du périmètre du Reflector (D-004) |
| **Dispersion** : 31 features dans l'idéation | Le POC se limite à SC-1 à SC-4 ; tout le reste est hors POC (voir les fonctionnalités primaires, §3) |

## 8. Questions pour le prochain point d'avancement

1. Valider l'architecture finale et la faisabilité du module gestes (action prévue par le CR).
2. Responsables de la **voix** et du **client**.
3. **Valider les arbitrages de la [synthèse critique](00-synthese-critique.md)**, notamment : rouvrir D-001 pour le client, un contrat de protocole indépendant du transport, 3 gestes en P0, le test comparatif.
4. Date de la démo POC et validation des scénarios SC-1 à SC-4.
5. Le concept de **layers passif et actif** (F-32) est-il retenu comme principe d'organisation de l'UI générative ?
6. Matériel cible : webcam RGB simple ? GPU disponibles pour les modèles locaux ?
