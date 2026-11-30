# Fiche Source — [S-006] Harness² (Google Research)

- **Auteurs / Organisation** : Google Research
- **Papier** : `arXiv:2610.14224` — *Harness²: Recursive Agent Harnessing for an Open World*
- **Dépôt officiel** : https://github.com/google-research/harness2 (Licence : **Apache-2.0**)
- **Site** : https://harness2.github.io
- **Vérifié le** : 2026-11-30 (lecture directe du dépôt cloné)
- **Question liée** : `Q-007`, `Q-010` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))
- **Conclusion associée** : [`C-001`](../04-conclusions/C-001-harness2-usage-jarvis.md)

---

## 1. Thèse principale

Un **harness** est tout le système autour du modèle qui lui permet d'agir comme un agent : **system prompt, guardrails, memory, tool guidance, subagents, skills, scripts, plugins** (8 composants éditables). **Harness²** optimise ce système à poids de modèle figés via **deux niveaux de récursion** :
1. **Récursion au niveau tâche (*Propose–Probe–Compose*)** : propose des modifications du harness, les teste (*probe*) sur la tâche courante (en parallèle ou séquentiel), et compose un harness affiné à partir des contrastes comportementaux, sans vérité terrain (*ground-truth*).
2. **Récursion au niveau harnessing (*Experience Reflector*)** : met à jour un *improvement harness* persistant avec les leçons vérifiées d'une tâche à l'autre.

## 2. Résultats annoncés (selon le README)

- Gains sur `GLM-5` et `Gemini 3.5 Flash` : jusqu'à **+11,5 pts** sur WorkBuddy-Bench, **+4,5 pts** sur JobBench, et **+11,8 pts** sur le taux de passage partiel de LAB.

## 3. Apport pour Jarvis (Analyse critique)

- **Très pertinent sur le plan conceptuel** : découpe proprement l'agent en 8 briques modulaires (dont *guardrails*, *scripts*, *skills*, *memory*) et complète [`S-002` SkillOpt](./S-002-skillopt.md) (qui optimise un fichier de skill hors-ligne) en ajoutant l'adaptation du harness entier (*Propose–Probe–Compose*).
- **Point de vigilance pour Jarvis** : la récursion au niveau tâche (*probe* multiple sur une même requête) **multiplie les appels LLM et la latence**, ce qui va à l'encontre de nos contraintes temps réel (`F-06`) et frugalité en tokens (`Q-007`). En revanche, la boucle d'amélioration hors-ligne (*Experience Reflector* sur traces passées) et la structuration en 8 composants sont directement exploitables.
