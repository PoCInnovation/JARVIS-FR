# Fiche Source — [S-009] Modèles « System One » ouverts : décider vite, en local et en français

- **Concept** : les modèles « System One », nommés d'après le Système 1 de Kahneman (la pensée rapide). Le terme a été popularisé par TypeSafe AI avec **Jev** (15/09/2026, API hébergée en accès anticipé), puis repris par des modèles ouverts publiés sur Hugging Face.
- **Référence de synthèse** : H. Roitman, *The Hitchhiker's Guide to System 1 Models: Fast Decision-Making Beyond LLMs*, `arXiv:2610.33775` (24/10/2026).
- **Vérifié le** : 2026-12-14. ⚠️ Une partie des informations vient de sources secondaires (blogs, agrégateurs). **Avant le spike D-009, relire les cartes de modèle Hugging Face et le dépôt llama.cpp.** Sauf mention contraire, les chiffres de performance sont ceux publiés par les éditeurs.
- **Liens internes** : `F-09` ([features-possibles.md](../00-cadrage/features-possibles.md)), dont le « GEV » désigne très probablement Jev ; `F-17`, `F-23`, `Q-007` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md)) ; `D-009` (à rédiger) ; [`S-001` Heartbeat Thinking](./S-001-heartbeat-thinking.md).

---

## 1. Thèse principale

Les LLM autorégressifs sont lents et coûteux pour les **décisions courantes** : router une demande, classer, autoriser ou non, savoir quand répondre. Un modèle **System One** fonctionne autrement :

- on lui donne un **état** (texte, JSON, parfois une image) et des **questions fermées** dont les réponses possibles sont définies à l'avance ;
- il répond en **une seule passe**, avec une **probabilité** pour chaque réponse ;
- il ne produit jamais de texte libre.

L'architecture visée est une **cascade** : le modèle rapide tranche seul, et ne passe la main au modèle lent (le « Système 2 », un LLM) que si sa confiance est basse.

**Le concept ne dépend d'aucun fournisseur.** L'étude de Roitman range dans cette famille des classifieurs à encodeur classiques, des modèles de récompense, des moteurs de décision non autorégressifs, des modèles contrastifs et des modèles d'extraction. Elle estime environ 30 ms pour un routeur System 1, contre environ 500 ms pour un routage par LLM (estimation du papier, pas une mesure).

## 2. Panorama des modèles ouverts

### 2.1 Encodeurs légers, pour les réflexes

| Modèle | Ce que c'est | Français | Intérêt pour Jarvis |
|---|---|---|---|
| **CamemBERTv2 / CamemBERTav2** (Inria, `almanach`) | Encodeurs français, novembre 2024 | Natif | Base d'un classifieur d'intention |
| **ModernCamemBERT** (`almanach/moderncamembert-base`) | Encodeur français à l'architecture ModernBERT | Natif | Plus rapide. D'après ses auteurs, la génération précédente reste meilleure quand on a peu d'exemples |
| **EuroBERT** | Encodeurs multilingues européens, mars 2025 | Oui | Contexte long, utile pour classer un état riche |
| **GLiClass** (Knowledgator) | Classification zéro-shot en une passe : les étiquettes sont données en entrée | `gliclass-x-base` annoncé multilingue, à vérifier | Prototyper avant d'avoir des données |

- **Entraînement avec peu de données : SetFit.** Un sentence transformer est affiné par apprentissage contrastif, puis on entraîne une petite tête de classification. Le papier bat le fine-tuning classique avec 8 exemples par classe, et utilise `paraphrase-multilingual-mpnet-base-v2` pour le multilingue.
- **La calibration n'est pas fournie d'office.** Les probabilités d'un encodeur ne sont pas fiables telles quelles. Il faut les recalibrer sur le jeu held-out (par exemple par *temperature scaling*) pour que les seuils d'escalade aient un sens.

### 2.2 Détection de fin de tour, pour savoir quand répondre

C'est une décision System One typique de la voix : c'est le « sémantique / VAD » de `F-09`.

