# Jarvis (`whelk`) : plan du POC

> **Statut** : proposition v1 du 14/12/2026, à valider en point d'avancement. Le [compte rendu de réunion](../ideation/00-cadrage/compte_rendu_de_r_union_projet_jarvis_ai.md) fait foi.
> **Liens** : [synthèse critique (les bonnes idées de chacun)](00-synthese-critique.md), [fonctionnalités primaires](01-fonctionnalites-primaires.md), [organisation GitHub](03-github-project.md), [architecture core/ports](../ideation/00-cadrage/architecture-core-ports.md).

---

## 1. Équipe et rôles

Rôles issus du CR, et premières tâches issues du second point d'équipe.

| Personne | Pôle (CR) | Semaine 1 (14 → 20/12/2026) |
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
    NODE["jarvis-node : micro, webcam, STT/TTS, fin de tour, gestes, souris plan B"]
    CLIENT["jarvis-client (GPUI ou webview, D-006) : layer passif / layer actif"]
  end
  subgraph DOCKER["Docker : port unique :7700 (transport D-002)"]
    CORE["jarvis-core : boucle agent + réflexion, pipeline gardé pre/execute/post"]
    JOURNAL[("Journal append-only")]
    HARNESS["Harness 8 composants (versionné)"]
    S1["System One : décisions rapides, modèles ouverts locaux (D-009)"]
  end
  API["Modèle frontière (API)"]
  REF["Experience Reflector (hors ligne)"]
  NODE -- "transcriptions, gestes, plan B" --> CORE
  CORE -- "UI générée en streaming + état des layers" --> CLIENT
  CLIENT -- "interactions" --> CORE
  CORE <--> S1
  CORE -- "si confiance basse" --> API
  API --> CORE
  CORE --> JOURNAL --> REF
  REF -- "harness v+1 si validation held-out OK" --> HARNESS
  HARNESS --> CORE
