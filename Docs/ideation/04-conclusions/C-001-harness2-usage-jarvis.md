# Conclusion — [C-001] Usage de Harness² dans Jarvis

- **Date** : 2026-11-30
- **Questions liées** : `Q-007`, `Q-010` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))
- **Source primaire** : [`S-006` Harness²](../03-sources/S-006-harness2.md) (`arXiv:2610.14224`)
- **Décision associée** : À acter lors de la conception de l'architecture d'auto-amélioration

---

## 1. Verdict

- **Statut** : Partiellement retenu (usage sélectif)
- **Niveau de preuve** : Moyen à Fort (benchmarks JobBench, LAB, WorkBuddy-Bench dans le papier ; évaluation sur contraintes temps réel déduite du mécanisme *Propose–Probe–Compose*)

## 2. Ce qui est retenu pour Jarvis

1. **Décomposition modulaire en 8 composants** (*system prompt, guardrails, memory, tool guidance, subagents, skills, scripts, plugins*) pour structurer proprement le harness autour du modèle principal.
2. **Boucle d'amélioration hors-ligne (*Experience Reflector*)** : capitaliser les leçons vérifiées d'une tâche à l'autre de façon asynchrone/nocturne, en synergie avec [`S-002` SkillOpt](../03-sources/S-002-skillopt.md) et [`S-003` Songe](../03-sources/S-003-songe.md).

## 3. Ce qui est écarté sur le chemin critique temps réel

- **Récursion au niveau tâche (*Propose–Probe–Compose*)** : exclue des interactions vocales et temps réel (`F-06`), car exécuter plusieurs sondes (*probes*) sur une même requête multiplie la latence et la consommation de tokens.
- **Usage toléré uniquement** : pour des tâches longues asynchrones de R&D/ingénierie (`F-15`) où la qualité prime sur la latence immédiate.
