# Questions ouvertes & Hypothèses de recherche

Liste des questions de recherche à déléguer à **RLEM** via [`01-prompts/`](../01-prompts/_template-prompt.md).

## Backlog

| ID | Question / Hypothèse | Pilier | Priorité | Statut | Prompt associé | Conclusion |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `Q-001` | Quelles architectures permettent une interaction vocale/multimodale temps réel à très faible latence (incl. exécution spéculative pendant la parole et modularité STT/TTS) ? | 1. Interface & Multimodalité | Haute | En cours (`S-001`) | [`P-001`](../01-prompts/P-001-interface-multimodalite-temps-reel.md) | — |
| `Q-002` | Quelle architecture de mémoire long terme et de contexte continu pour un assistant personnel ? | 2. Mémoire & Contexte | Haute | En cours (`Memorilla`) | [`P-002`](../01-prompts/P-002-memoire-long-terme-contexte-continu.md) | — |
| `Q-003` | Comment concevoir un agent proactif et autonome fiable (détection d'anomalies, prise d'initiative encadrée, gestion des actions spéculatives) ? | 3. Proactivité & Autonomie | À définir | Prêt à envoyer | [`P-003`](../01-prompts/P-003-proactivite-autonomie-agentique.md) | — |
| `Q-004` | Comment assister efficacement la R&D, la simulation et la corrélation documentaire à grande échelle ? | 4. Ingénierie & R&D | À définir | Prêt à envoyer | [`P-004`](../01-prompts/P-004-ingenierie-rd-simulation-correlation.md) | — |
| `Q-005` | Quels protocoles et architectures pour orchestrer des équipements physiques / domotique (ex. Home Assistant) et de la télémétrie temps réel ? | 5. Orchestration & Domotique | À définir | Prêt à envoyer | [`P-005`](../01-prompts/P-005-orchestration-materielle-domotique-telemetrie.md) | — |
| `Q-006` | Quels mécanismes de sécurité, cloisonnement et détection d'anomalies réseau (watcher de trafic par IA spécialisée) pour un assistant ayant un accès admin multi-machines + Home Assistant ? | 6. Sécurité & Résilience | À définir | Prêt à envoyer | [`P-006`](../01-prompts/P-006-securite-cloisonnement-resilience.md) | — |
| `Q-007` | Orchestration : comment concevoir un pool d'événements alimenté par des sentinelles spécialisées (IA légères ou algorithmes locaux) pour réveiller l'agent principal à la demande, et dans quelles conditions cela surpasse-t-il le multi-LLM à la volée (réf. papier Google à vérifier) ? | 5. Orchestration & Domotique | Haute | À formuler | — | — |
| `Q-008` | Mémoire & Connecteurs : comment arbitrer entre RMS agent, Memorilla et RAG/graphe pour la rétention, et entre Composio vs connecteurs maison multi-comptes ? | 2. Mémoire & Vie numérique | Moyenne | À formuler | — | — |
| `Q-009` | Exécution rapide : dans quelle mesure le Code Mode (scripts complets type Pagent) et un agent web spécialisé réduisent-ils la latence et les tokens face au tool-calling/agent-browser classiques ? | 4. Ingénierie & Exécution | Haute | À formuler | — | — |
| `Q-010` | Résilience : quelles garanties scientifiques pour les snapshots 24h, l'auto-diagnostic et l'auto-réparation/auto-amélioration sur un système à droits admin (piste `S-002` SkillOpt-Sleep) ? | 6. Sécurité & Résilience | Moyenne | En cours (`S-002`) | — | — |
| `Q-011` | Architecture Core : quel protocole IPC/RPC et quel découpage *Daemons & Workers* (ports pluggables, contrôleurs interchangeables, instance mère, fédération & sync mémoire) en Rust ? *(Pôle Lucas & Chedli)* | 5. Architecture & Core | Haute | En cours ([`architecture-core-ports.md`](./architecture-core-ports.md), [`S-008`](../03-sources/S-008-deepseek-harness.md)) | — | — |
| `Q-012` | Gestes (*side track*) : quel état de l'art récent et quelles limites pour la reconnaissance de gestes simples temps réel ? *(Pôle Triomphe)* | 1. Manipulation — Gestes | Moyenne | À formuler | — | — |

## Légende des statuts

- **À formuler** : question identifiée, prompt RLEM pas encore rédigé
- **En cours** : prompt envoyé à RLEM, analyse en attente
- **Analysée** : recherche + sources vérifiées, conclusion rédigée
- **Tranchée** : décision actée dans `05-decisions/`
