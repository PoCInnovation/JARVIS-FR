# Jarvis (`whelk`) : synthèse critique, les bonnes idées de chacun

> **Statut** : proposition du 14/12/2026, à discuter au prochain point d'avancement.
> **Sources passées en revue** :
> - le [compte rendu de réunion](../ideation/00-cadrage/compte_rendu_de_r_union_projet_jarvis_ai.md) (CR), qui **fait foi pour les choix d'équipe** ;
> - le second point d'équipe ;
> - les documents de la branche `dev/chedli` (architecture, D-001, features, métriques) ;
> - la vision de l'interface en layers ;
> - le plan v0.
>
> **Ce qui suit, ce sont des propositions de Lucas et Chedli et des autres, mises à l'épreuve, et non des décisions actées.** « Reporté » ne veut pas dire « abandonné ».

---

## 1. Ce que le POC doit prouver

> **Une personne quelconque accomplit des tâches de bureau courantes à la voix et au geste, sans clavier ni souris, aussi facilement qu'avec eux. C'est rendu possible par une interface en layers, générée et adaptée à la volée, et par une prise de décision rapide.**

C'est une **hypothèse à tester**, pas une promesse. Chaque idée ci-dessous est jugée selon qu'elle sert ou non cette thèse :

- **Garder** : l'idée sert la thèse, ou c'est un socle indispensable.
- **Garder, modifiée** : la bonne idée y est, mais elle a besoin d'un ajustement.
- **Reporter** : elle sert la vision long terme, pas la démo.
- **Remettre en question** : elle contredit une autre bonne idée, ou elle manque de preuve.

## 2. Verdicts

### Vision et interaction

| Idée | Origine | Verdict | Pourquoi |
|---|---|---|---|
| Travailler à son poste sans clavier ni souris | Édouard (CR) | **Garder** | C'est la thèse. |
| Utilisable par tous, « même par sa grand-mère », sans friction | Pierre, Triomphe (CR) | **Garder, modifiée** | Il faut en faire un **critère mesuré** (test comparatif, §3), sinon ça reste un slogan. |
| Rompre avec le mythe cinéma d'Iron Man | Lucas (CR) | **Garder** | On vise la fluidité, pas l'effet « waouh ». |
| UI générative, modifiable en langage naturel ; génération visuelle type HTML à la volée | Pilier du CR, idée d'Édouard | **Garder** | C'est le pilier produit. |
| **Layers passif et actif**, chaque action attribuée à la modalité la plus fiable | Second point d'équipe | **Garder** | Ça **donne une grammaire à l'UI générative**. Sans elle, l'UI générative se réduit à un chat qui produit des widgets. |
| Contrôleurs interchangeables (voix, geste, souris, clavier, AR) | Lucas (CR) | **Garder** | C'est modulaire, et ça évite d'enfermer le produit dans une niche. |
| La souris en plan B, qui désactive les gestes | Lucas (CR) | **Garder** | C'est un filet de sécurité. Ça ne contredit pas la thèse : la souris ne doit simplement plus être *nécessaire*. |
| Les gestes en « side track » | CR | **Garder, modifiée** | Ils restent une piste parallèle **pour le développement** (ils ne bloquent pas le core). Mais **un vocabulaire minimal (3 gestes) fait partie de la démo** : sans lui, la démo n'est qu'un assistant vocal de plus. *À valider avec Pierre.* |
| S'inspirer des standards existants (Meta) | Triomphe (CR) | **Garder** | Reprendre des conventions connues, comme le pincement pour sélectionner, réduit l'apprentissage. |
| Les annulations et refus comme signal d'apprentissage | Plan v0 | **Garder** | C'est la seule vérité terrain d'une interface sans clavier. |

### Architecture