```

Points structurants :

1. **Le chemin critique ne contient aucune boucle coûteuse.** La réflexion est conditionnelle. *Propose–Probe–Compose* est exclu du temps réel ([C-001](../ideation/04-conclusions/C-001-harness2-usage-jarvis.md)). L'amélioration se fait hors ligne.
2. **Capture et rendu en natif, core en Docker** : c'est déjà le choix de l'architecture. Sous Windows, ça évite le passthrough webcam et micro vers un conteneur Linux. Un spike en phase 1 doit le confirmer.
3. **Seuls des événements légers remontent** (sentinelles locales). Le node envoie des gestes et des transcriptions, pas des images.
4. **Les annulations et les refus de confirmation sont des signaux d'apprentissage.** Ils sont écrits dans le journal et alimentent le Reflector. C'est la vérité terrain implicite d'une interface sans clavier.
5. **Les décisions courantes passent en cascade.** System One répond d'abord, en une passe. Le modèle frontière n'est appelé que si la confiance est sous un seuil, calibré sur notre jeu d'évaluation. C'est ce même seuil qui déclenche la réflexion conditionnelle. Les modèles sont ouverts et tournent en local ([S-009](../ideation/03-sources/S-009-modeles-system-one.md)) : aucune décision courante ne passe par le réseau. Les actions sensibles, elles, sont décidées par des règles à partir des métadonnées des capabilities : un modèle peut ajouter une confirmation, jamais en retirer.
6. **Le core, le node et le protocole sont en Rust** ([D-001](../ideation/05-decisions/D-001-stack-rust-gpui.md)). La technologie du client est rouverte (D-006, voir la [synthèse critique](00-synthese-critique.md)). Un modèle de gestes ou de STT disponible seulement en Python est soit exporté (ONNX, exécuté depuis Rust), soit encapsulé dans un worker supervisé derrière le protocole.

## 3. Décisions à acter

Chaque décision suit le circuit de [`Docs/ideation`](../ideation/README.md) : question, puis sources, puis conclusion, puis décision dans `05-decisions/`, avec le statut « Proposée » puis « Acceptée ». **Les numéros sont provisoires** : on prend le prochain libre au moment de la rédaction.

| Décision | Question | Recommandation de départ | Responsable | Phase |
|---|---|---|---|---|
| D-002 | Protocole et transport de `jarvis-protocol` (Q-011) | Les 3 domaines d'événements, dans un **contrat indépendant du transport**. QUIC sur `:7700` (proposition de Lucas et Chedli) si son intégration reste simple. Sinon, un transport local plus simple pour le POC, et QUIC au passage multi-machines. | Lucas & Chedli | 1 |
| D-003 | Format du journal *append-only* | Un événement par ligne avec `trace_id`, horodatage, domaine, étape, latence, tokens, signal utilisateur. Rejouable par le Reflector. | Édouard, avec Lucas & Chedli | 1 |
| D-004 | Politique d'auto-amélioration (C-001 vers une décision) | Le Reflector peut modifier seul skills, tool guidance, prompt et mémoire. Les **guardrails** passent toujours par une revue humaine. Aucune adoption sans la barrière held-out. | Édouard | 1 (design), 3 |
| D-005 | Vocabulaire de gestes du POC (Q-012) | 3 à 8 gestes, mesurés dans nos conditions | Triomphe | 1 (v0), 2 (mesuré) |
| D-006 | **Technologie du client** (réouverture partielle de D-001), grammaire des layers et composants autorisés (F-07, F-32) | **Spike comparatif entre GPUI et une webview** (par exemple Tauri : backend Rust, rendu web), sur le même prototype (zone passive, zone active, un composant généré). Critères : temps d'affichage d'un composant généré, latence, mémoire, vitesse de développement, fenêtres transparentes, compatibilité OpenUI. | Responsable du client | 2 |
| D-007 | STT, TTS et détection de fin de tour en français pour le POC (F-04, F-05, F-09) | Choisir sur des **mesures maison** (taux d'erreur par mot, latence au premier mot, fin de tour détectée à temps), pas sur les benchmarks publiés. Candidat pour la fin de tour : Smart Turn v2 ([S-009](../ideation/03-sources/S-009-modeles-system-one.md)) | Responsable de la voix | 2 |
| D-008 | Modèle frontière et passerelle API (F-18) | Passerelle neutre, pour que le fournisseur reste interchangeable | Lucas & Chedli | 2 |
| D-009 | Couche de décision System One (F-09, [S-009](../ideation/03-sources/S-009-modeles-system-one.md)) | On retient le patron (cascade calibrée) avec des modèles ouverts exécutés en local. Spike sur les intentions de notre jeu d'évaluation : (a) encodeur français (CamemBERTv2 ou ModernCamemBERT) affiné avec SetFit, (b) petit modèle de décision ouvert (Intern-Decision 0,8B ou 2B) servi par llama.cpp sur `/v1/systemone`, (c) modèle frontière seul, comme référence. Critères : latence sur nos machines, précision, calibration, mémoire, tenue en français. | Chedli & Édouard | 2 |

## 4. Calendrier : 6 mois, 6 phases, 26 semaines

**Horizon** : du 14/12/2026 au 13/06/2027.

**Capacité** : environ **un jour par semaine et par personne**. Sur 6 mois, ça fait un peu plus de 100 jours-personne bruts (4 personnes × 26 semaines), avant les congés et les examens. C'est peu : le périmètre P0 est calibré pour ça, et les P1 sont des bonus.

**Rythme : une semaine = un sprint = un milestone** (règle PoC Innovation, voir [getting-started](../../.github/getting-started.md)). Chaque personne a **une ou deux tâches par semaine**, soit environ une journée de travail. Pour que le rituel reste plus léger que le travail :

- **En début de semaine** (15 minutes) : chacun crée ses issues de la semaine à partir du modèle, et Pierre valide.
- **En fin de semaine** : on ferme ce qui est fini. Ce qui ne l'est pas passe à la semaine suivante : on change simplement son milestone.
- **Une release seulement si `main` a changé** dans la semaine.
- **En fin de phase**, toutes les 4 ou 5 semaines : point d'avancement avec Pierre.

Les 6 grandes étapes du plan deviennent des **phases d'environ un mois**. Les semaines 2 et 3 tombent pendant les fêtes : charge réduite.

| Phase | Semaines | Dates | Critère de sortie |
|---|---|---|---|
| **1. Fondations** | 1 à 5 | 14/12/2026 → 17/01/2027 | Workspace Rust (protocole, core, node, client) et CI. `jarvis-core` démarre dans Docker. Boucle de réflexion v0 en mode texte. Harness v0 et schéma de journal. Cartographie des gestes v0. |
| **2. Boucle bout en bout (texte)** | 6 à 9 | 18/01 → 14/02 | Une commande texte déclenche une action réelle via un port, et le journal est complet. Passerelle API. Jeu d'évaluation et baseline. Gestes mesurés dans nos conditions. Décisions D-002 à D-009 tranchées. |
| **3. Perception branchée** | 10 à 13 | 15/02 → 14/03 | Voix FR et au moins 3 gestes reçus par le core. Les décisions courantes passent par System One. Le client affiche le passif et l'actif. Plan B souris opérationnel. **Point go/no-go sur les P1.** |
| **4. Layers et UI générative** | 14 à 17 | 15/03 → 11/04 | UI générée en streaming dans le layer actif ; promotion et rétrogradation ; confirmation et annulation. **SC-1 et SC-3 passent.** |
| **5. Intelligence et performance** | 18 à 21 | 12/04 → 09/05 | Reflector v0 avec barrière held-out ; Heartbeat v0 si retenu au go/no-go ; latence mesurée. **SC-2 passe.** **Test comparatif avec clavier et souris réalisé.** |
| **6. Stabilisation et démo** | 22 à 25, puis 26 (démo) | 10/05 → 13/06 | SC-1 à SC-4 passent de façon répétable ; vidéo, rapport de mesures, release finale. |

**Point go/no-go sur les P1.** |
| **4. Layers et UI générative** | 7 et 8 | 15/03 → 11/04 | UI générée en streaming dans le layer actif ; promotion et rétrogradation ; confirmation et annulation. **SC-1 et SC-3 passent.** |
| **5. Intelligence et performance** | 9 et 10 | 12/04 → 09/05 | Reflector v0 avec barrière held-out ; Heartbeat v0 si retenu au go/no-go ; latence mesurée. **SC-2 passe.** **Test comparatif avec clavier et souris réalisé.** |
| **6. Stabilisation et démo** | 11, 12, puis une semaine de démo | 10/05 → 13/06 | SC-1 à SC-4 passent de façon répétable ; vidéo, rapport de mesures, release finale. |

**Point go/no-go (fin de phase 3, semaine 13, mi-mars)** : on compare la vitesse réelle de l'équipe au plan. Selon le résultat, on garde ou on coupe les P1, dans cet ordre : F-08 (Heartbeat), puis F-33 (déixis), puis F-17 (sentinelles), puis la démo SC-4 en live (remplacée par une démo sur journal enregistré). On ne coupe aucun P0.

### Tirer parti des abonnements Claude

Avec un jour par semaine, le premier coût est **la reprise de contexte** d'une semaine sur l'autre. Les abonnements Claude de l'équipe aident surtout là, à condition de cadrer leur usage :

- **Un `CLAUDE.md` à la racine du dépôt**. Il décrit l'architecture, les conventions (DCO, préfixes de commit, numérotation F/D/C/Q/S) et les règles (aucun chiffre sans source). Les quatre Claude de l'équipe partent ainsi du même contexte et produisent du code et des documents cohérents.
- **Reprendre la journée avec Claude** : lui faire résumer ses issues, les PR et les commits de la semaine écoulée avant de coder.
- **Code (Claude Code)** : squelettes Rust, tests, refactorings, première relecture. Règle : **toute PR, même générée, est testée et relue par un humain.**
- **Recherche** (Triomphe, Édouard) : la synthèse va vite, mais **chaque chiffre doit être vérifié dans la source primaire**, car un modèle peut citer une référence inexacte.
- **Pas de gain supposé d'avance** : on mesure la vitesse réelle sur les phases 1 et 2, et c'est elle qui décide des P1 au go/no-go.

## 5. Feuille de route par personne

Une **phase dure environ un mois** : 4 semaines, soit environ 4 jours de travail par personne (environ 3 pour la phase 1, qui compte 5 semaines dont 2 de fêtes).

### Chedli : `jarvis-core` (protocole, boucle, pipeline gardé)

| Phase | Étapes | Livrable |
|---|---|---|
| **1** | Workspace Cargo (`jarvis-protocol`, `jarvis-core`, `jarvis-node`, `jarvis-client`). `jarvis-protocol` v0 avec les 3 domaines *Session*, *Agent* et *Capability*. **Boucle de réflexion v0** en mode texte : interprétation, plan, outil factice, vérification, réponse. Chaque outil passe par `pre` / `execute` / `post`. | D-002 (avec Lucas), boucle v0 démontrable |
| **2** | Brancher la boucle sur de vrais ports (*Capability*). Réflexion **conditionnelle**. Écrire dans le journal (D-003). Pile d'annulation v0. Spike **D-009** avec Édouard (côté intégration). | Une commande texte produit une action réelle |
| **3** | Recevoir les transcriptions et les gestes du node. Exposer l'état des layers au client. **Brancher System One** : routage d'intention, garde des actions sensibles dans `pre-execute`, déclenchement de la réflexion conditionnelle. | La voix pilote la boucle |
| **4** | Confirmation des actions sensibles via le pipeline gardé. **Fusion déictique** (F-33) avec Triomphe. | SC-3 |
| **5** | Streaming de bout en bout et réflexion asynchrone. Intégrer le Heartbeat d'Édouard et le harness v+1 (rechargement à chaud). | Budget de latence tenu, ou écarts documentés |
| **6** | Robustesse face aux erreurs de perception ; stabilisation de la démo. | Démo |

### Lucas : `jarvis-node` et infra

| Phase | Étapes | Livrable |
|---|---|---|
| **1** | `compose.yaml` : `jarvis-core` dans Docker sur le port unique `:7700`. CI (build, test, clippy, fmt). **Spike `jarvis-node` natif sous Windows** : capture micro et webcam, connexion sortante vers le core. | Lancement en une commande ; spike documenté |
| **2** | Passerelle vers le modèle frontière (D-008). Port d'actions OS v0 (ouvrir ou basculer une application, ouvrir un document, créer une note). **Souris en plan B** : un mouvement de souris émet un événement de reprise en main et désactive les gestes. | Actions réelles ; plan B |
| **3** | **Voix**, si elle lui est attribuée : audio en streaming du node vers le core, STT FR (D-007). | La voix est branchée |
| **4** | TTS ; interruption par la parole (*barge-in*) si possible ; envoi simulé pour SC-3. | SC-1 complet à la voix |
| **5** | Profilage de la latence côté infra : chargement des modèles, démarrage à froid, réseau QUIC local. | Rapport de latence |
| **6** | Packaging de la démo : script de lancement, poste de démo ; release. | Démo |

### Édouard : harness, auto-amélioration, puis Heartbeat et mémoire

| Phase | Étapes | Livrable |
|---|---|---|
| **1** | Harness en **8 composants** (C-001), sous forme de dossier versionné. **Schéma du journal** (D-003) avec Lucas et Chedli, en y incluant les signaux utilisateur. **Design de l'auto-amélioration** (D-004) : Experience Reflector (S-006), SkillOpt-Sleep (S-002), barrière held-out. | Harness v0, D-003, D-004 proposée |
| **2** | **Jeu d'évaluation** (SC-1 à SC-3 en texte, avec des variantes, un jeu d'entraînement et un jeu held-out). **Outil de rejeu** qui note une version du harness (`Pass@1`, tokens par tâche, latence). **Baseline.** Spike **D-009** avec Chedli : précision et calibration de System One sur les intentions du jeu d'évaluation. | Baseline chiffrée sur nos scénarios |
| **3** | **Experience Reflector v0** hors ligne : il lit le journal, extrait des leçons et propose un diff sur les composants modifiables. | Premières propositions |
| **4** | **Barrière held-out** : adoption ou rejet ; versionnage et retour arrière du harness. Ajustement des seuils de confiance des gestes à partir des faux positifs (avec Triomphe). Lecture et design de **Heartbeat Thinking** (S-001, F-08). | Boucle d'amélioration fermée |
| **5** | **Heartbeat v0** : Thinker en lecture seule pendant l'écoute, **sur un petit modèle local** (sinon, coût en appels API mesuré avant adoption), avec blocage des actions mutantes à 100 %. Mesure de la Final Response Latency par rapport à la baseline. Mémoire de session minimale (F-11). | SC-4 préparé, gain de latence mesuré |
| **6** | Démo SC-4 ; rapport (gains, limites, coût en tokens). Note d'architecture mémoire (Q-008) pour l'après-POC. | Démo |

### Triomphe : gestes (piste parallèle), puis grammaire des layers

| Phase | Étapes | Livrable |
|---|---|---|
| **1** | Formuler Q-012 en **prompt RLEM** (format R-C-T-C-F). **Taxonomie des gestes par complexité** (format ci-dessous). **État de l'art** : pour chaque type de geste, modèles et jeux de données, précision publiée **avec la source et les conditions**, latence, matériel. Une fiche `S-0xx` par source retenue. **Recommandation v0** des gestes et de leur correspondance avec les actions et les layers. | `02-recherches/`, fiches S-0xx, conclusion C-00x v0 |
| **2** | **Banc de test dans nos conditions** : nos webcams, plusieurs éclairages, distances et mains. Mesurer la précision, les faux positifs par minute et la latence. | D-005 avec des mesures |
| **3** | Module gestes dans `jarvis-node` (Rust ; modèle exporté en ONNX ou worker supervisé, conformément à D-001). Mécanisme d'engagement. Désactivation par la souris (plan B). | Au moins 3 gestes branchés |
| **4** | **Grammaire gestes × layers** avec le responsable du client : ce qui est permis en passif et en actif, gestes continus (défilement). Pointage pour la fusion (F-33). | SC-1 au geste |
| **5** | **Test comparatif**, avec Pierre pour le volet produit : des novices réalisent SC-1 à SC-3 avec Jarvis puis au clavier et à la souris (temps, erreurs, SUS, fatigue). Données de faux positifs transmises à Édouard. | Rapport de test : la thèse est confirmée ou réfutée |
| **6** | Synthèse « quels gestes, dans quels cas » : C-00x finale. | Démo |

#### Format suggéré pour la cartographie (livrable de Triomphe en phase 1)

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
| `jarvis-protocol` v0 | Chedli & Lucas | tous | fin de phase 1 |
| Schéma du journal (D-003) | Édouard, avec Chedli & Lucas | tous | fin de phase 1 |
| Cartographie des gestes v0 | Triomphe | équipe et Pierre | fin de phase 1 |
| `docker compose up` documenté | Lucas | tous | fin de phase 1 |
| Jeu d'évaluation et outil de rejeu | Édouard | tous (non-régression) | Phase 2 |
| Événements gestes conformes au protocole | Triomphe | Chedli | Phase 3 |
| État des layers exposé par le core | Chedli | responsable du client | Phase 3 |
| Faux positifs par geste | Triomphe | Édouard | Phases 4 et 5 |
| Seuils de confiance System One calibrés | Édouard | Chedli | Phase 3 |
| Harness v+1 validé, Heartbeat v0 | Édouard | Chedli | Phase 5 |

## 7. Risques et parades

| Risque | Parade |
|---|---|
| **Personne n'implémente le client ni la voix**, alors que ce sont des P0 | Attribution au prochain point d'avancement |
| Le client GPUI entre en tension avec l'UI générative (les LLM génèrent du web ; OpenUI est en TypeScript), et GPUI est un framework jeune et peu documenté | Spike comparatif GPUI contre webview en phase 2 (D-006) |
| Aucun modèle de décision ouvert ne documente le français, et leurs chiffres sont publiés par les éditeurs | Étage réflexe sur un encodeur français ; mesures maison sur nos intentions (D-009) ; le modèle de décision n'est adopté que s'il fait mieux |
| Le point d'accès `/v1/systemone` de llama.cpp est en pré-release | Version de llama.cpp figée dans l'image Docker ; appel isolé derrière un port, pour changer de serveur sans toucher au core |
| **Sur-ingénierie** : fédération, QUIC, multi-maisons, synchronisation, au détriment de l'interaction | Séparer « POC » et « vision long terme » dans l'architecture. Tout ce qui ne sert pas SC-1 à SC-4 est reporté. |
| Latence cumulée (STT, API frontière, réflexion) | Réflexion conditionnelle, streaming, Heartbeat en phase 5, mesure dès la phase 2 |
| Faux positifs gestuels (*Midas touch*) | Engagement, seuil par geste, confirmation, plan B souris |
| Écart entre l'état de l'art publié et nos conditions réelles | Banc de test en phase 2, avant de figer D-005 |
| L'auto-amélioration régresse ou touche aux guardrails | Barrière held-out ; guardrails hors du périmètre du Reflector (D-004) |
| **Dispersion** : 31 features dans l'idéation | Le POC se limite à SC-1 à SC-4 ; tout le reste est hors POC (voir les fonctionnalités primaires, §3) |

## 8. Questions pour le prochain point d'avancement

1. Valider l'architecture finale et la faisabilité du module gestes (action prévue par le CR).
2. Responsables de la **voix** et du **client**.
3. **Valider les arbitrages de la [synthèse critique](00-synthese-critique.md)**, notamment : rouvrir D-001 pour le client, un contrat de protocole indépendant du transport, 3 gestes en P0, le test comparatif.
4. Date de la démo POC et validation des scénarios SC-1 à SC-4.
5. Le concept de **layers passif et actif** (F-32) est-il retenu comme principe d'organisation de l'UI générative ?
6. Matériel cible : webcam RGB simple ? GPU disponibles pour les modèles locaux ?
