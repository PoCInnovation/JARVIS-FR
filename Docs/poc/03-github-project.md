# Jarvis (`whelk`) : organisation GitHub, mise en place manuelle

> **Statut** : proposition v1 du 14/12/2026.
> **Cadre** : on suit le [guide PoC Innovation](../../.github/getting-started.md) du dépôt. Ce document n'ajoute que ce qui est propre au POC Jarvis.
> **Liens** : [plan du POC](02-plan-poc.md), [fonctionnalités primaires](01-fonctionnalites-primaires.md).

---

## 0. Règles PoC à respecter (rappel de getting-started)

- **Un sprint = un milestone**, décrit avec le [modèle de milestone](../../.github/milestone_template.md).
- **Une tâche = une issue**, créée **depuis un modèle d'issue, jamais depuis le Project**. Elle apparaît automatiquement dans le Project (voir le workflow *Auto-add*, §4).
- **Chaque issue** a un milestone, un project, des labels et un assignee.
- **Chaque PR** est liée à une issue et au project, a des labels et un assignee, et **au moins un relecteur**.
- **Toutes les issues d'un sprint sont créées avant de le démarrer.** Aucune issue n'est ajoutée à un sprint en cours.
- **Chaque mise à jour de `main` donne lieu à une release.** Les PR portent un label `patch`, `minor` ou `major` (Release Drafter).

## 1. Préparer le dépôt (une fois, par un admin)

1. **Settings → Branches → protéger `main`** : PR obligatoire avec 1 approbation, checks verts et branche à jour, conversations résolues.
2. **Mettre à jour l'assignee par défaut** dans `.github/ISSUE_TEMPLATE/feature_request.yml` et `bug_report.yml` (ligne `assignees: - adrienfort # Update it`). Ça passe par une PR.
3. **Compléter `README.md` et `CONTRIBUTING.md`** (`[PROJECT'S NAME]`, `$REPOSITORY`) et la section **About** (description, topics). Également par PR.

## 2. Labels (Issues → Labels → New label)

| Famille | Labels | Remarque |
|---|---|---|
| **Standard PoC** (getting-started) | `bug` `bugfix` `chore` `documentation` `duplicate` `enhancement` `help wanted` `invalid` `major` `minor` `patch` `question` `triage` `wontfix` | Certains existent déjà par défaut sur GitHub ; créer les manquants |
| **Utilisé par les modèles** | `feature` | Ajouté automatiquement par le modèle *Feature Request*, et utilisé par Release Drafter |
| **Spécifiques Jarvis** (proposés) | `research` `decision` `spike` | Pour distinguer les tâches de recherche et de décision des tâches de code |

La **brique** (core, node, client…) et la **priorité** passent par des champs du Project plutôt que par des labels, pour ne pas surcharger la liste.

## 3. Milestones = sprints (Issues → Milestones → New milestone)

Pour chaque sprint : un titre, une **date d'échéance** (fin de semaine), et une **description** qui reprend le contenu de `.github/milestone_template.md` en remplissant *Objective*. La checklist *Overall* doit être cochée **avant** de démarrer le sprint, la checklist *Final Report* **avant** de démarrer le suivant.

Les sprints durent **2 semaines**, et deux sprints forment une **phase** d'environ un mois (voir [plan §4](02-plan-poc.md#4-calendrier--6-mois-6-phases-12-sprints-de-2-semaines)). L'*Objective* de chaque milestone reprend le critère de sortie de sa phase, plus ce qui est propre au sprint.

