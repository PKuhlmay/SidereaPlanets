---
title: Alignpoints, Align et Meilleurs frames
group: Utiliser la fenêtre
order: 5
---
# Alignpoints, Align et Meilleurs frames

Étapes 2 à 4 : trouver la planète dans chaque frame, mesurer de combien chaque frame doit bouger et garder les plus nets. Cette page nomme les éléments des trois étapes ; leur fonctionnement est décrit dans [Aligner vos frames](align-your-frames) et [Qualité des frames et Meilleurs frames](frame-quality-and-limit).

## Les trois étapes

| Étape | Bouton | Ce qu’il fait | Ensuite |
|---|---|---|---|
| 2 Alignpoints | Placer les Alignpoints | Place des alignpoints sur le frame affiché | Align |
| 3 Align | Align | Aligne tous les frames dessus et évalue la netteté de chacun | Meilleurs frames |
| 4 Meilleurs frames | Garder les meilleurs frames | Garde les frames les plus nets | Stack |

Les étapes se suivent dans cet ordre : **Align** est possible après **Placer les Alignpoints**, **Garder les meilleurs frames** après Align. Chaque bouton lance son étape et l’étape suivante s’ouvre d’elle-même. Une étape terminée porte une coche ; cliquez dessus pour revoir son résultat. Après une exécution, le panneau montre le résultat en une ligne : *82 points* pour Alignpoints, *Évalués : 10 frames* pour Align, *8 frames gardés sur 10* pour Meilleurs frames. **Placer les Alignpoints**, **Align** et **Garder les meilleurs frames** restent disponibles une fois exécutés, même après Stack et Wavelets ; le panneau propose alors **Placer à nouveau les Alignpoints**, **Relancer Align** ou **Garder à nouveau les meilleurs frames**. Relancer l’un d’eux écarte ce qui a été construit sur l’ancien résultat : pour Placer les Alignpoints et Align, le choix des frames, le stack, l’image accentuée et l’ajustement de couleur ; pour Garder les meilleurs frames, le stack. Voir [Aligner vos frames](align-your-frames).

## Réglages dans le panneau d’étape

| Étape | Réglages que vous voyez d’abord | Sous Avancé |
|---|---|---|
| Alignpoints | Le curseur **Seuil** (*plus de points* à *moins de points*, ensuite *Seuil · 82 points* ou similaire), Distance min. entre points (px), Distance min. du bord de l’image (px), **Tracer une région** | Le groupe *Placement des points* : Mesure de luminosité avec Luminosité min. (0–255) et Luminosité max. (0–255), Nombre d’alignpoints, Garder les points dans le scan frame, et le groupe *Image de référence* avec **Charger…** et **Retirer** (voir [Darkframe, flatfield et image de référence](calibration)). Voir [Aligner vos frames](align-your-frames) |
| Align | Taille de boîte par point (px), Décalage max. du point (px) | *Mode d’alignement* avec **Sans alignement** et **Scan Frames**, et le reste des réglages d’alignement : Afficher l’alignement, Aligner par centre de gravité, Seuil de luminosité, Estimer la rotation |
| Meilleurs frames | Les quatre modes Au moins % de la meilleure qualité, Meilleur % des frames, Meilleurs frames par point et Nombre de meilleurs frames, chacun avec son champ, et le graphique de qualité. Voir [Qualité des frames et Meilleurs frames](frame-quality-and-limit) | Rien |

**Tracer une région**, **Scan Frames**, *Garder les points dans le scan frame*, *Aligner par centre de gravité* avec son *Seuil de luminosité* et *Estimer la rotation* sont expliqués dans [Aligner vos frames](align-your-frames). **Sans alignement** est grisé et marqué **Pas encore disponible**, tout comme *Afficher l’alignement*.

## Graphique de qualité

L’étape Meilleurs frames montre la qualité des frames sous forme de barres, une barre par frame, le frame le plus net à gauche et le plus flou à droite. Les frames gardés sont en orange, les écartés en gris. Une ligne en pointillés marque la limite : pour Au moins % de la meilleure qualité, une ligne horizontale à cette qualité, pour les autres modes une ligne verticale après le dernier frame qui reste. Avec plus de frames que de pixels, une barre représente plusieurs frames. Le graphique suit chaque modification de la valeur sur-le-champ.

