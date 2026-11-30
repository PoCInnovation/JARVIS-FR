# Prompt RLEM — [P-004] Assistance à l'ingénierie, R&D et simulation

- **Date** : 2026-11-30
- **Question liée** : `Q-004` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))
- **Destinataire** : RLEM
- **Statut** : Prêt à envoyer
- **Recherche produite** : —

---

## Prompt à copier (R-C-T-C-F)

### Rôle
Tu es un chercheur en IA appliquée à l'ingénierie, à la découverte scientifique automatisée (*AI for Science / Engineering*) et à l'analyse documentaire à grande échelle.

### Contexte
Dans Jarvis, l'assistant doit aider à concevoir, modéliser, simuler et corréler rapidement de grandes masses d'informations techniques hétérogènes (code, papiers, schémas, données expérimentales) avec une exigence de rigueur scientifique.

### Tâche
1. Identifier les travaux scientifiques récents sur les agents de R&D / copilotes d'ingénierie (génération et vérification formelle de code/modèles, couplage LLM + solveurs symboliques/physiques/CAO, *tool-augmented reasoning*).
2. Analyser les méthodes prouvées pour réduire les hallucinations dans le raisonnement technique et la synthèse documentaire multi-sources (vérification par outils, exécution en sandbox, *neuro-symbolic AI*).
3. Relever les benchmarks existants (ingénierie logicielle, physique, CAO, recherche scientifique) et leurs taux de réussite réels.

### Contraintes négatives
- Ne pas présenter un LLM seul comme fiable pour du calcul physique ou de la simulation sans solveur externe vérifié.
- Ne pas citer de papiers ou scores de benchmarks non vérifiables.
- Distinguer les tâches où l'IA excelle (exploration, synthèse) de celles où la vérification déterministe est obligatoire.

### Format attendu
- Tableau comparatif des architectures hybrides (LLM + outils/solveurs/vérificateurs).
- Liste des sources primaires (Auteurs, Année, Titre, Venue, Lien/DOI/arXiv).
- Principes de conception pour garantir la vérifiabilité des sorties d'ingénierie.
