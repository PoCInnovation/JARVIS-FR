# Fiche Source — [S-003] Songe (Sous Labs)

- **Dépôt officiel** : https://github.com/sous-labs/songe (Licence : **Apache-2.0**)
- **Site** : https://souslabs.ai
- **Vérifié le** : 2026-11-30 (lecture directe du dépôt cloné)
- **Question liée** : `Q-010` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))

---

## 1. Thèse principale

**Songe** est un moteur d'entraînement local qui se place en proxy OpenAI-compatible entre l'agent et le serveur de modèles local (`vLLM`, `llama.cpp`, `mlx-lm`, `LM Studio`, `Ollama`). Il enregistre les conversations et, lorsque la machine est **inactive** (*idle compute*), entraîne un adaptateur **LoRA** par *self-distillation* (*Quick Dream* pour les préférences, *Deep Dream* pour le modèle), vérifie le gain sur les conversations passées et ne sert le nouvel adaptateur que s'il surpasse la version active.

## 2. Caractéristiques clés

- **100 % local par défaut** (GPU NVIDIA/AMD via PyTorch ou Apple Silicon via MLX ; sans GPU, mode proxy/enregistrement uniquement).
- **Distillation frontière optionnelle** (`songe distill on`) avec rédaction des secrets et budget nocturne.
- **Sécurité / Rollback** : retour en un clic à toute version antérieure ; Songe n'exécute jamais les outils de l'utilisateur.

## 3. Apport pour Jarvis

- Complémentaire de [`S-002` SkillOpt](./S-002-skillopt.md) : **SkillOpt** optimise les *skills* (texte) pour un modèle figé (API frontière), tandis que **Songe** spécialise les **petits modèles locaux** (sentinelles / Thinker local) pendant les périodes d'inactivité.