| Idée | Origine | Verdict | Pourquoi |
|---|---|---|---|
| Noyau + ports pluggables, *daemons & workers* | Lucas (CR), Lucas et Chedli | **Garder** | C'est le bon socle. |
| Séparer `jarvis-node` (natif), `jarvis-core` et `jarvis-client` | Lucas et Chedli | **Garder** | Ça isole la capture et règle l'accès à la webcam et au micro, qu'un conteneur Docker atteint mal sous Windows. |
| Reprendre les concepts de DeepSeek Harness : 3 domaines d'événements, pipeline gardé `pre/execute/post`, journal *append-only*, plugins réversibles | Lucas et Chedli (S-008) | **Garder** | Socle sain et testable. Le journal alimente l'auto-amélioration. |
| Sentinelles locales et pool d'événements (le LLM n'est réveillé que sur alerte) | Branche `dev/chedli` | **Garder** | Frugal, et c'est **exactement le moteur du layer passif**. Les deux idées se renforcent. |
| Core sous Docker, port unique | Lucas et Chedli | **Garder** | Reproductible et propre. |
| **QUIC multi-flux dès le POC** | Lucas et Chedli | **Remettre en question** | Les gains de QUIC (pas de blocage en tête de file, traversée de NAT) jouent **entre machines**. Sur un seul poste, ses coûts (certificats TLS, débogage) l'emportent probablement. Proposition : un **contrat `jarvis-protocol` indépendant du transport**. QUIC seulement si l'intégration reste simple, sinon plus tard, au passage multi-machines. **Le choix leur revient (D-002).** |
| Fédération multi-maisons sans tokens, réplication CRDT, synchronisation par scopes, snapshots 24h | Architecture `dev/chedli` | **Reporter** | Bonne vision long terme, mais ça ne prouve rien sur la thèse. C'est pourtant l'essentiel du document d'architecture : risque de **sur-ingénierie** au détriment de l'interaction. |
| Instance mère multi-appareils, mobilité via Tailscale | Lucas, Édouard (CR) | **Reporter** | On garde le core découplé du client pour que ce soit possible plus tard. |
| Home Assistant, droits admin multi-machines, watcher réseau, connecteurs multi-comptes, Code Mode, agent web, R&D | Idéation `dev/chedli` | **Reporter** | Hors thèse. Les droits admin multi-machines ajoutent en plus un risque de sécurité. |

### Stack

| Idée | Origine | Verdict | Pourquoi |
|---|---|---|---|
| Rust pour le core, le node et le protocole | D-001 | **Garder** | Démons qui tournent longtemps, latence, sûreté mémoire. |
| Encapsuler les modèles Python derrière le protocole | D-001 | **Garder** | Pragmatique : l'écosystème ML est en Python. Pas de réécriture obligatoire. |
| **GPUI pour l'interface** | D-001 | **Remettre en question** | (1) D-001 a été **actée sans conclusion ni source**, contrairement à la règle « preuve avant opinion » de l'idéation. (2) GPUI entre **en tension avec le pilier UI générative** : les LLM génèrent très bien du HTML et des composants web (l'idée retenue au CR), et les runtimes OpenUI sont en TypeScript/React (S-007 note qu'il faudrait porter le parseur en Rust). (3) GPUI est un framework jeune et peu documenté. Proposition : **rouvrir D-001 pour le client seulement**, avec un spike comparatif entre GPUI et une webview (par exemple Tauri : backend Rust, rendu web), sur des critères mesurés (D-006). |
| Raisonnement sur un modèle frontière via API, perception en local | Branche `dev/chedli` (F-18) | **Garder** | Qualité et vitesse de développement. Seuls du texte et des événements sortent, jamais le flux vidéo brut. À surveiller : la latence réseau et le coût. |

### Intelligence

