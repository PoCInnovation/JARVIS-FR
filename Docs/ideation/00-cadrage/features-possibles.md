# Liste des features possibles — Jarvis

> **Statut** : Brainstorming / Idéation (aucune feature n'est encore validée pour le dev).  
> **Lien** : [`vision-initiale.md`](./vision-initiale.md) | [`questions-ouvertes.md`](./questions-ouvertes.md)

---

## 1. Interface, Voix, Vision & Identité

- **F-01 — Vision temps réel par webcam via modèles spécialisés** : petits modèles spécialisés sur le flux webcam (expression faciale, reconnaissance de qui parle, activité en cours) envoyant leurs retours en continu à Jarvis, tout en lui laissant l'accès direct au flux si besoin.
- **F-02 — Registre d'utilisateurs & permissions par user** : identification des utilisateurs (visage/voix) reliée à un registre central gérant les autorisations d'accès par personne.
- **F-03 — Compréhension vidéo continue** : capacité à analyser des flux vidéo (pas uniquement des images fixes).
- **F-04 — Sélecteur modulaire de modèle STT** (*Speech-to-Text*, voix $\rightarrow$ texte) : interface simple pour choisir et changer le modèle de reconnaissance vocale (local ou remote), avec annuaire et supervision inspirés de [`S-005` Handy](../03-sources/S-005-handy.md).
- **F-05 — Sélecteur modulaire de modèle TTS** (*Text-to-Speech*, texte $\rightarrow$ voix) : interface simple pour choisir et donner une voix personnalisée à Jarvis (local ou remote).
- **F-06 — Interaction vocale faible latence & adaptation du ton** : dialogue fluide avec gestion des interruptions (*barge-in*) et adaptation du ton selon l'urgence/le contexte.
- **F-07 — UI Générative & Adaptative en GPUI (Rust)** : interface modifiée en langage naturel (déplacement d'éléments, thèmes, outils visuels générés à la demande) sur rendu natif GPU ([`D-001`](../05-decisions/D-001-stack-rust-gpui.md)), avec piste **Generative UI en streaming** inspirée d'[`S-007` OpenUI](./../03-sources/S-007-openui.md) (~50–67 % de tokens en moins vs JSON).

## 2. Décision, Proactivité & Temps réel

- **F-08 — Exécution spéculative pendant l'écoute** : raisonner et lancer des appels d'outils (en lecture seule/idempotents) pendant que l'utilisateur est encore en train de parler (piste [`S-001` Heartbeat Thinking](../03-sources/S-001-heartbeat-thinking.md)).
- **F-09 — Modèle de décision / déclenchement (*à préciser : GEV / sémantique / VAD*)** : décider dynamiquement *quand* Jarvis doit agir, préparer une tâche ou intervenir, même avant la fin de la parole de l'utilisateur.
- **F-10 — Surveillance passive & alertes proactives** : détection d'anomalies et prise d'initiative encadrée en situation critique.

## 3. Mémoire, Personnalité & Contexte continu

- **F-11 — Mémoire long terme hybride & personnalité** : arbitrage/combinaison entre l'approche de rétention/personnalité type **RMS agent**, une couche de contexte global à coût constant ([`Memorilla`](../03-sources/Memorilla.md)), et une mémoire factuelle exacte (RAG / graphe).

## 4. Vie numérique, Connecteurs, R&D & Exécution rapide

- **F-12 — Connecteurs vie numérique & multi-comptes** : accès unifié à toute la vie de l'utilisateur (agenda, emails, messageries, base de connaissances, notes) avec support **multi-comptes**, façon **Composio** (à arbitrer : Composio vs solution maison).
- **F-13 — Navigation web rapide par agent spécialisé** : navigation web nettement plus rapide que les approches LLM lourdes classiques (type `agent-browser`), via un agent/modèle spécialisé dédié ou du scripting.
- **F-14 — Code Mode / Scripting d'exécution** : inspiré de **Pagent** (*Code Mode*), permettre à l'agent de générer et exécuter des scripts complets plutôt que d'enchaîner lentement des appels d'outils unitaires.
- **F-15 — Copilote d'ingénierie, R&D & simulation** : modélisation, calculs et simulations couplés à des solveurs/outils déterministes, avec corrélation documentaire multi-sources.

## 5. Orchestration, Domotique, Réseau & Hardware

- **F-16 — Hub domotique via Home Assistant** : interface unifiée pour connecter les appareils domotiques, capteurs et caméras de surveillance à Jarvis.
- **F-17 — Pool d'événements & sentinelles spécialisées (*event-driven*)** : des modèles d'IA spécialisés légers ou des algorithmes déterministes locaux surveillent en continu différents flux (caméras, webcam, capteurs Home Assistant, télémétrie, réseau) et poussent leurs alertes dans un **pool d'événements**. L'agent principal ne consomme du raisonnement lourd que sur alerte.
- **F-18 — Architecture hybride Local / Remote / API** : sentinelles, STT et TTS exécutables en local ou sur serveurs distants ; cœur décisionnel principal de Jarvis sur **modèle frontière via API**.
- **F-19 — Accès réseau local (LAN) & tunnels distants bidirectionnels** : utilisable nativement sur le même réseau, et à distance via **Tailscale / Headscale** avec tunnel **SSH bidirectionnel** (inspiré d'Orca : connexion vers Jarvis et prise de contrôle de l'appareil client par Jarvis) ou tunnel HTTP.
- **F-20 — Télémétrie temps réel & diagnostic** : suivi d'état matériel, détection de pannes et gestion de ressources.

## 6. Sécurité, Accès système, Snapshots & Résilience

- **F-21 — Accès administrateur multi-machines** : droits administrateur complets sur toutes les machines auxquelles Jarvis est connecté.
- **F-22 — Watcher de trafic réseau entrant/sortant** : sentinelle spécialisée observant en continu le trafic réseau entrant et sortant pour détecter les comportements anormaux et alerter Jarvis via le pool d'événements.
- **F-23 — Cloisonnement & contrôle d'accès par capacités** : séparation stricte entre planification/spéculation et exécution d'actions sensibles (indispensable avec des droits admin multi-machines, registre users et Home Assistant).
- **F-24 — Snapshots 24h & journalisation immuable** : sauvegarde automatique quotidienne (toutes les 24h) de l'état et journalisation complète des actions.
- **F-25 — Auto-diagnostic, auto-réparation & auto-amélioration** : détection autonome de pannes/dégradations, restauration ou correction, et amélioration continue encadrée hors-ligne (pistes [`S-002` SkillOpt](../03-sources/S-002-skillopt.md), [`S-003` Songe](../03-sources/S-003-songe.md) sur *idle compute*, et [`S-006` Harness²](../03-sources/S-006-harness2.md)).
- **F-26 — Compression & réduction de tokens (type RTK customisé)** : intégrer un proxy/compresseur de sorties et de contexte inspiré de **RTK**, adapté aux services et outils de Jarvis pour réduire drastiquement la consommation de tokens.
- **F-27 — Transparence & exposition des licences dans l'application** : section dédiée dans l'interface GPUI exposant l'ensemble des bibliothèques, modèles et services utilisés ainsi que leurs licences respectives.

## 7. Architecture Noyau, Contrôleurs & Multi-appareils (issu du CR)

- **F-28 — Noyau + Ports pluggables (*Daemons & Workers*) & Plan B souris** : périphériques traités comme contrôleurs interchangeables (voix, clavier, souris, gestes, lunettes AR) ; la souris reprend la main instantanément et peut désactiver automatiquement les gestes.
- **F-29 — Reconnaissance gestuelle simple (*side track*)** : module parallèle inspiré des standards Meta, formant un package avec la voix sans bloquer le noyau.
- **F-30 — Instance mère multi-appareils & Fédération 0-token** : instance centrale (ou Cores fédérés entre sites) centralisant la mémoire et accédant directement aux ports d'un autre Core sans réveiller son LLM.
- **F-31 — Synchronisation granulaire (« Tout » ou à la carte)** : réplication asynchrone du journal *append-only* filtrée par *scopes* (mémoire, registre users, skills, configs, snapshots, alertes locales, secrets) avec mode **« Tout synchroniser »** ou cases à cocher individuelles dans l'UI GPUI.