| Milestone (titre exact) | Dates | Date d'échéance |
|---|---|---|
| **Sprint 1 : Fondations** | 14/12/2026 → 03/01/2027 (3 semaines, fêtes) | 03/01/2027 |
| **Sprint 2 : Fondations** | 04/01 → 17/01 | 17/01/2027 |
| **Sprint 3 : Boucle texte** | 18/01 → 31/01 | 31/01/2027 |
| **Sprint 4 : Boucle texte** | 01/02 → 14/02 | 14/02/2027 |
| **Sprint 5 : Perception** | 15/02 → 28/02 | 28/02/2027 |
| **Sprint 6 : Perception** (go/no-go P1) | 01/03 → 14/03 | 14/03/2027 |
| **Sprint 7 : Layers et UI générative** | 15/03 → 28/03 | 28/03/2027 |
| **Sprint 8 : Layers et UI générative** | 29/03 → 11/04 | 11/04/2027 |
| **Sprint 9 : Intelligence et perf** | 12/04 → 25/04 | 25/04/2027 |
| **Sprint 10 : Intelligence et perf** | 26/04 → 09/05 | 09/05/2027 |
| **Sprint 11 : Stabilisation** | 10/05 → 23/05 | 23/05/2027 |
| **Sprint 12 : Stabilisation** | 24/05 → 06/06 | 06/06/2027 |
| **Démo POC** | 07/06 → 13/06 | 13/06/2027 |

> Crée tout de suite les 13 milestones avec leur titre et leur date d'échéance : ça donne la vue d'ensemble sur 6 mois. La description (*Objective* et checklist) se remplit pendant la planification de chaque sprint.

## 4. Le Project (organisation PoCInnovation → Projects → New project)

