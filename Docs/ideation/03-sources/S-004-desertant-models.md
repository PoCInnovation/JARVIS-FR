# Fiche Source — [S-004] Desert Ant Labs — Catalogue de petits modèles spécialisés on-device

- **URL** : https://desertant.com/models/
- **Vérifié le** : 2026-11-30 (inspection directe de la page)
- **Question liée** : `Q-007` ([questions-ouvertes.md](../00-cadrage/questions-ouvertes.md))

---

## 1. Contenu de la ressource

Catalogue de **petits modèles spécialisés *on-device*** conçus pour tourner localement, **un modèle par tâche** (audio, vision, texte) :
- **Audio** : `Align` (timestamps par mot), `Clear` (amélioration vocale), `Ear` (détection de langue parlée).
- **Vision / Vidéo** : `Clips` (sélection de moments forts vidéo), `Eye` (classification/ranking d'images), `Face` (reconnaissance de visages *on-device*).
- **Texte** : `Emo`, `Gist` (topic tagging), `Redact` (anonymisation/rédaction).

## 2. Apport pour Jarvis

- Illustre et alimente directement l'architecture **sentinelles spécialisées locales + pool d'événements (`F-17`)** et l'identification par webcam (`F-01`), en particulier sur les briques *on-device* privées (`Face`, `Ear`, `Clear`, `Redact`).
- À vérifier lors de la sélection : licences, formats de distribution et performances réelles sur notre hardware cible.
