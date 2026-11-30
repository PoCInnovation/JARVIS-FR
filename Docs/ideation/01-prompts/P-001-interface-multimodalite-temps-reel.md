# Prompt RLEM — [P-001] Interface vocale et multimodale temps réel

- **Date** : 2026-11-30
- **Question liée** : `Q-001` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))
- **Destinataire** : RLEM
- **Statut** : Prêt à envoyer
- **Recherche produite** : —

---

## Prompt à copier (R-C-T-C-F)

### Rôle
Tu es un chercheur en interaction humain-machine (HCI), traitement automatique de la parole et systèmes multimodaux temps réel.

### Contexte
Nous concevons un assistant personnel intelligent ("Jarvis"). Nous voulons évaluer scientifiquement les architectures permettant une interaction vocale et multimodale (voix, vision, affichage HUD/spatial) à très faible latence, avec gestion des interruptions (barge-in) et adaptation du ton au contexte.

### Tâche
1. Identifier les papiers scientifiques et benchmarks de référence récents sur les pipelines vocaux/multimodaux temps réel (approches en cascade ASR→LLM→TTS vs modèles natifs speech-to-speech / omni-modaux).
2. Comparer ces approches sur des métriques mesurables : latence bout-en-bout (TTFB / turn-taking), gestion des interruptions, précision contextuelle, coût de calcul (local vs cloud).
3. Évaluer l'état de l'art scientifique sur les interfaces adaptatives / HUD contextuels (charge cognitive, ergonomie, taux d'erreur utilisateur).

### Contraintes négatives
- Ne pas inventer de citations, d'auteurs, de chiffres ou de benchmarks non vérifiés.
- Distinguer explicitement les résultats démontrés empiriquement des extrapolations ou promesses marketing.
- Privilégier les papiers peer-reviewed (Interspeech, ICASSP, ACL, CHI, NeurIPS, etc.), arXiv récents avec code/benchmarks reproductibles, et éviter les articles de blog sans données.

### Format attendu
- Tableau comparatif des architectures (critères : latence, multimodalité, coût, exécution locale possible).
- Liste structurée des sources primaires (Auteurs, Année, Titre, Venue, Lien/DOI/arXiv).
- Synthèse des verrous scientifiques actuels et recommandations d'orientation.
