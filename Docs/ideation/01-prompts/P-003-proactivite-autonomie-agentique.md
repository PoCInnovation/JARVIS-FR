# Prompt RLEM — [P-003] Proactivité et autonomie agentique fiable

- **Date** : 2026-11-30
- **Question liée** : `Q-003` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))
- **Destinataire** : RLEM
- **Statut** : Prêt à envoyer
- **Recherche produite** : —

---

## Prompt à copier (R-C-T-C-F)

### Rôle
Tu es un chercheur en systèmes multi-agents, prise de décision séquentielle et alignement/fiabilité des agents autonomes.

### Contexte
Un Jarvis ne se contente pas de répondre à des requêtes : il observe passivement, détecte des anomalies, anticipe des besoins et peut prendre des initiatives (alertes, actions préventives). Or, une proactivité mal calibrée génère du bruit, de la fatigue cognitive ou des actions dangereuses.

### Tâche
1. Explorer la littérature scientifique sur les agents proactifs, la détection d'anomalies contextuelles et les modèles d'interruption opportune (*mixed-initiative interaction*, *proactive agents*).
2. Étudier les mécanismes formels d'encadrement de l'autonomie : calibration de confiance, *human-in-the-loop* (HITL), budgets d'action, politiques de décision sous incertitude (POMDP, planification hiérarchique, garde-fous).
3. Identifier les métriques utilisées pour évaluer la proactivité utile vs intrusive.

### Contraintes négatives
- Ne pas inventer de références ni de taux de succès non sourcé.
- Éviter les généralités sur "les agents autonomes" sans ancrage dans des études empiriques ou formelles.
- Signaler explicitement les cas d'échec documentés en boucle fermée.

### Format attendu
- Synthèse des modèles de proactivité et d'encadrement d'autonomie (tableau comparatif des mécanismes de contrôle).
- Sources primaires vérifiables (Auteurs, Année, Titre, Venue, Lien/DOI/arXiv).
- Recommandations sur les seuils et garde-fous indispensables dès la conception.