1. **Créer** un project avec la disposition **Board**, nommé « Jarvis (whelk) - POC ».
2. **Le lier au dépôt** : onglet *Projects* du dépôt → *Link a project*.
3. **Champ Status** (Settings → Status) : ajouter **Backlog** et **In Review** aux valeurs par défaut, ce qui donne Backlog, Todo, In Progress, In Review, Done.
4. **Champs personnalisés** (Settings → Custom fields → New field) :

   | Champ | Type | Valeurs |
   |---|---|---|
   | Priorité | Single select | P0, P1, P2 |
   | Brique | Single select | Protocole, Core, Node, Client, Infra, Harness, Voix, Gestes, Équipe |
   | Taille | Single select | S (une demi-journée de travail), M (une journée de travail), L (deux journées, soit tout le sprint d'une personne). Au-delà, on découpe. |
   | Feature | Text | F-xx, C-xxx ou Q-xxx concerné |

   Le sprint, c'est le **champ natif Milestone**. Inutile de créer un champ « Sprint ».
5. **Workflows** (menu `…` → Workflows) :
   - **Auto-add to project**, avec le filtre `is:issue,pr` sur le dépôt. C'est ce qui fait apparaître automatiquement les issues créées depuis les modèles.
   - **Item added to project** → Status = Backlog.
   - **Item closed** et **Pull request merged** → Done.
   - **Item reopened** → In Progress.
   - **Auto-archive items** (règle PoC : archiver les tâches à la clôture du milestone), ou archivage manuel à la clôture.
6. **Vues** :

   | Vue | Disposition | Réglages |
   |---|---|---|
   | Sprint courant | Board | colonnes = Status ; filtre `milestone:"Sprint 1 : Fondations"` |
   | Par personne | Table | groupé par Assignees ; filtre `-status:Done` |
   | Par sprint | Table | groupé par Milestone ; tri par Priorité |
   | Recherche et décisions | Table | filtre `label:research,decision,spike` |

## 5. Créer une issue (procédure à répéter)

1. **Issues → New issue → Feature Request**. Le titre est préfixé `[Feature]: ` et les labels `feature` et `triage` sont ajoutés automatiquement.
2. Remplir le modèle :
   - **Description** : le quoi et le pourquoi, avec un lien vers la feature F-xx.
   - **Expected behaviour** : les **critères d'acceptation** sous forme de cases à cocher.
   - **Environment** : par exemple « Windows 11, Rust stable », ou « N/A (recherche) ».
   - **Proposed solution** : la piste technique.
3. Dans la barre latérale :
   - **Assignees**.
   - **Labels** : retirer `triage` une fois l'issue catégorisée. Pour une tâche de recherche ou de décision, remplacer `feature` par `research` ou `decision`.
   - **Milestone**.
   - Dans le **Project** : Priorité, Brique, Taille, Feature.

## 6. Backlog à créer

Capacité : environ **2 jours de travail par personne et par sprint** (environ 1 au Sprint 1, à cause des fêtes). Tailles : S = une demi-journée, M = une journée, L = deux journées. **Cette répartition est une proposition**, à ajuster en planification de sprint.

### Sprint 1 : Fondations (14/12/2026 → 03/01/2027, fêtes)

| Titre (après `[Feature]: `) | Assignee | Labels | Prio | Brique | Taille | Critères d'acceptation |
|---|---|---|---|---|---|---|
| Workspace Cargo : jarvis-protocol, jarvis-core, jarvis-node, jarvis-client | Chedli | feature | P0 | Protocole | S | 4 crates squelettes ; `cargo build` et `cargo test` passent ; README développeur |
| D-002 : protocole et transport de jarvis-protocol | Lucas, Chedli | decision | P0 | Protocole | S | Contrat indépendant du transport ; choix du transport du POC justifié (QUIC ou plus simple) ; fiche dans `05-decisions/` ; Q-011 mise à jour |
| CI : build, test, clippy, fmt | Lucas | chore | P0 | Infra | S | Workflow sur chaque PR ; check exigé par la protection de `main` |
| D-003 : schéma du journal append-only | Édouard (avec Lucas et Chedli) | decision | P0 | Harness | S | Fiche de décision ; exemple de journal complet pour SC-1 |
| Harness en 8 composants v0 (C-001) | Édouard | feature | P0 | Harness | M | Un fichier par composant ; numéro de version ; chargé par le core (avec Chedli) |
| Prompt RLEM pour Q-012 (gestes) | Triomphe | research | P0 | Gestes | S | Prompt dans `01-prompts/` suivant le modèle ; Q-012 passée « En cours » |
| Taxonomie des gestes par complexité | Triomphe | research | P0 | Gestes | M | Tous les gestes candidats classés selon les axes du plan (§5) |

### Sprint 2 : Fondations (04/01 → 17/01/2027)

| Titre (après `[Feature]: `) | Assignee | Labels | Prio | Brique | Taille | Critères d'acceptation |
|---|---|---|---|---|---|---|
| jarvis-protocol v0 : domaines Session, Agent, Capability | Chedli | feature | P0 | Protocole | M | Types sérialisables, testés et documentés ; partagés avec toute l'équipe |
| Boucle de réflexion v0 (texte) avec pipeline gardé pre/execute/post | Chedli | feature | P0 | Core | L | Démo en ligne de commande ; un échec d'outil simulé est détecté et corrigé ; chaque étape émet un événement |
| jarvis-core sous Docker, port unique :7700 | Lucas | feature | P0 | Infra | M | `docker compose up` fonctionne ; procédure Windows documentée ; testé sur 2 postes |
| Spike : jarvis-node natif sous Windows (micro, webcam, connexion au core) | Lucas | spike | P0 | Node | M | Capture native qui fonctionne ; connexion sortante au core ; note de spike |
| D-004 : politique d'auto-amélioration | Édouard | decision, research | P1 | Harness | M | Ce qui est modifiable automatiquement et ce qui exige une revue humaine (guardrails) ; règle de la barrière held-out ; appui sur C-001, S-002, S-006 |
| État de l'art : modèles et précision par type de geste | Triomphe | research | P0 | Gestes | L | Matrice type × modèle ; une fiche S-0xx par source ; aucun chiffre sans source ni conditions de mesure |
| C-00x v0 : gestes recommandés et correspondance actions et layers | Triomphe | research | P0 | Gestes | S | 3 à 8 gestes justifiés ; tableau action × layer × geste × voix |
| Point d'avancement : architecture finale, faisabilité des gestes, responsables voix et client, date de démo | Pierre | question | P0 | Équipe | S | Décisions consignées ; responsables désignés ; SC-1 à SC-4 validés |

> **Chedli et Triomphe sont chargés au Sprint 2** : environ 3 jours prévus pour 2 disponibles. Si ça déborde, la fin de la boucle de réflexion et C-00x v0 glissent au Sprint 3. Le point d'avancement de Pierre se tient en fin de Sprint 2 : c'est la revue de la phase 1.

### Phase 2 : Sprints 3 et 4 (18/01 → 14/02/2027)

À répartir entre les Sprints 3 et 4 pendant la planification. Ça fait environ 4 jours par personne sur la phase.

| Titre (après `[Feature]: `) | Assignee | Labels | Prio | Brique | Taille | Critères d'acceptation |
|---|---|---|---|---|---|---|
| Boucle branchée sur des ports réels, avec réflexion conditionnelle | Chedli | feature | P0 | Core | M | Une commande texte ouvre réellement une note ; la réflexion ne se déclenche qu'en cas d'échec, de faible confiance ou d'action sensible |
| Écriture du journal et latence par étape | Chedli | feature | P0 | Core | M | Journal conforme à D-003 ; latence de chaque étape consultable |
| Pile d'annulation v0 | Chedli | feature | P0 | Core | M | Toute action réversible enregistre son inverse ; l'annulation est écrite dans le journal |
| D-008 et passerelle vers le modèle frontière | Lucas | feature, decision | P0 | Core | M | Fournisseur interchangeable par configuration ; réponses en streaming |
| Port d'actions OS v0 | Lucas | feature | P0 | Node | M | Ouvrir ou basculer une application ; ouvrir un document ; créer une note ; réversibilité déclarée |
| Souris en plan B : reprise en main et désactivation des gestes | Lucas | feature | P0 | Node | S | Un mouvement de souris émet un événement de reprise en main ; les gestes sont coupés |
| Jeu d'évaluation v0 (jeu d'entraînement et jeu held-out) | Édouard | feature | P0 | Harness | M | SC-1 à SC-3 en texte, au moins 3 variantes chacun ; critère de succès explicite |
| Outil de rejeu et baseline | Édouard | feature | P0 | Harness | L | `Pass@1`, tokens par tâche et latence pour une version donnée du harness ; baseline enregistrée |
| Banc de test des gestes dans nos conditions et D-005 | Triomphe | research, decision | P0 | Gestes | L | Précision, faux positifs par minute et latence sur nos webcams ; D-005 rédigée |
| Spike client : GPUI ou webview pour l'UI générative en layers, et D-006 | *à attribuer* | spike, decision | P0 | Client | L | Même prototype dans les deux technologies (zone passive, zone active, un composant généré par le modèle) ; mesures comparées (affichage, latence, mémoire, effort de développement) ; D-006 rédigée |
| Spike STT/TTS en français sur nos enregistrements, et D-007 | *à attribuer* | spike, decision | P1 | Voix | M | Taux d'erreur par mot et latence au premier mot pour chaque candidat ; Smart Turn v2 testé pour la fin de tour ; D-007 rédigée |
| D-009 et spike System One : encodeur français ou petit modèle de décision | Chedli, Édouard | spike, decision | P0 | Core | M | Jeu d'intentions tiré du jeu d'évaluation ; encodeur français affiné avec SetFit et Intern-Decision (llama.cpp `/v1/systemone`) comparés au modèle frontière seul (latence sur nos machines, précision, calibration, mémoire) ; seuil d'escalade vers le modèle frontière proposé ; D-009 rédigée |

> Les phases 3 à 6 se découpent en issues pendant la planification de chaque sprint, à partir de la [feuille de route par personne](02-plan-poc.md#5-feuille-de-route-par-personne).

## 7. Conventions de contribution (rappel de CONTRIBUTING)

- **Flux** : fork, branche, PR vers `PoCInnovation/JARVIS-FR`. Rebaser sur `main` avant de mettre à jour une PR.
- **Commits** signés DCO (`git commit -s`), à l'impératif, avec les préfixes `docs:`, `test:`, `chore:` ou `ci:`. Un commit correspond à un changement cohérent et compile seul (squash avant de merger).
- **PR** : remplir la checklist du modèle de PR. Ajouter un label `patch`, `minor` ou `major` pour Release Drafter.
