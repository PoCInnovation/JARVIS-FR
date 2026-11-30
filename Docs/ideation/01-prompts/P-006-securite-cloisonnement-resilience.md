# Prompt RLEM — [P-006] Sécurité, cloisonnement et résilience d'un assistant système

- **Date** : 2026-11-30
- **Question liée** : `Q-006` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))
- **Destinataire** : RLEM
- **Statut** : Prêt à envoyer
- **Recherche produite** : —

---

## Prompt à copier (R-C-T-C-F)

### Rôle
Tu es un chercheur en cybersécurité, sécurité des systèmes d'exploitation et sécurité des agents IA.

### Contexte
Un assistant de type Jarvis dispose d'accès étendus (fichiers personnels, réseau, APIs, capteurs, équipements physiques). Un compromis (injection de prompt indirecte, fuite de données, exécution non autorisée) aurait un impact critique.

### Tâche
1. Recenser la littérature scientifique sur les vecteurs d'attaque spécifiques aux agents IA connectés à des outils (*prompt injection* directe/indirecte, *confused deputy*, exfiltration via outils, empoisonnement de mémoire).
2. Identifier les architectures de défense prouvées : contrôle d'accès par capacités (*capability-based security*), séparation privilèges/planification (*Dual LLM* / CaMeL / sandboxing matériel ou OS), flux d'information contrôlés (*Information Flow Control*).
3. Évaluer les compromis entre sécurité stricte, vie privée (exécution locale/hybride) et ergonomie d'un assistant personnel.

### Contraintes négatives
- Ne pas considérer le simple "prompting défensif" comme une barrière de sécurité fiable.
- Ne pas inventer de vulnérabilités, d'outils ou de papiers non vérifiés.
- Privilégier les papiers de conférences sécurité/IA reconnues (IEEE S&P, USENIX Security, CCS, NDSS, NeurIPS, ICML, etc.).

### Format attendu
- Modèle de menace structuré pour un assistant personnel à larges privilèges.
- Tableau comparatif des mécanismes de défense architecturaux (efficacité prouvée, limites, surcoût).
- Liste des sources primaires (Auteurs, Année, Titre, Venue, Lien/DOI/arXiv).
