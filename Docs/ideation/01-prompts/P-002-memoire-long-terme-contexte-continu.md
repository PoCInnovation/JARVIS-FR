# Prompt RLEM — [P-002] Mémoire long terme et contexte continu

- **Date** : 2026-11-30
- **Question liée** : `Q-002` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))
- **Destinataire** : RLEM
- **Statut** : Prêt à envoyer
- **Recherche produite** : —

---

## Prompt à copier (R-C-T-C-F)

### Rôle
Tu es un chercheur en intelligence artificielle spécialisé en systèmes à mémoire augmentée, graphes de connaissances et architectures d'agents persistants.

### Contexte
Dans le cadre du projet Jarvis, l'assistant doit maintenir une mémoire long terme fiable (projets, préférences, faits techniques, historique) et un contexte continu de l'environnement de l'utilisateur sur des semaines ou des mois, sans dégradation ni oubli catastrophique.

### Tâche
1. Recenser les architectures de mémoire pour agents IA dans la littérature scientifique (mémoire épisodique/sémantique/procédurale, RAG hiérarchique, graphes temporels, architectures inspirées des sciences cognitives / MemGPT / HippoRAG / Zep, etc. si pertinentes et publiées).
2. Analyser les benchmarks d'évaluation de mémoire long terme (rétention, mise à jour de faits contradictoires, oubli sélectif, latence de rappel, dérive de contexte).
3. Identifier les compromis entre fenêtre de contexte brute, indexation vectorielle, graphes de connaissances et compression mémorielle.

### Contraintes négatives
- Ne pas inventer de papiers, de métriques ou de noms de benchmarks.
- Ne pas se limiter à du "RAG classique" sans analyser ses limites prouvées sur la cohérence temporelle et la mise à jour des connaissances.
- Séparer clairement les preuves expérimentales des propositions purement théoriques.

### Format attendu
- Taxonomie des mécanismes de mémoire avec tableau comparatif (rappel, cohérence temporelle, coût de stockage/latence, complexité).
- Liste vérifiable des papiers et benchmarks (Auteurs, Année, Titre, Venue, Lien/DOI/arXiv).
- Limites identifiées et critères scientifiques pour choisir une architecture mémoire.
