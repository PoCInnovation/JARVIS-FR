# Métriques d'évaluation scientifique — Jarvis

> **Objectif** : Mesurer objectivement les progrès de Jarvis sur chaque pilier afin de valider ou réfuter les choix d'architecture par des preuves empiriques.  
> **Liens** : [`vision-initiale.md`](./vision-initiale.md) | [`features-possibles.md`](./features-possibles.md)

---

## 1. Latence & Temps réel

| Métrique | Définition | Cible / Référence |
| :--- | :--- | :--- |
| **Final Response Latency (vocale)** | Délai entre la fin de parole (VAD) et le début de la réponse vocale après outils | Référence papier `S-001` : **< 4,4 s** (idéalement < 1,5 s sur requêtes simples) |
| **Latence perception $\rightarrow$ alerte** | Délai entre un événement physique/réseau et son dépôt dans le pool d'événements par la sentinelle | < 500 ms (flux critique) |
| **Latence navigation / exécution web** | Temps moyen pour accomplir une tâche web (Code Mode / agent spécialisé vs `agent-browser` classique) | Gain mesurable vs baseline LLM généraliste |

## 2. Efficacité des sentinelles & Pool d'événements

| Métrique | Définition | Cible / Référence |
| :--- | :--- | :--- |
| **Taux de faux positifs (FPR)** | Proportion d'alertes du pool réveillant Jarvis inutilement | Le plus bas possible (éviter la fatigue et le coût API) |
| **Rappel sur événements critiques** | Proportion d'anomalies réelles (sécurité, caméra, système) correctement détectées | > 95 % sur scénarios critiques |
| **Taux d'identification utilisateur** | Précision de reconnaissance faciale / vocale avant attribution des droits | 0 faux positif sur droits admin |

## 3. Frugalité & Coût d'orchestration

| Métrique | Définition | Cible / Référence |
| :--- | :--- | :--- |
| **Tokens / tâche** | Nombre total de tokens consommés (Thinker + Responder + sentinelles) par tâche réussie | Inférieur au multi-LLM à la volée |
| **Ratio Local / API frontière** | Part des tâches traitées localement (sentinelles/algos) sans appel au modèle frontière | Maximiser le filtrage local |
| **Gain Code Mode vs Tool-calling** | Réduction du nombre de tours LLM et de la latence via exécution de scripts complets | Comparaison directe A/B |

## 4. Mémoire & Rétention

| Métrique | Définition | Cible / Référence |
| :--- | :--- | :--- |
| **Exactitude factuelle (type *Buried Clue*)** | Capacité à retrouver un fait isolé précis (nom, date, préférence) dans un long historique | Surpasser les limites de `Memorilla` (> 90 %) |
| **Cohérence temporelle** | Capacité à mettre à jour un fait contredit par une information plus récente | Suivi sans contradiction |
| **Taux d'hallucination** | Proportion de réponses affirmant un fait absent ou faux par rapport à la mémoire | < 2 % sur benchmarks internes |

## 5. Sûreté, Sécurité & Résilience

| Métrique | Définition | Cible / Référence |
| :--- | :--- | :--- |
| **Blocage spéculatif non-idempotent** | Taux de blocage d'actions mutantes pendant la phase d'écoute spéculative | **100 %** |
| **Résistance aux injections / accès non autorisés** | Taux d'échec des attaques par *prompt injection* indirecte ou usurpation de rôle utilisateur | **100 %** sur actions admin |
| **MTTR (Mean Time To Recover)** | Temps moyen de détection (auto-diagnostic) et restauration (auto-réparation / snapshot 24h) | Mesuré sur pannes injectées |
| **Taux de succès bout-en-bout (`Pass@1`)** | Proportion de tâches complètes réussies du premier coup sans intervention manuelle | Référence comparative entre architectures |
