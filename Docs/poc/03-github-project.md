# Jarvis (`whelk`) : organisation GitHub, mise en place manuelle

> **Statut** : proposition v1 du 14/12/2026.
> **Cadre** : on suit le [guide PoC Innovation](../../.github/getting-started.md) du dépôt. Ce document n'ajoute que ce qui est propre au POC Jarvis.
> **Liens** : [plan du POC](02-plan-poc.md), [fonctionnalités primaires](01-fonctionnalites-primaires.md).
> **Choix** : pas de GitHub Project. Le suivi se fait avec les issues, les labels et les milestones hebdomadaires (§4).

---

## 0. Règles PoC à respecter (rappel de getting-started)

- **Un sprint = une semaine = un milestone**, décrit avec le [modèle de milestone](../../.github/milestone_template.md).
- **Une tâche = une issue**, créée **depuis un modèle d'issue**.
- **Chaque issue** a un milestone, des labels et un assignee.
- **Chaque PR** est liée à une issue (`Closes #12`), a des labels et un assignee, et **au moins un relecteur**.
- **Les issues de la semaine sont créées en début de semaine**, avant de commencer. Une tâche non finie passe à la semaine suivante : on change son milestone.
- **Écart assumé** : le guide PoC demande aussi un GitHub Project. On s'en passe : pour une équipe de 4, les milestones hebdomadaires suffisent.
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

La **brique**, la **priorité** et la **taille** ne sont pas suivies dans GitHub : elles servent à planifier, dans le backlog (§6).

## 3. Milestones = semaines

