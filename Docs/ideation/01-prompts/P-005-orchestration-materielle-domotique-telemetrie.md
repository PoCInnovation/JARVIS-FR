# Prompt RLEM — [P-005] Orchestration matérielle, domotique et télémétrie temps réel

- **Date** : 2026-11-30
- **Question liée** : `Q-005` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))
- **Destinataire** : RLEM
- **Statut** : Prêt à envoyer
- **Recherche produite** : —

---

## Prompt à copier (R-C-T-C-F)

### Rôle
Tu es un chercheur en systèmes distribués, IoT/systèmes cyber-physiques (CPS) et orchestration temps réel.

### Contexte
Jarvis doit pouvoir interagir avec des équipements physiques (capteurs, domotique, atelier, robots, machines locales), collecter de la télémétrie temps réel, diagnostiquer des pannes et orchestrer des actions fiables sans dépendre aveuglément d'un cloud distant.

### Tâche
1. Comparer les architectures et protocoles standards pour les systèmes cyber-physiques et la domotique (bus événementiels, MQTT, Matter, ROS 2, edge computing vs cloud).
2. Identifier les papiers sur le couplage entre agents IA / LLM et systèmes physiques ou robotiques (latence de contrôle, séparation couche décisionnelle lente vs boucle de contrôle déterministe rapide).
3. Analyser les méthodes scientifiques de diagnostic d'anomalies sur séries temporelles / télémétrie en environnement contraint.

### Contraintes négatives
- Ne pas mélanger boucle de contrôle critique temps réel (déterministe) et inférence probabiliste (LLM) sans analyser les risques de latence et de sûreté.
- Ne pas inventer de métriques ou de références bibliographiques.

### Format attendu
- Architecture en couches recommandée par la littérature (contrôle déterministe vs orchestration sémantique).
- Tableau comparatif des protocoles/bus pertinents.
- Liste vérifiable des papiers et études (Auteurs, Année, Titre, Venue, Lien/DOI/arXiv).
