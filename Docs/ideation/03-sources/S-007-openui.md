# Fiche Source — [S-007] OpenUI (Thesys)

- **Dépôt officiel** : https://github.com/thesysdev/openui (Licence : **MIT**)
- **Site / Docs** : https://openui.com
- **Vérifié le** : 2026-12-03 (lecture directe du dépôt cloné)
- **Question liée** : `Q-001` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))

---

## 1. Thèse principale

**OpenUI** est un framework de **Generative UI** (*UI générée à la volée par le modèle*) structuré autour d'**OpenUI Lang**, un langage compact conçu pour le **streaming** :
1. On définit une bibliothèque de composants typés (tableaux, graphiques, formulaires, tableaux de bord, etc.).
2. Le modèle reçoit un *system prompt* généré à partir de ces composants autorisés.
3. Il streame une réponse en **OpenUI Lang** que le client parse et affiche progressivement en temps réel.

## 2. Benchmarks de frugalité (selon `README.md` / `benchmarks/`)

Mesuré avec `tiktoken` (encodeur GPT-5) sur 7 scénarios d'interface (table simple, graphique, formulaire, dashboard, page pricing, panneau réglages, fiche produit) :
- **OpenUI Lang** consomme **4 800 tokens** au total contre **10 180** pour Vercel JSON-Render (**-52,8 %**) et **9 948** pour Thesys C1 JSON (**-51,7 %**), avec jusqu'à **-67,1 %** sur les formulaires.

## 3. Limites & Compatibilité avec la stack (`D-001`)

- Les runtimes officiels (`@openuidev/react-lang`, `vue-lang`, `svelte-lang`, `angular-lang`, `lang-core`) sont en **TypeScript/JS**, alors que l'interface principale de Jarvis est en **Rust + GPUI** ([`D-001`](../05-decisions/D-001-stack-rust-gpui.md)).
- Pas d'intégration directe des packages React dans GPUI : il faudrait soit **porter un parseur OpenUI Lang en Rust** vers des composants GPUI natifs (en s'appuyant sur `spec/`), soit utiliser OpenUI uniquement sur une éventuelle interface web distante (tunnel HTTP).

## 4. Apport pour Jarvis

- **Très forte synergie avec `F-07` (HUD contextuel) et `F-26` (frugalité en tokens)** : permet à Jarvis de générer dynamiquement des interfaces riches en streaming (alertes du pool d'événements, télémétrie, formulaires de confirmation, tableaux) tout en économisant ~50–67 % de tokens par rapport au JSON et en restreignant strictement le modèle aux composants autorisés.