Un milestone par semaine, du lundi au dimanche : **26 milestones**, du 14/12/2026 au 13/06/2027. Le titre donne le numéro de la semaine, son lundi et sa phase, par exemple `Semaine 1 (14/12) : Fondations`. La description reprend `.github/milestone_template.md`, avec un *Objective* tiré du critère de sortie de la phase ([plan §4](02-plan-poc.md#4-calendrier--6-mois-6-phases-26-semaines)).

| Phase | Semaines | Dates |
|---|---|---|
| 1. Fondations | 1 à 5 (2 et 3 : fêtes) | 14/12/2026 → 17/01/2027 |
| 2. Boucle texte | 6 à 9 | 18/01 → 14/02 |
| 3. Perception | 10 à 13 (13 : go/no-go P1) | 15/02 → 14/03 |
| 4. Layers et UI générative | 14 à 17 | 15/03 → 11/04 |
| 5. Intelligence et perf | 18 à 21 | 12/04 → 09/05 |
| 6. Stabilisation | 22 à 25 | 10/05 → 06/06 |
| Démo POC | 26 | 07/06 → 13/06 |

La checklist *Overall* se coche en début de semaine, une fois les issues créées et assignées. La checklist *Final Report* se coche en fin de semaine ; une case sans objet (une release alors que `main` n'a pas changé) reste vide.

## 4. Suivre l'avancement, sans Project

- **La page du milestone de la semaine** (Issues → Milestones) : issues ouvertes et fermées, avec un pourcentage d'avancement. C'est le tableau de bord de la semaine.
- **Par personne** : dans Issues, filtre `is:open assignee:<login>`.
- **Une issue se ferme par sa PR** : on écrit `Closes #12` dans la description de la PR, et l'issue se ferme toute seule au merge. Une tâche de recherche sans code se ferme à la main, avec un lien vers le document produit.
- **« En cours »** : il n'y a pas de colonne pour ça. Ouvrir une PR en brouillon (*draft*) dès qu'on commence suffit à le montrer.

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

## 6. Backlog

Capacité : environ **une journée par personne et par semaine**. Tailles : S = une demi-journée, M = une journée. Une tâche plus longue se découpe sur plusieurs semaines. **Cette répartition est une proposition** : chacun ajuste ses tâches en début de semaine. Une issue décrit **le résultat attendu, pas la manière de faire** : seul le critère « terminé quand… » doit être précis.

### Semaine 1 (14 → 20/12/2026) : à créer maintenant

Tâches décidées au second point d'équipe. Lucas et Chedli travaillent en binôme : le workspace passe en premier, puisque la boucle s'appuie dessus.

| Titre (après `[Feature]: `) | Assignee | Labels | Prio | Brique | Taille | Critères d'acceptation |
|---|---|---|---|---|---|---|
| Workspace Rust et jarvis-core sous Docker (v0) | Lucas | feature | P0 | Infra | M | Les 4 crates (`jarvis-protocol`, `jarvis-core`, `jarvis-node`, `jarvis-client`) compilent ; `docker compose up` démarre jarvis-core sur le port 7700 ; la procédure de lancement est dans le README |
| Première boucle de réflexion, en mode texte (v0) | Chedli | feature | P0 | Core | M | Une demande tapée en ligne de commande traverse les étapes interprétation, plan, action factice, vérification et réponse ; chaque étape est visible dans la sortie |
| Harness v0 : composants versionnés et périmètre de l'auto-amélioration | Édouard | feature, research | P0 | Harness | M | Les 8 composants de C-001 existent chacun dans un fichier, avec un numéro de version ; une note dit ce que l'auto-amélioration pourra modifier seule et ce qui exige une revue humaine (garde-fous) |
| Cartographie des gestes : complexité et précision de l'état de l'art (v0) | Triomphe | research | P0 | Gestes | M | Les gestes candidats sont classés par type de complexité ; pour chaque type, les meilleurs modèles publiés et leur précision, avec la source de chaque chiffre ; document dans `Docs/ideation/02-recherches/` |

### Reste de la phase 1 : semaines 2 à 5 (21/12 → 17/01/2027)

À piocher semaine par semaine. Les semaines 2 et 3 tombent pendant les fêtes : charge réduite.

| Titre (après `[Feature]: `) | Assignee | Labels | Prio | Brique | Taille | Critères d'acceptation |
|---|---|---|---|---|---|---|
| D-002 : protocole et transport de jarvis-protocol | Lucas, Chedli | decision | P0 | Protocole | S | Contrat indépendant du transport ; choix du transport du POC justifié (QUIC ou plus simple) ; fiche dans `05-decisions/` ; Q-011 mise à jour |
| CI : build, test, clippy, fmt | Lucas | chore | P0 | Infra | S | Workflow sur chaque PR ; check exigé par la protection de `main` |
| jarvis-core sous Docker testé sur 2 postes Windows | Lucas | feature | P0 | Infra | S | Procédure Windows documentée ; testée sur 2 postes |
| Spike : jarvis-node natif sous Windows (micro, webcam, connexion au core) | Lucas | spike | P0 | Node | M | Capture native qui fonctionne ; connexion sortante au core ; note de spike |
| jarvis-protocol v0 : domaines Session, Agent, Capability | Chedli | feature | P0 | Protocole | M | Types sérialisables, testés et documentés ; partagés avec toute l'équipe |
| Boucle de réflexion v0 : pipeline gardé pre/execute/post | Chedli | feature | P0 | Core | M | Chaque outil passe par pre, execute et post ; un échec d'outil simulé est détecté et corrigé ; chaque étape émet un événement |
| D-003 : schéma du journal append-only | Édouard (avec Lucas et Chedli) | decision | P0 | Harness | S | Fiche de décision ; exemple de journal complet pour SC-1 |
| Harness chargé par le core | Édouard, Chedli | feature | P0 | Harness | S | Le core charge la version courante du harness au démarrage ; cette version apparaît dans chaque trace |
| D-004 : politique d'auto-amélioration | Édouard | decision, research | P1 | Harness | M | Ce qui est modifiable automatiquement et ce qui exige une revue humaine (guardrails) ; règle de la barrière held-out ; appui sur la note de la semaine 1, C-001, S-002 et S-006 |
| Prompt RLEM pour Q-012 (gestes) | Triomphe | research | P0 | Gestes | S | Prompt dans `01-prompts/` suivant le modèle ; Q-012 passée « En cours » |
| État de l'art des gestes complété | Triomphe | research | P0 | Gestes | M | Matrice type × modèle complète ; une fiche S-0xx par source ; aucun chiffre sans source ni conditions de mesure |
| C-00x v0 : gestes recommandés et correspondance actions et layers | Triomphe | research | P0 | Gestes | S | 3 à 8 gestes justifiés ; tableau action × layer × geste × voix |
| Point d'avancement de fin de phase 1 : architecture finale, faisabilité des gestes, responsables voix et client, date de démo | Pierre | question | P0 | Équipe | S | Semaine 5 ; décisions consignées ; responsables désignés ; SC-1 à SC-4 validés |

### Phase 2 : semaines 6 à 9 (18/01 → 14/02/2027)

À répartir semaine par semaine. Ça fait environ 4 jours par personne sur la phase.

| Titre (après `[Feature]: `) | Assignee | Labels | Prio | Brique | Taille | Critères d'acceptation |
|---|---|---|---|---|---|---|
| Boucle branchée sur des ports réels, avec réflexion conditionnelle | Chedli | feature | P0 | Core | M | Une commande texte ouvre réellement une note ; la réflexion ne se déclenche qu'en cas d'échec, de faible confiance ou d'action sensible |
| Écriture du journal et latence par étape | Chedli | feature | P0 | Core | M | Journal conforme à D-003 ; latence de chaque étape consultable |
| Pile d'annulation v0 | Chedli | feature | P0 | Core | M | Toute action réversible enregistre son inverse ; l'annulation est écrite dans le journal |
| D-008 et passerelle vers le modèle frontière | Lucas | feature, decision | P0 | Core | M | Fournisseur interchangeable par configuration ; réponses en streaming |
| Port d'actions OS v0 | Lucas | feature | P0 | Node | M | Ouvrir ou basculer une application ; ouvrir un document ; créer une note ; réversibilité déclarée |
| Souris en plan B : reprise en main et désactivation des gestes | Lucas | feature | P0 | Node | S | Un mouvement de souris émet un événement de reprise en main ; les gestes sont coupés |
| Jeu d'évaluation v0 (jeu d'entraînement et jeu held-out) | Édouard | feature | P0 | Harness | M | SC-1 à SC-3 en texte, au moins 3 variantes chacun ; critère de succès explicite |
| Outil de rejeu | Édouard | feature | P0 | Harness | M | `Pass@1`, tokens par tâche et latence pour une version donnée du harness |
| Baseline sur le jeu d'évaluation | Édouard | feature | P0 | Harness | S | Baseline enregistrée et commentée |
| Banc de test des gestes dans nos conditions | Triomphe | research | P0 | Gestes | M | Précision, faux positifs par minute et latence sur nos webcams |
| D-005 : gestes retenus pour le POC | Triomphe | decision | P0 | Gestes | S | D-005 rédigée à partir du banc de test |
| Spike client : prototype GPUI des layers | *à attribuer* | spike | P0 | Client | M | Zone passive, zone active et un composant généré par le modèle |
| Spike client : même prototype en webview, et D-006 | *à attribuer* | spike, decision | P0 | Client | M | Mesures comparées (affichage, latence, mémoire, effort de développement) ; D-006 rédigée |
| Spike STT/TTS en français sur nos enregistrements, et D-007 | *à attribuer* | spike, decision | P1 | Voix | M | Taux d'erreur par mot et latence au premier mot pour chaque candidat ; Smart Turn v2 testé pour la fin de tour ; D-007 rédigée |
| D-009 et spike System One : encodeur français ou petit modèle de décision | Chedli, Édouard | spike, decision | P0 | Core | M | Jeu d'intentions tiré du jeu d'évaluation ; encodeur français affiné avec SetFit et Intern-Decision (llama.cpp `/v1/systemone`) comparés au modèle frontière seul (latence sur nos machines, précision, calibration, mémoire) ; seuil d'escalade vers le modèle frontière proposé ; D-009 rédigée |

> Les phases 3 à 6 se découpent en issues chaque semaine, à partir de la [feuille de route par personne](02-plan-poc.md#5-feuille-de-route-par-personne).

## 7. Conventions de contribution (rappel de CONTRIBUTING)

- **Flux** : fork, branche, PR vers `PoCInnovation/JARVIS-FR`. Rebaser sur `main` avant de mettre à jour une PR.
- **Commits** signés DCO (`git commit -s`), à l'impératif, avec les préfixes `docs:`, `test:`, `chore:` ou `ci:`. Un commit correspond à un changement cohérent et compile seul (squash avant de merger).
- **PR** : remplir la checklist du modèle de PR. Ajouter un label `patch`, `minor` ou `major` pour Release Drafter.
