# Les gestes dans Jarvis

Classement des gestes, état de l'art et faisabilité dans l'assistant · décembre 2026

> **En bref.** Dans Jarvis, la voix dit *quoi* faire ; le geste gère l'écran, les confirmations et les interruptions. Douze gestes couvrent les besoins, répartis en quatre types de complexité. Les meilleurs modèles trouvés obtiennent plus de 97 sur 100 sur des images de gestes statiques ou des clips déjà découpés, mais un modèle de référence tombe à 42 % quand il doit repérer les gestes dans une vidéo continue. Quatre gestes semblent faciles à implémenter avec une simple webcam et suffiraient pour un premier Jarvis ; leur fiabilité reste à mesurer.

**Hypothèse de travail.** Jarvis est un assistant vocal qui écoute, répond, affiche des informations à l'écran et gère mails, agenda, fichiers et applications. Sans affichage, la plupart des gestes de manipulation perdent leur utilité.

## 1. Le rôle des gestes dans Jarvis

La voix reste l'entrée principale. Le geste intervient là où la voix est mauvaise :

- **Le spatial** : déplacer, agrandir, choisir parmi des éléments affichés. La main le fait mieux que la parole.
- **La rapidité** : valider ou annuler en une fraction de seconde, sans phrase.
- **L'interruption** : couper Jarvis quand il parle, sans crier par-dessus.
- **Le silence** : en réunion, au téléphone, dans le bruit, quand on ne peut pas parler.

## 2. Classement des gestes par type de complexité

Le type dépend de ce que le système doit analyser : une image, un mouvement, une position suivie dans le temps ou deux mains.

| Type | Ce que le système doit analyser | Gestes de Jarvis | Difficulté principale |
|---|---|---|---|
| **Statique** | Une pose, lisible sur une seule image | Pouce levé / baissé, poing fermé, signe V, 1 à 3 doigts levés, main ouverte maintenue | Poses proches entre elles ; poses faites sans intention |
| **Dynamique** | Un mouvement bref, avec un début et une fin | Balayage haut / bas, balayage gauche / droite, lancer d'un coup sec | Repérer le début et la fin ; ignorer les gestes naturels |
| **Suivi continu** | Une position ou un angle, mesuré en permanence | Pincer-déplacer-relâcher, pointer + pincement, rotation du poignet | Précision et stabilité du suivi ; perte du pincement |
| **À deux mains** | Deux mains suivies en même temps | Écarter / rapprocher les deux mains | Mains qui se cachent ou se croisent |

## 3. État de l'art : les meilleurs résultats trouvés par type