## Cases à cocher du menu Afficher

Dans ces trois étapes, **Afficher ▾** en haut à droite de l’image contient : Afficher l’image entière · Afficher la région · Afficher les Alignpoints (activé) · Afficher les données d’alignement · Afficher la liste des frames · Afficher le graphique de qualité · Afficher le préfiltre. **Afficher la région** est verrouillé tant qu’aucune région n’est tracée. **Afficher l’image entière**, **Afficher les données d’alignement** et **Afficher le préfiltre** sont **Pas encore disponible** : ils figurent sous un titre de ce nom dans le menu et ne peuvent pas être choisis. Les autres sont décrits dans [La zone d’image](image-area).

## Barre des frames

En bas : l’état (*Chargé*, après Align *Aligné*), **Aller au frame**, les flèches pour le frame précédent et le suivant, un curseur sur tous les frames et la position, par exemple `Frame 5 sur 10`. Déplacer le curseur montre ce frame dans l’image. Les flèches sont verrouillées au premier et au dernier frame. Au clavier, les touches fléchées gauche et droite font la même chose, tant qu’aucun champ n’a le focus ; **⌘[** et **⌘]** (Windows et Linux : **Ctrl+[** et **Ctrl+]**) le font même dans un champ ; sur Mac, **⌥⌘←** et **⌥⌘→** (menu **Présentation ▸ Frame précédent** et **Frame suivant**) aussi. La barre des frames n’existe que dans Alignpoints, Align et Meilleurs frames. Dans l’étape Alignpoints, elle est masquée tant qu’une image de référence est chargée, car la zone d’image montre alors cette image et non un frame.

**Lecture** à côté des flèches montre les frames l’un après l’autre, comme un film ; pendant la lecture, le bouton devient **Pause**. **Durée (s)** fixe la durée d’un passage sur tous les frames : chaque frame reste affiché la durée divisée par le nombre de frames. Le champ commence par la durée réelle de l’enregistrement : pour un AVI le nombre de frames divisé par sa cadence, pour un fichier SER le temps entre son premier et son dernier frame, pour plusieurs vidéos les durées additionnées (les pauses entre elles ne comptent pas). Les images fixes n’ont pas de temps propre et commencent à 25 frames par seconde. Le menu de vitesse à côté du curseur lit 2×, 5× ou 10× plus vite que la durée (1× est la durée elle-même) ; il se change pendant la lecture et reste quand vous ouvrez un autre enregistrement. Vous pouvez modifier la durée pendant la lecture. La lecture commence au frame affiché et s’arrête au dernier frame ; Lecture sur le dernier frame repart du frame 1. **Pause** s’arrête sur le frame affiché, et Lecture continue à partir de là. Le curseur, les flèches, **Aller au frame**, un clic sur une autre étape ou l’ouverture d’un autre enregistrement arrêtent le film. La **barre d’espace** fait la même chose que Lecture et Pause, tant qu’aucun champ ni bouton n’a le focus. Aucun frame n’est jamais sauté : si les frames ne se chargent pas aussi vite que la durée le demande, le film va aussi vite qu’ils se chargent et dure plus longtemps que prévu.

## Liste des frames et graphique de qualité

**Afficher la liste des frames** liste chaque frame avec une case ; après Align, le meilleur frame vient en premier, avec sa qualité en pourcentage de celle du meilleur frame et, avec **Estimer la rotation**, l’angle du frame en degrés. **Tout cocher** et **Tout décocher** fonctionnent, **Vider la liste** est **Pas encore disponible**. **Aller au meilleur frame** dans la carte (et sous le graphique de qualité dans l’étape Meilleurs frames) montre le meilleur frame et ouvre l’étape Alignpoints, pour que vous puissiez aligner tous les frames dessus ; il est grisé tant qu’Align n’a pas tourné. Voir [Qualité des frames et Meilleurs frames](frame-quality-and-limit). **Afficher le graphique de qualité** trace Qualité et Différence par frame sous forme de deux courbes ; avant Align, il vous demande de lancer Align.

Un terme vous est inconnu ? Consultez le [Glossaire](glossary).
