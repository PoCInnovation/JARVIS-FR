# Fiche Source — [S-001] Heartbeat Thinking: Speculative Reasoning and Tool Execution While Listening in Realtime Voice Agents

- **Auteurs** : Zhenyu Zhang, Kewei Fu, Yongqi Tong, Chenzhi Zheng, Wei Wu, Jiang-Ming Yang, Jianshe Li (Ant International)
- **Année / Venue** : Octobre 2026 — `arXiv:2610.26233v1 [cs.CL]`
- **Fichier local** : [`2610.26233v1.pdf`](./2610.26233v1.pdf)
- **Vérifié le** : 2026-11-30
- **Question liée** : `Q-001`, `Q-003`, `Q-006` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))

---

## 1. Thèse principale

Les pipelines vocaux classiques attendent la fin de la parole (VAD) avant de raisonner et d'appeler des outils. **Heartbeat Thinking** découple la préparation spéculative de la réponse finale :
- Pendant l'écoute, un **Thinker** est invoqué périodiquement (tous les $\Delta = 500\text{ ms}$, max $K = 2$ invocations concurrentes sans s'interrompre mutuellement) sur les transcriptions ASR partielles et un état partagé des raisonnements/appels déjà terminés, et lance les outils **de façon asynchrone**.
- À la fin de la parole (VAD), un **Responder** (ReAct, potentiellement un autre modèle) reçoit le transcript final et un *snapshot* $\mathcal{R}_c$ des résultats déjà terminés, annule les tâches spéculatives en attente, vérifie la cohérence avec la requête complète et complète la réponse.

## 2. Protocole & Preuves empiriques

- **Benchmarks** : `SpeechFCEval` (1 914 exemples, *function calling*), `FDBench v3` (100 enregistrements avec hésitations/disfluences), `AudioCRAG` (1 312 exemples, RAG vocal).
- **Configuration latence** : ASR `Qwen3-ASR-1.7B`, TTS `Qwen3-TTS-12Hz-1.7B-Base`, Thinker `Qwen3.6-35B-A3B`, Responder `DeepSeek-V4-Flash`.
- **Résultats clés** :
  - **Couverture d'outils spéculative (STC)** : +10,56 pts sur SpeechFCEval (43,69 % vs 33,13 % SHANKS), +16,00 pts sur FDBench v3 (50,67 % vs 34,67 %), +42,37 pts sur AudioCRAG (62,42 % vs 20,05 %).
  - **Latence de réponse finale (FDBench v3)** : **4,39 s** (vs 6,90 s SHANKS soit **-36,4 %**, et 8,08–8,52 s pour Pipecat/Speech-to-Speech/LiveKit soit **-45,7 %** vs Pipecat).
  - **Qualité finale** : améliore FDBench v3 (Quality 72 % → 77 %, Pass@1 57 % → 65 %), mais baisse légèrement sur SpeechFCEval (67,95 % → 66,85 %) et AudioCRAG (57,24 % → 55,49 %) par rapport à SHANKS.

## 3. Limites & Conditions d'applicabilité

- **Actions à effets de bord (critique)** : dans l'étude de cas (Section D), un appel spéculatif modifiant l'état (ajout au panier avant d'entendre la contrainte de budget) n'est pas annulé par une recherche ultérieure corrigée.
- **Réutilisation incohérente** : sur 4,0 % des enregistrements FDBench v3, la réponse finale mélange un résultat spéculatif obsolète ou erroné malgré des arguments corrigés.
- **Ordonnancement fixe** : intervalle $\Delta$ fixe sans déclenchement adaptatif selon la nouveauté du transcript ; résultats arrivant après le *handoff* VAD $c$ sont jetés.
- **Coût d'inférence** : plusieurs appels Thinker parallèles pendant la parole augmentent le coût de calcul.

## 4. Apport pour Jarvis

- **Valide** l'idée d'exécuter du raisonnement et des outils pendant que l'utilisateur parle via une architecture découplée `Thinker` (périodique/asynchrone) + `Responder` (VAD-triggered) + état partagé.
- **Contrainte de sûreté immédiate** : n'autoriser en exécution spéculative que des outils **en lecture seule / idempotents** (recherche, lecture d'état, pré-chargement), et bloquer toute action mutante/irréversible tant que la requête finale n'est pas validée par le `Responder`.
