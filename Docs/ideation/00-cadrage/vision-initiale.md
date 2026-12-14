# Vision initiale — Projet Jarvis

> **Statut** : Brouillon / En cours de définition  
> **Branche** : `dev/chedli`

## 1. Sujet global

Créer un **Jarvis** : un assistant personnel intelligent dont le périmètre exact, les capacités, l'architecture et les interfaces restent à définir par l'idéation et la validation scientifique.

## 2. Idées déjà évoquées et orientations initiales

> Alignement d'équipe acté dans [`compte_rendu_de_r_union_projet_jarvis_ai.md`](./compte_rendu_de_r_union_projet_jarvis_ai.md).

- **Accessibilité universelle & zéro friction** : rupture avec le « mythe cinéma » d'Iron Man et les UI figées ; utilisable par tous (novices comme experts), avec continuité bureau $\leftrightarrow$ mobilité.
- **UI Générative & Adaptative** : l'interface s'adapte à l'utilisateur et se modifie en langage naturel (piste [`S-007` OpenUI](../03-sources/S-007-openui.md) / génération visuelle à la volée).
- **Architecture « Noyau + Ports pluggables » (*Daemons & Workers*)** : noyau central avec ports ouverts traitant voix, clavier, souris, gestes et lunettes AR comme des **contrôleurs interchangeables**, avec la **souris comme « plan B » transparent** (reprise en main instantanée).
- **Instance mère multi-appareils** : une instance principale centralisant la mémoire et pilotant plusieurs appareils actifs (complétée par accès réseau LAN + **Tailscale / Headscale** avec tunnel **SSH bidirectionnel** type Orca ou HTTP).
- **Gestes (*side track*)** : package Voix + Gestes, avec module gestuel développé en piste parallèle (gestes simples, inspiration Meta).
- **Multimodalité complète & temps réel** : un Jarvis doté de vision (images/vidéo en continu), de parole et d'une gestion temps réel.
- **Exécution spéculative pendant l'écoute** : permettre à l'agent de raisonner et d'exécuter des outils pendant que l'utilisateur est encore en train de parler (piste scientifique : [`S-001` Heartbeat Thinking](../03-sources/S-001-heartbeat-thinking.md)).
- **Modularité vocale (STT / TTS)** : interface simple pour choisir et interchanger librement les modèles de **STT** (*Speech-to-Text*, voix utilisateur $\rightarrow$ texte) et de **TTS** (*Text-to-Speech*, texte $\rightarrow$ voix de Jarvis).
- **Mémoire & personnalité** : arbitrer/combiner l'approche **RMS agent** (personnalité, rétention d'information), une couche de contexte global à coût constant ([`Memorilla`](../03-sources/Memorilla.md)) et une mémoire factuelle exacte (RAG / graphe).
- **Identité & registre utilisateurs** : petits modèles spécialisés sur webcam (expression, visage/qui parle) alimentant un registre d'utilisateurs avec permissions granulaires.
- **Domotique & accès admin multi-machines** : **Home Assistant** comme hub unifié + accès administrateur complet sur toutes les machines connectées, sous contrôle strict de sécurité.
- **Mobilité & tunnels bidirectionnels** : natif en LAN, et à distance via **Tailscale / Headscale** avec tunnel **SSH bidirectionnel** (type Orca, permettant aussi à Jarvis de piloter l'appareil client) ou HTTP.
- **Vie numérique & exécution rapide** : connecteurs multi-comptes façon **Composio** (vs maison), navigation web rapide par agent spécialisé, et **Code Mode** (type **Pagent**) pour exécuter des scripts complets.
- **Architecture hybride Local / Remote / API** : sentinelles, STT et TTS en local ou sur serveurs distants (annuaire et lancement inspirés de [`S-005` Handy](../03-sources/S-005-handy.md), petits modèles on-device type [`S-004` Desert Ant](../03-sources/S-004-desertant-models.md)) ; cœur décisionnel principal de Jarvis sur **modèle frontière via API**.
- **Stack technique actée (Rust + GPUI)** : toutes les briques de Jarvis écrites en **Rust**, avec interface graphique en **GPUI** ([`D-001`](../05-decisions/D-001-stack-rust-gpui.md)).
- **Frugalité tokens & conformité** : compression des sorties/contexte type **RTK** customisé pour nos services, et **exposition obligatoire de toutes les licences** (code, modèles, services) dans une vue dédiée de l'application.
- **Résilience & auto-maintenance** : snapshots automatiques toutes les 24h, journalisation immuable, auto-diagnostic, auto-réparation et auto-amélioration hors-ligne ([`S-002` SkillOpt](../03-sources/S-002-skillopt.md), [`S-003` Songe](../03-sources/S-003-songe.md), [`S-006` Harness²](../03-sources/S-006-harness2.md)).
- **Watcher de trafic réseau** : intégrer une sentinelle spécialisée observant en continu le trafic réseau entrant et sortant pour détecter toute anomalie et alerter Jarvis via le pool d'événements.
- **Orchestration frugale via un pool d'événements (*event-driven*)** : éviter de multiplier les LLM généralistes à la volée (surcoût en tokens sans gain systématique) ; faire tourner en continu des **sentinelles spécialisées locales** (petits modèles IA ou algorithmes déterministes : caméras, capteurs, télémétrie, audio) qui alimentent un **pool d'événements**. L'agent principal Jarvis ne consomme du raisonnement lourd que sur alerte, pour inspecter le moment ou la donnée concernée.

## 3. Pistes de réflexion (référence fonctionnelle J.A.R.V.I.S.)

Piliers identifiés à partir des capacités de J.A.R.V.I.S. (*Iron Man*), tous retenus comme pistes d'exploration à ce stade :

1. **Interface & Multimodalité**
   - Interaction vocale fluide, contextuelle et à très faible latence (adaptation du ton selon le contexte/urgence).
   - Interface visuelle/spatiale (HUD temps réel, manipulation d'objets 3D / représentations visuelles).
2. **Mémoire & Contexte continu**
   - Mémoire long terme des projets, préférences, habitudes et historiques techniques.
   - Compréhension continue de l'environnement de l'utilisateur (ce qu'il regarde, manipule ou dit).
3. **Proactivité & Autonomie**
   - Surveillance passive et détection d'anomalies (alertes sans sollicitation explicite).
   - Prise d'initiative en situation critique (sauvegarde, redirection de ressources, plan de secours).
4. **Ingénierie, R&D & Simulation**
   - Co-conception technique (modélisation, calculs, simulations).
   - Recherche documentaire massive et corrélation rapide d'informations hétérogènes.
5. **Orchestration matérielle & Domotique**
   - Pilotage d'équipements physiques (atelier, robotique, maison, sécurité).
   - Télémétrie temps réel, diagnostic de pannes et gestion de ressources (énergie, capteurs).
6. **Sécurité & Résilience**
   - Cloisonnement, chiffrement, détection d'intrusion et défense active du système.

> Ces pistes restent à transformer en questions scientifiques dans [`questions-ouvertes.md`](./questions-ouvertes.md) avant toute décision d'architecture.  
> La liste détaillée des fonctionnalités envisagées est maintenue dans [`features-possibles.md`](./features-possibles.md) et les métriques de validation dans [`metriques-evaluation.md`](./metriques-evaluation.md).
