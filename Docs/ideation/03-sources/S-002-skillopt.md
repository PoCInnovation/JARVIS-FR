# Fiche Source — [S-002] SkillOpt: Executive Strategy for Self-Evolving Agent Skills

- **Auteurs** : Yifan Yang, Ziyang Gong, Weiquan Huang, Qihao Yang, Ziwei Zhou, Zisu Huang, Yan Li, Xuemei Gao, Qi Dai, Bei Liu et al. (Microsoft)
- **Année / Venue** : 2026 — **NeurIPS 2026 Spotlight** (`arXiv:2605.23904`)
- **Dépôt officiel** : https://github.com/microsoft/SkillOpt (v0.2.0, licence MIT)
- **Page projet** : https://microsoft.github.io/SkillOpt/
- **Vérifié le** : 2026-11-30 (lecture directe du dépôt cloné)
- **Question liée** : `Q-010` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))

---

## 1. Thèse principale

Au lieu de modifier les poids d'un modèle ou de laisser un agent réécrire ses instructions sans contrôle, **SkillOpt** traite le fichier de skill (`best_skill.md`, ~300–2 000 tokens) comme l'état entraînable d'un agent figé. Un optimiseur transforme des *rollouts* scorés en éditions bornées (`add / delete / replace`) acceptées **uniquement si elles améliorent strictement un score de validation *held-out***, avec budget de taux d'apprentissage textuel, buffer d'éditions rejetées et mise à jour méta par époque — le tout à **coût nul d'appels supplémentaires à l'inférence**.

La v0.2.0 introduit **SkillOpt-Sleep** (`skillopt-sleep`), un moteur d'auto-évolution nocturne hors-ligne : *harvest → mine → replay → consolidate* derrière une barrière de validation *held-out*.

## 2. Protocole & Preuves empiriques (selon le README du dépôt)

- **Couverture** : 6 benchmarks, 7 modèles cibles, 3 harnais d'exécution (chat direct, Codex CLI, Claude Code CLI).
- **Résultats annoncés** :
  - Meilleur ou ex æquo sur les **52 cellules** `(modèle, benchmark, harnais)` évaluées.
  - Sur `GPT-5.5` (vs sans skill) : **+23,5 pts** en chat direct, **+24,8 pts** dans la boucle agentique Codex, **+19,1 pts** dans Claude Code.
  - **Transférabilité** : les artefacts `best_skill.md` optimisés se transfèrent entre échelles de modèles, entre harnais (Codex $\leftrightarrow$ Claude Code) et vers des benchmarks proches sans ré-optimisation.

## 3. Limites & Conditions d'applicabilité

- L'optimisation requiert un jeu d'évaluation/validation *held-out* représentatif et une métrique de score fiable (risque sinon d'optimiser sur un signal bruité).
- Les gains exacts sur des tâches personnelles hétérogènes (hors benchmarks structurés) dépendent de la qualité de la phase *harvest → mine* des sessions réelles.

## 4. Apport pour Jarvis

- **Valide une voie concrète et rigoureuse pour `F-25` (auto-amélioration)** : plutôt que du *fine-tuning* de poids coûteux ou de l'auto-réécriture libre dangereuse, faire évoluer les skills/procédures de Jarvis **hors-ligne (cycle nocturne / 24h type SkillOpt-Sleep)** derrière une **barrière de validation *held-out*** couplée aux snapshots quotidiens (`F-24`).
- **Compatible avec l'architecture API frontière (`F-18`)** : le modèle principal reste figé (API) tout en bénéficiant d'une amélioration continue sans surcoût d'inférence.
