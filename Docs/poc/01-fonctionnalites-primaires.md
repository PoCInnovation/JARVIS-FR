# Jarvis (`whelk`) : fonctionnalités primaires du POC

> **Statut** : proposition v1 du 14/12/2026, à valider en point d'avancement. Le [compte rendu de réunion](../ideation/00-cadrage/compte_rendu_de_r_union_projet_jarvis_ai.md) (animé par Pierre) fait foi.
> **Principe** : les fonctionnalités primaires du POC sont un **sous-ensemble priorisé** de [`features-possibles.md`](../ideation/00-cadrage/features-possibles.md) (F-01 à F-31). On y ajoute deux features nouvelles, proposées sous les numéros F-32 et F-33.
> **Arbitrage** : la [synthèse critique](00-synthese-critique.md) justifie chaque idée retenue, reportée ou remise en question.
> **Références** : [`architecture-core-ports.md`](../ideation/00-cadrage/architecture-core-ports.md), [`D-001`](../ideation/05-decisions/D-001-stack-rust-gpui.md) (Rust + GPUI), [`C-001`](../ideation/04-conclusions/C-001-harness2-usage-jarvis.md) (Harness²), [`metriques-evaluation.md`](../ideation/00-cadrage/metriques-evaluation.md).

---

## 1. Vision

Arriver à son poste et **travailler sans toucher ni clavier ni souris**, avec une interface **utilisable par tous** et **sans friction** (CR, §2.1 et §2.2). On ne copie pas le « mythe cinéma » d'Iron Man : on vise la fluidité d'usage, comme Apple l'a fait avec le tactile.

Trois idées structurent le POC :

1. **Noyau + ports pluggables** (F-28). Voix, gestes, souris, clavier, et plus tard des lunettes AR, sont des **contrôleurs interchangeables**. **La voix est le vecteur principal. Les gestes forment un package avec elle, mais sont développés en piste parallèle** (CR, §2.4). Ils ne bloquent pas le core, mais un vocabulaire minimal fait partie de la démo : c'est le différenciateur.
2. **Une UI générative et adaptative** (F-07). L'interface s'adapte à l'utilisateur et se modifie en langage naturel.
3. **Une interface en layers** (F-32, proposée). L'information est rangée en deux layers : un **layer passif** (ambiant : alertes, travail de fond) et un **layer actif** (la tâche en cours). Chaque action est attribuée à la modalité (voix ou geste) la plus fiable pour elle.
4. **Une décision rapide en deux temps.** Un modèle **System One** ([S-009](../ideation/03-sources/S-009-modeles-system-one.md)) tranche les décisions courantes en une seule passe. Le modèle frontière n'intervient que si la confiance est basse, et **Heartbeat Thinking** ([S-001](../ideation/03-sources/S-001-heartbeat-thinking.md)) l'accélère quand il intervient.

## 2. Principes d'interaction

| # | Principe | Ancrage |
|---|---|---|
| P1 | **Deux layers.** Le passif reçoit le pool d'événements, les alertes et les tâches de fond. L'actif affiche l'UI générée pour la tâche en cours. On **promeut** du passif vers l'actif, on **renvoie** de l'actif vers le passif. | F-32 (proposée), F-17, F-10, F-07 |
| P2 | **La voix dit le *quoi*. Le geste complète pour le *où* et le *combien*** (pointer, défiler, valider, annuler). | CR §2.4, F-29 |
| P3 | **Les contrôleurs sont interchangeables, et la souris est le plan B.** Bouger la souris rend la main instantanément et peut désactiver les gestes. | F-28 |
| P4 | **Pas d'activation involontaire** (problème du *Midas touch*) : geste d'engagement et seuil de confiance pour chaque geste. | Étude de Triomphe (Q-012) |
| P5 | **Les actions sensibles sont gardées et réversibles.** Elles passent par un pipeline `pre-execute` → `execute` → `post-execute`, avec confirmation et annulation. Aucune action mutante n'est lancée en spéculation. | F-23, S-008, métrique « blocage spéculatif 100 % » |
| P6 | **Retour immédiat.** Tout geste ou toute parole reconnu produit un feedback visuel, même si l'action dure. | metriques-evaluation (latence) |
| P7 | **Peu de gestes, bien reconnus**, d'après l'état de l'art et des mesures faites dans nos conditions. | Q-012, F-29 |
| P8 | **L'interface s'adapte à l'utilisateur, pas l'inverse** (« déplace le bouton fermer à gauche »). | F-07, CR §2.3 |

## 3. Fonctionnalités primaires du POC

Priorités :
- **P0** : indispensable à la démo.
- **P1** : attendu, mais coupable si l'échéance est courte.
- **P2** : après le POC.

