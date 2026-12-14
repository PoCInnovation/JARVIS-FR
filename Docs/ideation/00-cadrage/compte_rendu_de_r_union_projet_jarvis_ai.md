# Compte-rendu de réunion — Projet Jarvis AI

**Participants :** Pierre Baud (animateur), Lucas Sandiramongo, Édouard Silvestri, Kévin Chedli, Triomphe M'Bama  
**Objet :** Alignement sur la vision produit, définition de l'architecture technique et répartition des rôles.

---

## 1. Synthèse exécutive

La réunion a permis de valider la direction stratégique du projet **Jarvis AI**. L'équipe s'est accordée sur le développement d'un **système hybride centré sur une architecture modulaire (noyau + ports ouverts)** et une **interface utilisateur (UI) générative**, avec pour critère différenciant la fluidité d'interaction et l'accessibilité universelle.

À l'issue de la séance, le projet a été découpé en pôles techniques clairs et les premières responsabilités ainsi que les livrables de la semaine suivante ont été attribués.

---

## 2. Fil conducteur et évolution des idées

### 2.1. Clarification de la vision d'usage (Intervention d'Édouard)
* **Constat initial :** Édouard se montre favorable au projet, mais souligne que la vision concrète de l'interface reste encore floue.
* **Cas d'usage idéal :** Arriver à son poste de travail, travailler sans toucher ni clavier ni souris, et conserver une continuité de travail en mobilité (hors domicile).
* **Piste retenue :** L'idée d'un générateur visuel (type création de HTML à la volée) est jugée très pertinente pour matérialiser l'interface.

### 2.2. Cible utilisateur et rupture avec le « mythe cinéma » (Intervention de Lucas & Pierre)
* **Réalisme produit :** Lucas rappelle que le Jarvis d'Iron Man est conçu pour un effet cinématographique (« effet waouh ») et ne peut être copié tel quel.
* **Accessibilité universelle :** Pierre précise que la cible n'est pas uniquement technique. L'outil doit être suffisamment intuitif pour être utilisable par tous (« même par sa grand-mère »). Triomphe appuie ce point en insistant sur l'absence de friction à l'usage.
* **Le défi de l'interface unique :** Une interface figée ne peut satisfaire à la fois un novice et un utilisateur avancé (à l'image de Windows, que beaucoup d'utilisateurs finissent par « subir » ou auquel ils doivent s'adapter).

### 2.3. Les deux piliers retenus : UI générative et Architecture modulaire

Pour répondre au défi d'accessibilité sans sacrifier la puissance, l'équipe converge vers deux concepts structurants :

1. **L'UI Générative et adaptative :**
   * Plutôt que d'obliger l'humain à s'adapter à la machine, Jarvis s'adapte à son utilisateur.
   * L'utilisateur doit pouvoir modifier son interface en langage naturel (ex. : *« déplace le bouton fermer à gauche de la fenêtre »*, personnalisation du thème, génération d'outils visuels à la demande).
2. **L'Architecture « Noyau + Ports pluggables » (analogie des contrôleurs de jeu) :**
   * Lucas propose de ne pas centrer le projet autour d'un seul mode d'interaction (qui réduirait le produit à une niche), mais de concevoir les périphériques comme des **contrôleurs interchangeables** (voix, clavier, souris, gestes, et à terme lunettes de réalité augmentée).
   * Le système repose sur un **noyau central (Core)** doté de **ports ouverts** permettant de brancher facilement de nouveaux modules ou périphériques sans reconstruire l'architecture.
   * **Modèle technique envisagé par Lucas :** Une architecture distribuée de type *Daemons & Workers* (un client graphique, un moteur central/démon, et des workers dédiés pour l'audio, les contrôleurs, etc.).

### 2.4. Précisions fonctionnelles et garde-fous
* **Vitesse et fluidité :** Identifiées comme des priorités absolues pour l'expérience utilisateur.
* **La souris comme « plan B » :** Si l'IA ne répond pas exactement au besoin, l'utilisateur doit pouvoir reprendre la main instantanément avec une souris. Le branchement ou l'usage de la souris pourrait désactiver automatiquement le module de gestes (interchangeabilité transparente).
* **Instance mère multi-appareils :** Plutôt que d'installer une instance isolée sur chaque appareil, Lucas propose une **instance mère** hébergée sur une machine principale, capable de piloter plusieurs appareils actifs tout en centralisant la mémoire.
* **Statut des gestes :** Bien que la voix soit le vecteur principal, l'équipe confirme que **Voix + Gestes forment un package**. Les gestes seront toutefois développés en **piste parallèle (*side track*)**, en s'inspirant des standards existants (ex. : Meta) pour ne pas réinventer la roue.

---

## 3. Découpage du projet et répartition des rôles

L'équipe a validé un découpage en grands chantiers techniques, répartis selon les appétences de chacun :

| Membre | Pôle / Chantier | Missions et périmètre attribués |
| :--- | :--- | :--- |
| **Lucas & Kévin (Chedli)** | **Architecture & Core** | Conception de l'architecture globale (noyau, ports pluggables, structure *daemons/workers*, passerelles). |
| **Édouard** | **Intelligence & Mémoire** | Travail sur le *Heartbeat thinking*, les mécanismes d'auto-amélioration (référence au concept *Harness²* de Google) et l'architecture de la mémoire. |
| **Triomphe** | **Manipulation — Gestes (*Side track*)** | Exploration et conception du module de reconnaissance gestuelle (gestes simples, inspiration Meta). |
| **Pierre** | **Coordination & Produit** | Suivi global du projet, consolidation de la vision hybride (OS / UI générative) et coordination de l'équipe. |

---

## 4. Prochaines étapes (Actions à court terme)

* **Pour Triomphe (échéance : semaine prochaine) :**
  * Réaliser une veille technologique et un **compte-rendu d'état de l'art** (à jour au mois en cours) sur les derniers modèles de reconnaissance de gestes.
  * Identifier précisément ce qui est techniquement faisable aujourd'hui ainsi que les limites actuelles pour des gestes simples.
* **Pour Lucas & Kévin (Chedli) :**
  * Formaliser et confronter leurs schémas d'architecture (noyau, ports ouverts, communication entre le moteur et les contrôleurs).
* **Pour Édouard :**
  * Approfondir la conception des briques *Heartbeat thinking*, auto-amélioration et gestion de la mémoire.
* **Pour toute l'équipe :**
  * Se retrouver lors du prochain point d'avancement pour valider l'architecture finale et la faisabilité du module gestes.