| Idée | Origine | Verdict | Pourquoi |
|---|---|---|---|
| Harness² : 8 composants et *Experience Reflector* hors ligne ; *Propose–Probe–Compose* exclu du temps réel | C-001 | **Garder** | Bien argumenté. |
| Barrière held-out avant d'adopter une amélioration | Architecture `dev/chedli` | **Garder** | Elle empêche de propager une régression. |
| **Couche de décision rapide « System One »** ([S-009](../ideation/03-sources/S-009-modeles-system-one.md)) | Pierre (second point d'équipe) ; déjà en germe dans F-09 (le « GEV », c'est-à-dire Jev) | **Garder (P0), modifiée** | C'est le premier levier de rapidité : les décisions courantes (intention, déclenchement, fin de tour) se prennent en une passe, et le LLM n'est appelé que si la confiance est basse. Modifiée : on retient le **patron** (cascade calibrée) avec des **modèles ouverts exécutés en local**, pas l'API Jev de TypeSafe (accès anticipé, aller-retour réseau, dépendance à un fournisseur). Deux étages : un encodeur français léger pour les réflexes, un petit modèle de décision ouvert pour les états riches, comparés en D-009. Les actions sensibles restent décidées par des règles. |
| Heartbeat Thinking (spéculation en lecture seule pendant l'écoute) | Édouard (CR), S-001 | **Garder, modifiée (P1)** | Avec un modèle frontière via API, un Thinker appelé toutes les 500 ms **multiplie les appels payants**. Il faut un Thinker sur petit modèle local, ou mesurer les tokens et la latence avant de l'adopter. |
| SkillOpt (optimisation hors ligne des skills) | Idéation `dev/chedli` (S-002) | **Garder (P1)** | Compatible avec un modèle accessible seulement par API. |
| Songe : fine-tuning LoRA nocturne | Idéation `dev/chedli` (S-003) | **Reporter** | Le modèle principal est une API : on n'a pas accès à ses poids. À n'envisager que pour les petits modèles locaux. |
| Mémoire hybride (RMS, Memorilla, RAG ou graphe) | Édouard (CR), idéation | **Reporter**, sauf une mémoire de session minimale | Gros chantier, hors thèse. |
| OpenUI Lang (moins de tokens pour l'UI générative) | S-007 | **Garder comme piste** | Utilisable directement si le client est web ; à porter en Rust si le client est en GPUI. Dépend de D-006. |

### Méthode et mesure

| Idée | Origine | Verdict | Pourquoi |
|---|---|---|---|
| Pipeline d'idéation : sources, puis conclusions, puis décisions | Branche `dev/chedli` | **Garder, allégée** | À réserver aux décisions structurantes. Pour le reste du POC, une décision tient en une page, sinon on documente plus qu'on ne construit. |
| Métriques : latence (S-001), blocage spéculatif à 100 %, `Pass@1`, tokens par tâche | `metriques-evaluation` | **Garder** | Définitions solides. |
| Cibles chiffrées sans source (> 95 %, < 2 %, > 90 %) | `metriques-evaluation` | **Remettre en question** | Contraire à « preuve avant opinion ». Les cibles se fixent **après** la baseline. |
| Scénarios de démo comme définition de « fini » | Plan v0 | **Garder** | Ils bornent le périmètre. |

## 3. Ce qui manquait à tout le monde : mesurer la thèse

Aucun document ne prévoit de vérifier que l'interface est **réellement plus facile**. Proposition, pour la phase 5 (avril-mai 2027) : **un test comparatif**.

- **Qui** : des personnes novices, extérieures à l'équipe.
- **Quoi** : les mêmes tâches (SC-1 à SC-3), faites une fois avec Jarvis et une fois au clavier et à la souris.
- **Mesures** : temps de réalisation, nombre d'erreurs, questionnaire d'utilisabilité standard (SUS).

Ce test confirme ou réfute le « même par sa grand-mère ». Dans les deux cas, c'est le résultat le plus solide qu'on puisse présenter.

## 4. Ce que ça change dans le plan

| Changement | Où |
|---|---|
| System One en P0 : couche de décision rapide en local, avec des modèles ouverts ; spike encodeur français contre petit modèle de décision en phase 2 (D-009) | Fonctionnalités §3, plan §2, §3 et §5, issue de la phase 2 |
| D-001 rouverte pour le client : spike GPUI contre webview en phase 2 (D-006) | Plan §3, issue de la phase 2 |
| D-002 : un contrat indépendant du transport | Plan §3 |
| 3 gestes intégrés en P0 (valider, annuler, promouvoir ou renvoyer) | Fonctionnalités §3 |
| Heartbeat : Thinker local, ou coût mesuré avant adoption | Fonctionnalités §3, plan (Édouard) |
| Songe/LoRA reporté | Fonctionnalités §3 |
| Test comparatif avec clavier et souris en phase 5 | Fonctionnalités §4, plan (Triomphe et Pierre) |
| Cibles chiffrées fixées après la baseline | Fonctionnalités §4 |
| Séparer « POC » et « vision long terme » dans le document d'architecture | À proposer à Lucas et Chedli |