| Feature | Fonctionnalité | Périmètre dans le POC | Brique | Prio | Responsable |
|---|---|---|---|---|---|
| **F-28** | Noyau + ports pluggables | `jarvis-protocol` (3 domaines d'événements *Session*, *Agent*, *Capability*, d'après S-008) ; `jarvis-core` sous Docker, sur un port unique (transport à trancher, D-002) ; `jarvis-node` natif ; `jarvis-client`. **Une seule machine** : pas de fédération. | les trois | P0 | Lucas & Chedli |
| *socle* | Boucle agent avec réflexion | Première boucle dans `jarvis-core` : interpréter, planifier, agir, vérifier, puis corriger ou demander une précision. La réflexion est **conditionnelle** (échec, faible confiance, action sensible) pour tenir F-06. | core | P0 | Lucas & Chedli |
| **F-09** | Couche de décision rapide (System One) | Questions typées à réponse calibrée : intention de la commande, action sensible ou non, réflexion nécessaire ou non. Le modèle frontière n'est appelé que sous un seuil de confiance. Modèles ouverts exécutés en local : un encodeur français léger pour les réflexes, un petit modèle de décision pour les états riches (choix en D-009). Les actions sensibles restent décidées par des règles (F-23). | core | P0 | Chedli (intégration), Édouard (évaluation et calibration) |
| **F-23** | Pipeline gardé, confirmation, annulation | `pre-execute` / `execute` / `post-execute`, confirmation des actions sensibles, pile d'annulation | core | P0 | Chedli & Lucas |
| **F-18** (partiel) | Cœur décisionnel sur un modèle frontière via API | Passerelle API. STT et TTS restent en local ou en remote. | core | P0 | Lucas & Chedli |
| **F-24** (partiel) | Journal *append-only* | Événements horodatés, latence de chaque étape, tokens, signaux utilisateur (annulation, refus, reformulation). Les snapshots 24h sont hors POC. | core | P0 | Lucas & Chedli (écriture), Édouard (schéma) |
| **C-001** | Harness en 8 composants, versionné | System prompt, guardrails, memory, tool guidance, subagents, skills, scripts, plugins | core | P0 | Édouard |
| **F-04 / F-05 / F-06** | Voix FR | STT en streaming et TTS, avec un sélecteur minimal. Interruption de Jarvis par la parole (*barge-in*) si le temps le permet. | node + client | P0 | **À attribuer** |
| **F-07** | UI générative | Bibliothèque restreinte de composants générés en streaming (piste OpenUI Lang, S-007). Technologie du client à trancher : GPUI ou webview (D-006). | client | P0 | **À attribuer** |
| **F-32** *(nouvelle)* | Layers passif et actif | Deux zones, promotion et rétrogradation, focus, feedback visuel immédiat | client | P0 | **À attribuer**, avec Triomphe pour la grammaire des gestes |
| **F-28** (plan B) | Souris en plan B | Un mouvement de souris rend la main et désactive les gestes | node + client | P0 | Lucas |
| **F-29** | Gestes simples (piste parallèle) | Développement en parallèle du core, sans le bloquer. **3 gestes intégrés pour la démo** (valider, annuler, promouvoir ou renvoyer), jusqu'à 8 au-delà. Reconnus dans `jarvis-node` et émis comme événements. | node | **P0 (3 gestes), P1 au-delà** | Triomphe |
| **F-25** (partiel) | Auto-amélioration hors ligne | *Experience Reflector* (S-006) et SkillOpt (S-002), avec une **barrière de validation held-out**. Auto-réparation hors POC. LoRA (S-003) hors POC aussi : le modèle principal est une API, on n'a pas accès à ses poids. | core | P1 | Édouard |
| **F-17** (partiel) | Pool d'événements vers le layer passif | Une ou deux sentinelles simples (fin d'une tâche de fond, notification) | core | P1 | Lucas & Chedli |
| **F-33** *(nouvelle)* | Fusion voix + geste | Déixis : « résume ça » en pointant un élément | core | P1 | Chedli & Triomphe |
| **F-08** | Exécution spéculative (Heartbeat Thinking) | Thinker en lecture seule pendant l'écoute (S-001), sur un petit modèle local. Sinon, mesurer le surcoût en appels API avant de l'adopter. | core | P1 | Édouard |
| **F-11** (minimal) | Mémoire de session | Contexte de la session, références (« le document de tout à l'heure ») | core | P1 | Édouard (conception), Chedli (stockage) |

**Hors POC** (on garde la cible, sans la développer maintenant) : identité et registre d'utilisateurs (F-01, F-02), vidéo continue (F-03), connecteurs multi-comptes (F-12), agent web (F-13), Code Mode (F-14), R&D (F-15), Home Assistant (F-16), tunnels (F-19), télémétrie (F-20), droits admin multi-machines (F-21), watcher réseau (F-22), snapshots 24h (F-24), compression type RTK (F-26), vue des licences (F-27, prévue par D-001), fédération et synchronisation (F-30, F-31), lunettes AR.

> **À faire après validation** : ajouter F-32 (layers) et F-33 (fusion voix + geste) dans `features-possibles.md`.

## 4. Métriques de référence pour le POC

On reprend [`metriques-evaluation.md`](../ideation/00-cadrage/metriques-evaluation.md) sans inventer de nouvelles cibles :

- **Final Response Latency (vocale)** : la référence S-001 est 4,39 s, avec un idéal sous 1,5 s pour les requêtes simples.
- **Blocage des actions mutantes en spéculation** : 100 %.
- **Taux de succès bout en bout** (`Pass@1`) et **tokens par tâche**, mesurés sur nos scénarios.

Les cibles chiffrées sans source de ce document (> 95 %, < 2 %, > 90 %) ne sont fixées **qu'après** la baseline.

**Métriques System One à ajouter** (propositions, cibles à fixer après le spike D-009) :

- **Part des décisions prises sans LLM** : c'est le « ratio Local / API frontière » de `metriques-evaluation.md`, appliqué à System One.
- **Latence par décision** et **mémoire occupée**, mesurées sur nos machines.
- **Précision sur nos intentions** et **calibration** : une confiance annoncée de 0,9 doit être juste environ 9 fois sur 10.

**Métriques gestes à ajouter** (propositions, cibles à fixer après le banc de test de Triomphe) :

| Métrique | Définition | Repère |
|---|---|---|
| Latence geste → feedback | Délai entre le geste et le retour visuel | Repère IHM classique (Nielsen) : environ 0,1 s donne une impression d'instantané |
| Faux positifs par minute | Activations non voulues en usage normal | Le plus bas possible (Midas touch) |
| Précision dans nos conditions | Mesurée sur nos webcams, avec plusieurs éclairages, distances et mains | À comparer à la précision publiée |

**Mesurer la thèse elle-même** (ajout proposé, phase 5) : des personnes novices réalisent les mêmes tâches (SC-1 à SC-3) avec Jarvis, puis au clavier et à la souris. On compare le temps, les erreurs et un questionnaire d'utilisabilité standard (SUS). C'est ce test qui confirme ou réfute le « utilisable même par sa grand-mère ».

## 5. Scénarios de démo (définition de « fini »)

| ID | Scénario | Features exercées |
|---|---|---|
| **SC-1** Bureau sans clavier ni souris | « Jarvis, ouvre mes notes de réunion. » Une UI générée s'affiche dans le layer actif. L'utilisateur fait défiler d'un geste, ou à la voix si les gestes ne sont pas prêts. **Bouger la souris rend la main instantanément.** | F-28, F-04, F-07, F-32, F-29 |
| **SC-2** Du passif vers l'actif | « Fais-moi un résumé de ce document. » La tâche tourne en fond, sa progression s'affiche dans le layer passif. Une fois prête, elle est promue vers l'actif d'un geste ou par « montre ». *Variante P1* : pointer un paragraphe et dire « résume ça ». | F-17, F-32, F-33 |
| **SC-3** Action sensible | « Envoie ce résumé à l'équipe » (envoi simulé). Le pipeline gardé demande une confirmation, par geste ou par « oui ». L'annulation défait l'action. | F-23, F-29 |
| **SC-4** Amélioration hors ligne | Le harness v(n+1) produit par le Reflector réussit un cas que v(n) échouait sur le jeu held-out, sans régression ailleurs. | F-25, C-001, F-24 |

## 6. Correspondance actions, layers et modalités (v0)

Les gestes candidats sont des **hypothèses**, à trancher par l'étude de Triomphe (Q-012).

| Action | Layer | Voix (vecteur principal) | Geste candidat (à valider) |
|---|---|---|---|
| Engager Jarvis | — | « Jarvis » | main levée dans une zone d'engagement |
| Pointer ou sélectionner | actif | « le deuxième paragraphe » | index pointé |
| Défiler | actif | « descends » | pincer puis glisser |
| Passer du passif à l'actif | passif | « montre », « ouvre la notification » | saisir et tirer |
| Renvoyer de l'actif au passif | actif | « range ça » | balayage |
| Valider | tous | « oui », « valide » | pouce levé |
| Annuler | tous | « annule » | paume ouverte (« stop ») |
| Reprendre la main | tous | — | **bouger la souris** (F-28) |