| Modèle | Licence | Français | Remarques |
|---|---|---|---|
| **Smart Turn v2** (Pipecat / Daily, `pipecat-ai/smart-turn-v2`) | Open source (poids, script d'entraînement et données) | Oui, parmi 14 langues | 95,46 % de précision en français, sur données synthétiques (éditeur). Travaille directement sur l'audio (base wav2vec2) |
| **LiveKit turn detector** | LiveKit Model License, pas une licence open source standard | Multilingue | Environ 25 ms et 400 Mo de RAM (éditeur) |
| **NAMO v1** (VideoSDK) | À vérifier | Oui | Base mmBERT, 85,0 % en français (éditeur) |

### 2.3 Modèles de décision ouverts, pour les états riches

Ce sont de petits modèles génératifs réentraînés pour la décision. Ils prennent un état partagé, des questions nommées et éventuellement une image, et renvoient une distribution de réponses en une passe.

| Modèle | Taille | Licence | Remarques |
|---|---|---|---|
| **Intern-Decision** (`internlm/intern-decision`) | 0,8B, 2B, 4B | Apache-2.0, selon un blog | Base Qwen3.5, multimodal, contexte de 8 192 tokens. Benchmarks de l'éditeur (`arXiv:2610.22131`) |
| **vLLM-SR d3-mini** (`vllm-sr/d3-mini`) | 4,5B | À vérifier | Le plus petit du classement « Jev Decision Index », mesuré sur GPU de data center |
| **GGUF prêts pour llama.cpp** : Julia-1, Laya, Kev-4B, lev, OpenJev | Variable | **OpenJev : CC BY-NC 4.0, non commercial** | Collection `ggml-org` sur Hugging Face |

- **Le français n'est documenté pour aucun de ces modèles.** Les sources les décrivent comme multimodaux, pas comme multilingues.
- **Les gros modèles du classement** (vLLM-SR d3, Decider 31B, Sieve, de 9 à 35 milliards de paramètres) visent des GPU de data center. Ils sont hors de portée d'un poste Windows.

**Servir ces modèles en local.** Depuis le 02/10/2026, `llama-server` (llama.cpp) expose un point d'accès `/v1/systemone`, en build de pré-release (b11361), au format de l'API TypeSafe. Ollama (v0.35.0 et plus), Lemonade, LiteLLM, OpenRouter et Pydantic AI exposent le même point d'accès. **Conséquence : la même interface sert un modèle local ou une API, et le fournisseur devient interchangeable.**

### 2.4 Sécurité, après le POC

**Llama Prompt Guard 2** (Meta) détecte les injections de prompt dans du contenu externe (pages web, mails). Il existe en 86M (multilingue) et en 22M (plus rapide, plus faible en multilingue). Inutile tant que Jarvis ne lit pas de contenu externe.

### 2.5 Exécution depuis Rust

- **`ort`** (ONNX Runtime) : exécute les encodeurs exportés en ONNX depuis le core, sans Python. C'est le moteur qu'utilise *Text Embeddings Inference* de Hugging Face.
- **`candle`** (Hugging Face) : alternative entièrement en Rust.
- **`llama-server`** : processus séparé, appelé en HTTP local, pour les modèles de décision.
- Un modèle disponible seulement en Python tourne dans un worker supervisé derrière le protocole (point 6 du plan).

## 3. Limites & Conditions d'applicabilité

- **Questions fermées uniquement** : il faut connaître les réponses possibles à l'avance.
- **Le modèle peut se tromper de décision avec assurance.** Les seuils d'escalade dépendent de sa calibration, qu'il faut construire et mesurer.
- **Le français** n'est couvert explicitement que par les encodeurs (CamemBERT, EuroBERT) et par Smart Turn v2.
- **Les chiffres viennent des éditeurs**, et le classement des modèles de décision est mesuré sur GPU de data center : rien ne dit ce qu'ils donnent sur nos machines.
- **`/v1/systemone` est en pré-release** dans llama.cpp : l'API peut changer.
- **Licences** : OpenJev est non commercial ; le détecteur de LiveKit a sa propre licence.
- **Jev (TypeSafe)** n'est pas retenu pour le POC : API hébergée en accès anticipé, aller-retour réseau à chaque décision, dépendance à un fournisseur, confidentialité. Comme il partage le format `/v1/systemone`, il reste branchable plus tard sans changer de code.

## 4. Apport pour Jarvis

**Recommandation : une couche System One en deux étages, entièrement locale**, entre les sentinelles (`F-17`) et le modèle frontière (`F-18`).

| Étage | Décisions | Candidat de départ | Où il tourne |
|---|---|---|---|
| **A. Réflexes** | Intention de la commande ; réflexion nécessaire ou non ; tri vers le layer passif (`F-32`) | Encodeur français (CamemBERTv2 ou ModernCamemBERT) affiné avec SetFit. GLiClass pour prototyper | Core, via `ort` |
| **A'. Fin de tour** | L'utilisateur a-t-il fini de parler ? | Smart Turn v2, évalué dans le spike voix (D-007) | Node : l'audio ne quitte pas le poste |
| **B. États riches** | Plusieurs questions sur l'état des layers, éventuellement avec une capture d'écran | Intern-Decision 0,8B ou 2B, servi par `llama-server` sur `/v1/systemone` | Service local à côté du core |

- **Les actions sensibles restent décidées par des règles**, à partir des métadonnées déclarées par chaque capability, dans l'étape `pre-execute` (`F-23`). Un modèle peut ajouter une confirmation, jamais en retirer une.
- **L'étage B n'est adopté que s'il fait mieux que l'étage A** sur nos cas. Sinon, l'étage A suffit pour le POC.
- **Spike D-009** : comparer A, B et le modèle frontière seul (référence) sur les intentions du jeu d'évaluation d'Édouard. Critères : latence sur nos machines, précision, calibration, mémoire, tenue en français.
- **Complémentaire de Heartbeat Thinking** : System One **évite** l'appel au LLM, Heartbeat **l'avance** quand il est nécessaire.

## Sources

- [Roitman, *The Hitchhiker's Guide to System 1 Models* (arXiv 2610.33775)](https://arxiv.org/pdf/2610.33775)
- [Turing Post, *Exploring System One AI models beyond Jev: 15 outstanding models*](https://www.turingpost.com/p/exploring-system-one-ai-models-beyond-jev-15-outstanding-models)
- [HackerNoon, *20 best open-source AI decision models you can run locally in 2026*](https://hackernoon.com/20-best-open-source-ai-decision-models-you-can-run-locally-in-2026)
- [llama.cpp : décision locale avec `/v1/systemone` (rohitai.com)](https://rohitai.com/blog/llama-cpp-systemone-local-decision-model-serving)
- [llama.cpp adds a typed-decision API (RuntimeWire)](https://runtimewire.com/article/llama-cpp-typed-decision-api)
- [OpenJev GGUF (Hugging Face)](https://huggingface.co/ggml-org/OpenJev-GGUF)
- [Ollama, API System One](https://docs.ollama.com/api/systemone)
- [Intern-Decision (arXiv 2610.22131)](https://arxiv.org/pdf/2610.22131)
- [Intern-Decision 0.8B, ce qu'on en sait (OrcaRouter)](https://www.orcarouter.ai/blog/intern-decision-0-8b-what-we-know)
- [CamemBERT 2.0 (arXiv 2411.08868)](https://arxiv.org/abs/2411.08868)
- [ModernCamemBERT (Hugging Face)](https://huggingface.co/almanach/moderncamembert-base)
- [EuroBERT (arXiv 2503.05500)](https://arxiv.org/abs/2503.05500)
- [SetFit (arXiv 2209.11055)](https://arxiv.org/abs/2209.11055)
- [GLiClass (GitHub)](https://github.com/Knowledgator/GLiClass)
- [Smart Turn v2 (Hugging Face)](https://huggingface.co/pipecat-ai/smart-turn-v2)
- [Smart Turn v2 : 13 nouvelles langues (blog Daily)](https://www.daily.co/blog/smart-turn-v2-faster-inference-and-13-new-languages-for-voice-ai/)
- [LiveKit turn detector (documentation)](https://docs.livekit.io/agents/logic/turns/turn-detector.md)
- [Llama Prompt Guard 2 22M (Hugging Face)](https://huggingface.co/meta-llama/Llama-Prompt-Guard-2-22M)
- [`ort`, ONNX Runtime pour Rust (docs.rs)](https://docs.rs/crate/ort)
- [`rust-bert` (docs.rs)](https://docs.rs/rust-bert)
