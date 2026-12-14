# Idéation — Approche scientifique (Jarvis)

Cet espace organise la phase d'idéation du projet **Jarvis** selon une **démarche scientifique rigoureuse** : toute orientation produit ou technique doit s'appuyer sur des papiers de recherche, des benchmarks reproductibles ou des éléments empiriques vérifiés.

La majorité des explorations documentaires est déléguée à **RLEM**.

> **Présentation & Vue d'ensemble** : [`SYNTHESE-PRESENTATION.md`](./SYNTHESE-PRESENTATION.md) (inclut un **pitch oral** + le dossier complet mis au propre).

## Pipeline d'idéation

```text
00-cadrage ──▶ 01-prompts ──▶ 02-recherches ──▶ 03-sources ──▶ 04-conclusions ──▶ 05-decisions
(Hypothèses)    (RLEM)         (Retours bruts)   (Papiers)      (Preuves/Bilans)    (Choix actés)
```

| Dossier | Rôle |
| :--- | :--- |
| [`00-cadrage/`](./00-cadrage/vision-initiale.md) | [`vision-initiale.md`](./00-cadrage/vision-initiale.md), [`architecture-core-ports.md`](./00-cadrage/architecture-core-ports.md), [`features-possibles.md`](./00-cadrage/features-possibles.md), [`questions-ouvertes.md`](./00-cadrage/questions-ouvertes.md), [`metriques-evaluation.md`](./00-cadrage/metriques-evaluation.md) |
| [`01-prompts/`](./01-prompts/_template-prompt.md) | Prompts R-C-T-C-F (`P-001` à `P-006`) envoyés à RLEM |
| [`02-recherches/`](./02-recherches/_template-recherche.md) | Synthèses et résultats bruts retournés par RLEM |
| [`03-sources/`](./03-sources/_template-papier.md) | Fiches vérifiées : `S-001` à `S-007` et `Memorilla` |
| [`04-conclusions/`](./04-conclusions/_template-conclusion.md) | Conclusions argumentées (`C-001` Harness²) |
| [`05-decisions/`](./05-decisions/_template-decision.md) | Décisions actées (`D-001` Stack Rust + GPUI) |

## Règles de fonctionnement

1. **Traçabilité** : chaque fichier suit la convention `YYYY-MM-DD-sujet-en-kebab-case.md` (ou `ID-sujet.md`) et référence ses fichiers amont/aval.
2. **Preuve avant opinion** : aucune conclusion sans lien vers une source primaire vérifiée dans `03-sources/`.
3. **Séparation stricte** : rien ici ne doit être considéré comme une spécification finale tant qu'une décision n'est pas actée dans `05-decisions/`.
