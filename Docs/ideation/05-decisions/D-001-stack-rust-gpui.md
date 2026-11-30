# Décision — [D-001] Stack principale en Rust et interface visuelle en GPUI

- **Date** : 2026-11-30
- **Statut** : Acceptée
- **Sources / Références** : Choix d'architecture initial (phase d'idéation)

---

## 1. Contexte

Jarvis doit faire tourner en continu des sentinelles locales (vision, audio, watcher réseau, pool d'événements), orchestrer des équipements (Home Assistant, multi-machines), gérer des modèles locaux/remote et rester réactif sur la machine hôte sans fuite mémoire ni latence excessive.

## 2. Décision retenue

- **Toutes les parties de Jarvis seront écrites en Rust** (cœur, pool d'événements, sentinelles/supervision, connecteurs, CLI/daemon).
- **L'interface visuelle sera développée avec GPUI** (framework UI natif GPU en Rust).

## 3. Justification

- **Performance & empreinte mémoire** : contrôle fin de la mémoire, concurrence sûre (sans GC), exécution native adaptée aux services système persistants.
- **Stabilité & sûreté** : typage fort et sûreté mémoire critiques pour un système disposant de droits administrateur multi-machines.
- **Écosystème réutilisable** : alignement direct avec des briques Rust existantes (ex. gestion de catalogue/supervision de modèles dans [`S-005` Handy](../03-sources/S-005-handy.md)).

## 4. Conséquences pour la suite

- Toute brique externe (ex. modèle Python ou outil tiers) devra être soit réécrite/intégrée en Rust, soit encapsulée proprement derrière un protocole/superviseur maîtrisé depuis Rust.
- Prévoir un module dédié dans l'application GPUI pour l'exposition des **licences** de toutes les dépendances, modèles et services utilisés.