Recherche non exhaustive. Les numéros renvoient aux [sources](#9-sources). **Les métriques ne se comparent pas d'une ligne à l'autre**, et aucun de ces chiffres ne prédit directement la réussite dans Jarvis.

| Type | Modèle | Jeu de données | Résultat publié | Limite pour Jarvis |
|---|---|---|---|---|
| **Statique**, classification | ResNet152 | HaGRIDv2 : 33 gestes, images RGB [[1]][s1] | **F1 : 98,6** | Moyenne sur toutes les classes, sans détail par geste |
| **Statique**, détection | YOLOv10x | HaGRIDv2 [[1]][s1] | **mAP : 89,4** | Même limite |
| **Dynamique**, clip découpé | RFEEN, 20 crops | Jester : 27 classes, vidéo RGB [[2]][s2] | **Exactitude : 97,06 %** | Le geste est déjà isolé ; classement publié en 2019 |
| **Dynamique**, clip découpé | DSTSA-GCN | SHREC'17 : 14 gestes, squelettes 3D [[3]][s3] | **Exactitude : 97,74 %** | Squelettes 3D, pas une simple webcam |
| **Dynamique**, clip découpé | ResNeXt-101, RGB + flux optique | IPN Hand : 13 gestes, vidéo RGB [[4]][s4] | **Exactitude : 86,32 %** | Référence de 2020, publiée avec le jeu de données |
| **Dynamique**, vidéo continue | ResNeXt-101, RGB + flux optique | IPN Hand [[4]][s4] | **Levenshtein : 42,47 %** | Cas le plus proche de l'usage réel ; référence de 2020 |
| **Suivi continu** | MediaPipe Hands + estimation de profondeur | Mesures avec une webcam 1080p [[5]][s5] | **Erreur médiane : 1,53 cm à 75 cm ; environ 4,7 cm à 2,75 m** | Mesure la position de la main, pas la réussite du pincement ni l'angle du poignet |
| **À deux mains** | — | — | **Aucun chiffre trouvé** | HaGRIDv2 [[1]][s1] propose des zooms, sans publier de mesure |

**Ce qu'il faut en retenir**

- **Reconnaître un geste isolé est bien maîtrisé ; le repérer dans un flux vidéo l'est beaucoup moins.** Sur IPN Hand, le même modèle obtient 86,32 % sur des clips découpés et 42,47 % en continu. Les deux métriques diffèrent, mais l'écart montre où est la difficulté.
- **L'absence de geste est le piège principal.** Sur IPN Hand, le détecteur utilisant seulement l'image RGB se trompe sur 85 % des images sans geste [[4]][s4].
- **Le pincement n'est pas acquis.** Sur le jeu DHG, le modèle e2eET confond « Grab » (saisir) et « Pinch » (pincer) [[6]][s6].
- **Il manque des données pour la rotation, le pincement et les gestes à deux mains.** Pour ces gestes, seuls nos propres tests donneront un chiffre utilisable.

## 4. Gestes de Jarvis et degré d'implémentation

**Facilité estimée** : à quel point le geste est simple à implémenter dans Jarvis, avec une webcam et MediaPipe, pour un prototype de recherche. Plus le pourcentage est élevé, plus c'est facile. **Ce sont des estimations, pas des taux de reconnaissance** : un geste à 85 % n'est pas reconnu 85 fois sur 100.

🟢 80 % et plus · 🟠 65 à 79 % · 🔴 moins de 65 %

| Action dans Jarvis | Geste | Type | Pourquoi un geste plutôt que la voix | Facilité estimée | Ce qu'il faut implémenter | Point bloquant |
|---|---|---|---|---|---|---|
| **Valider / refuser une action** | Pouce levé / baissé | Statique | Confirmation instantanée des actions sensibles (envoyer un mail, supprimer) | 🟢 85 % | Classifieur de poses + question affichée à l'écran + délai d'annulation | Confusion avec le poing ; n'écouter le geste que quand Jarvis pose une question. Une erreur peut envoyer un mail : prévoir une annulation |
| **Ranger / déplacer une fenêtre** | Pincer, déplacer, relâcher | Suivi continu | Placement précis à l'écran, impossible à décrire à la voix | 🟢 85 % | Détection du pincement + suivi de position + lien avec l'interface | Fenêtre qui « tombe » si le pincement se coupe ; confusion possible avec une main qui saisit [[6]][s6]. À tester en priorité |
| **Couper Jarvis quand il parle** | Poing fermé | Statique | Plus rapide et plus poli que parler par-dessus | 🟢 80 % | Classifieur de poses, actif seulement pendant que Jarvis parle | Doigts cachés par la paume ; doit réagir en moins de 300 ms |
| **Tout réinitialiser, revenir à l'accueil** | Signe V | Statique | Raccourci d'urgence quand l'écran est encombré | 🟢 80 % | Classifieur de poses + maintien 1 s | Confusion avec « 2 doigts » si le choix par doigts est aussi utilisé |
| **Choisir parmi 3 options proposées** | 1, 2 ou 3 doigts levés | Statique | Choisir sans relire l'option à voix haute | 🟠 75 % | Comptage des doigts + options numérotées à l'écran | Confusion entre 2 et 3 ; limiter à 3 options |
| **Faire défiler un document ou une liste** | Balayage haut / bas | Dynamique | Défiler sans répéter « descends » | 🟠 75 % | Suivi de trajectoire + seuil de vitesse + pause après le geste | Le retour de la main pris pour un balayage inverse |
| **Élément suivant / précédent** | Balayage gauche / droite | Dynamique | Parcourir photos, mails, slides en un geste | 🟠 75 % | Même chose sur l'axe horizontal | Gestes en parlant pris pour des balayages |
| **Réveiller Jarvis sans le nommer** | Main ouverte maintenue 1 s | Statique | Activation discrète ; évite qu'il s'active quand on parle de lui | 🟠 70 % | Classifieur + temps de maintien + filtre anti-faux déclenchements | Pose très fréquente au naturel ; combiner avec le regard vers l'écran ou un mot |
| **Désigner une fenêtre parmi plusieurs** | Pointer + pincement | Suivi continu | Montrer « celle-là » ; la voix ne sait pas désigner | 🟠 70 % | Projection du doigt sur l'écran + aimantation vers la fenêtre la plus proche | Imprécis à distance ; compenser par des fenêtres larges |
| **Zoomer sur une carte, un graphique** | Écarter / rapprocher les deux mains | À deux mains | Réglage continu, impossible à la voix | 🟠 65 % | Suivi des deux mains + distance entre elles | Mains qui se croisent ; fatigue des bras |
| **Régler le volume** | Rotation du poignet | Suivi continu | Réglage progressif et précis | 🟠 65 % | Calcul de l'angle de la main + lissage | Angle mal estimé de face ; un geste « molette » sur place est plus fiable |
| **Fermer une fenêtre, ignorer une notification** | Lancer d'un coup sec | Dynamique | Geste naturel pour « jeter » | 🔴 60 % | Détection d'un pic de vitesse ; caméra 60 images/s conseillée | La main devient floue et le suivi la perd |

## 5. Exemple de scénario

1. Tu lèves la main ouverte : Jarvis se réveille.
2. Tu dis : « Montre-moi mes mails non lus. »
3. Tu fais défiler la liste d'un balayage vers le bas.
4. Tu pointes un mail et tu pinces pour l'ouvrir.
5. Tu dis : « Réponds-lui que je suis d'accord pour jeudi. »
6. Jarvis lit le brouillon ; tu fermes le poing pour le couper.
7. Jarvis affiche « J'envoie ? » ; tu lèves le pouce pour confirmer.
8. D'un coup sec, tu jettes la fenêtre hors de l'écran. Ce geste vient en bloc 3 ; d'ici là, tu dis « ferme ça ».

La voix donne le sens, le geste gère l'écran et les confirmations.

## 6. Ordre de développement

| Bloc | Gestes | Facilité estimée | Rôle |
|---|---|---|---|
| **1. Le plus facile, à faire en premier** | Pouce levé / baissé, pincer-déplacer (à tester en priorité), poing pour couper Jarvis, signe V | 80–85 % | Suffit pour un premier Jarvis utilisable, si les tests montrent une reconnaissance assez fiable |
| **2. Faisable avec du travail** | Choix par doigts, balayages, réveil par main ouverte, pointage | 70–75 % | Demande surtout de soigner les faux déclenchements |
| **3. Pour plus tard** | Zoom à deux mains, volume par rotation, lancer | 60–65 % | « Plus » ; la voix peut les remplacer (« monte le son », « ferme ça ») |

## 7. L'astuce qui fait gagner le plus de fiabilité : le contexte

Jarvis sait ce qu'il est en train de faire. Il peut donc n'écouter que les gestes utiles à chaque instant :

- Pendant une question de Jarvis : seulement le pouce levé ou baissé.
- Pendant qu'il parle : seulement le poing pour le couper.
- Quand des options sont affichées : seulement les doigts.
- Au repos : seulement la main ouverte maintenue.
- Quand une fenêtre ou une liste est ouverte : pincer, pointer, balayer, et le signe V maintenu 1 s.

Moins de gestes possibles à la fois, c'est moins de confusions et moins de faux déclenchements. L'état de l'art va dans ce sens : la difficulté est surtout de distinguer un vrai geste d'un mouvement naturel (section 3). Le gain porte sur la fiabilité, pas sur la facilité d'implémentation de la section 4 : il reste à mesurer, en comparant Jarvis avec et sans ce filtrage.

## 8. Intérêt pour la recherche et évaluation

- **Question de recherche** : dans un assistant vocal, quand le geste est-il meilleur que la voix ?
- **Protocole** : faire la même tâche (confirmer, choisir une option, ranger une fenêtre) à la voix seule, au geste seul, puis aux deux.
- **Mesures** : temps, erreurs, faux déclenchements, fatigue (NASA-TLX), utilisabilité (SUS), préférence des utilisateurs.
- **Mesurer la fiabilité** : pour chaque geste, mesurer le taux de réussite et les confusions, en vidéo continue et avec des moments sans geste. Ajouter ensuite ces mesures à côté de la facilité estimée en section 4.

## 9. Sources

1. Nuzhdin et al., 2024. [*HaGRIDv2: 1M Images for Static and Dynamic Hand Gesture Recognition*][s1]. Table 2.
2. Materzynska et al., 2019. [*The Jester Dataset: A Large-Scale Video Dataset of Human Gestures*][s2], ICCV Workshops. Table 5.
3. Cui et al., 2025. [*DSTSA-GCN: Advancing Skeleton-Based Gesture Recognition with Semantic-Aware Spatio-Temporal Topology Modeling*][s3]. Table 7.
4. Benitez-Garcia et al., 2020. [*IPN Hand: A Video Dataset and Benchmark for Real-Time Continuous Hand Gesture Recognition*][s4]. Tables IV et IX, figure 8.
5. Reimer et al., 2023. [*Evaluation and improvement of HMD-based and RGB-based hand tracking solutions in VR*][s5], Frontiers in Virtual Reality.
6. Yusuf et al., 2024. [*Real-Time Hand Gesture Recognition: Integrating Skeleton-Based Data Fusion and Multi-Stream CNN*][s6] (e2eET). Figure 6.

## Annexe : description des gestes

Comment faire chaque geste, et comment le système le détecte à partir des 21 points de la main donnés par MediaPipe. Les flèches orange indiquent le mouvement ; le cercle orange, le point de contact du pincement.

| Illustration | Geste | Comment le faire | Comment le système le détecte |
|---|---|---|---|
| <img src="cartographie-gestes-images/pouce.png" width="180" alt="Pouce levé pour oui, pouce baissé pour non"> | **Pouce levé / baissé** | Poing fermé, pouce tendu vers le haut (oui) ou vers le bas (non). | Poing fermé + pouce tendu ; on compare la hauteur du bout du pouce à celle du poignet. |
| <img src="cartographie-gestes-images/pincer-deplacer.png" width="180" alt="Main qui pince et se déplace vers la droite"> | **Pincer, déplacer, relâcher** | On rapproche pouce et index jusqu'au contact, on déplace la main en gardant le pincement, puis on écarte les doigts. | Distance pouce-index divisée par la taille de la main sous un seuil ; le seuil de relâchement est plus large que celui de pincement (hystérésis). |
| <img src="cartographie-gestes-images/poing.png" width="180" alt="Poing fermé pour stop"> | **Poing fermé** | Tous les doigts repliés dans la paume. | Bouts des doigts proches de la paume ; le modèle doit deviner les doigts cachés. |
| <img src="cartographie-gestes-images/signe-v.png" width="180" alt="Index et majeur écartés en V"> | **Signe V** | Index et majeur tendus et écartés, autres doigts repliés. | Deux doigts tendus + écart suffisant entre eux, sinon c'est « 2 doigts ». |
| <img src="cartographie-gestes-images/doigts.png" width="180" alt="Un, deux puis trois doigts levés"> | **1, 2 ou 3 doigts levés** | On montre autant de doigts que le numéro de l'option. | Comptage des doigts tendus ; erreurs quand un doigt en cache un autre. |
| <img src="cartographie-gestes-images/balayage.png" width="180" alt="Main ouverte avec des flèches dans les quatre directions"> | **Balayage haut / bas, gauche / droite** | Mouvement rapide de la main dans une direction, comme pour tourner une page. | Trajectoire de la main sur environ 0,5 s : déplacement rapide et ample dans une direction. |
| <img src="cartographie-gestes-images/main-ouverte.png" width="180" alt="Main ouverte maintenue une seconde"> | **Main ouverte maintenue** | Main à plat, doigts tendus, paume vers l'écran, pendant 1 s. | Cinq doigts tendus, paume face à la caméra, pose stable pendant le temps de maintien. |
| <img src="cartographie-gestes-images/pointer.png" width="180" alt="Index pointé vers un élément à l'écran"> | **Pointer + pincement** | Index tendu vers l'élément, puis pincement pour le sélectionner. | Prolongement de la ligne de l'index jusqu'à l'écran ; sélection de l'élément le plus proche du point visé. |
| <img src="cartographie-gestes-images/deux-mains.png" width="180" alt="Deux mains qui pincent et s'écartent"> | **Écarter / rapprocher les deux mains** | Les deux mains pincent, puis s'écartent (zoom avant) ou se rapprochent (zoom arrière). | Distance entre les deux mains et sa variation pendant le double pincement. |
| <img src="cartographie-gestes-images/rotation.png" width="180" alt="Main qui tourne comme un bouton de volume"> | **Rotation du poignet** | On tourne la main comme un bouton de volume. | Angle de la ligne poignet → base du majeur, suivi dans le temps. |
| <img src="cartographie-gestes-images/lancer.png" width="180" alt="Main lancée rapidement vers la droite"> | **Lancer d'un coup sec** | Mouvement très rapide pour « jeter » une fenêtre hors de l'écran. | Pic de vitesse de la main au-dessus d'un seuil. |

[s1]: https://arxiv.org/pdf/2412.01508
[s2]: https://openaccess.thecvf.com/content_ICCVW_2019/html/HANDS/Materzynska_The_Jester_Dataset_A_Large-Scale_Video_Dataset_of_Human_Gestures_ICCVW_2019_paper.html
[s3]: https://arxiv.org/pdf/2501.12086
[s4]: https://arxiv.org/pdf/2005.02134
[s5]: https://repositum.tuwien.at/bitstream/20.500.12708/187704/5/Reimer-2023-Frontiers%20in%20Virtual%20Reality-vor.pdf.txt
[s6]: https://arxiv.org/pdf/2406.15003
