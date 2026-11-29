---
title: Aligner vos frames
group: Utiliser la fenêtre
order: 5.1
---
# Aligner vos frames

Une planète vacille d’un frame à l’autre : l’air la fait danser, la monture dérive. **Placer les Alignpoints** et **Align** déterminent de combien chaque frame s’est déplacé, et sa netteté. Un terme vous est inconnu ? Voir le [Glossaire](glossary). Les pages suivantes s’en servent pour choisir les meilleurs frames et les empiler.

## Pas à pas

1. [Sélectionner un enregistrement](select-a-recording). Le premier frame s’affiche dans la zone d’image et l’étape *Alignpoints* s’ouvre.
2. Allez sur un frame net qui montre bien la planète, avec **Aller au frame** ou le curseur en bas. Ce frame sert de référence à tous les autres. Après un premier Align, **Aller au meilleur frame** vous mène au plus net, voir [Qualité des frames et meilleurs frames](frame-quality-and-limit). À la place d’un frame, vous pouvez charger une **image de référence**, voir [Darkframe, flatfield et image de référence](calibration).
3. Cliquez sur **Placer les Alignpoints**. Des points rouges apparaissent sur la planète, et l’intitulé du curseur Seuil indique *Seuil · 82 points* ou un nombre voisin. L’étape *Align* s’ouvre.
4. Facultatif : rouvrez l’étape *Alignpoints* et déplacez le curseur **Seuil** vers *moins de points* pour garder moins de points, plus stables, ou vers *plus de points* pour en garder davantage. Plus de détails sous *Alignpoints* ci-dessous.
5. Facultatif : avant **Placer les Alignpoints**, cliquez sur **Tracer une région** dans l’étape *Alignpoints* et tracez un rectangle sur l’image, pour n’aligner que sur une zone. Les points se placent alors à l’intérieur du rectangle. Plus de détails sous *Région d’intérêt* ci-dessous.
6. Facultatif : sous **Avancé** dans l’étape *Align*, cliquez sur **Scan Frames** et tracez un rectangle autour de la planète, si une lune, une étoile brillante ou le bord du frame fausse la recherche. Voir *Scan Frames* ci-dessous. Activez **Estimer la rotation** si les frames tournent lentement pendant l’enregistrement, voir *Estimer la rotation* ci-dessous.
7. Cliquez sur **Align**. La barre d’état affiche *Alignement du frame : n* et la progression, le titre de la fenêtre aussi (`Siderea Planets · Align 40%`). **Annuler** arrête, **Pause** suspend et devient **Reprendre**.
8. Quand *Alignement terminé* apparaît, l’étape *Meilleurs frames* s’ouvre : [Qualité des frames et meilleurs frames](frame-quality-and-limit).

## Aligner à nouveau

**Placer les Alignpoints** et **Align** restent disponibles après leur exécution, y compris après Meilleurs frames, Stack et Wavelets. Servez-vous-en pour essayer d’autres points, une région d’intérêt ou une autre taille de boîte sans rouvrir l’enregistrement.

Cliquez sur l’étape *Alignpoints* ou *Align* dans la barre d’étapes ; le panneau propose alors **Placer à nouveau les Alignpoints** ou **Relancer Align**, avec la remarque *Une nouvelle exécution écarte les résultats des étapes suivantes.* Lancer l’un ou l’autre reprend l’alignement depuis le début. Tout ce qui reposait sur l’ancien alignement est écarté d’un coup, pour qu’aucune ancienne image ne reste à l’écran et qu’**Enregistrer l’image** ne puisse pas en écrire une :

- la qualité des frames et le choix des frames de Meilleurs frames (tous les frames sont de nouveau examinés),
- le stack et l’image accentuée,
- l’ajustement de couleur et de tonalité qui s’y appliquait,
- les étapes Meilleurs frames, Stack, Wavelets et Enregistrer se verrouillent de nouveau, et l’étape suivante à effectuer s’ouvre (après Placer les Alignpoints, c’est Align ; après Align, c’est Meilleurs frames).

Relancez ensuite Garder les meilleurs frames et Stack. Les valeurs de vos curseurs, les réglages Wavelets et l’image mémorisée restent tels quels. Si vous annulez **Align**, l’ancien alignement disparaît aussi : les points sont toujours placés, et Align doit être relancé.

## Alignpoints

Un alignpoint est un endroit du frame de référence que Siderea Planets recherche dans chaque autre frame. Un point est un petit carré (la *Taille de boîte par point*) ; le programme cherche le même motif autour de lui, jusqu’à *Décalage max. du point* de distance, et trouve la position à une fraction de pixel près. Beaucoup de points sur la planète montrent aussi comment l’air déforme l’image, et pas seulement la déplace.

Les points sont placés sur les parties lumineuses et riches en détails. Un bord rectiligne est un mauvais point, car le motif peut glisser le long du bord ; un coin ou une tache est un bon point.

| Réglage | Ce qu’il fait | Par défaut |
|---|---|---|
| Distance min. entre points (px) | Les points restent au moins à cette distance les uns des autres. Siderea Planets y ajoute *Décalage max. du point*, pour que les zones de recherche de deux points ne se chevauchent jamais : avec les valeurs par défaut, 35 pixels | 30 |
| Distance min. du bord de l’image (px) | Aucun point près du bord du frame (ou de la région) | 20 |
| Mesure de luminosité | Quel pixel décide si un endroit est assez lumineux : **Par défaut** (le centre), **Zone 3×3** (la moyenne de 3 × 3 pixels), **Valeur de pixel la plus basse** (le plus sombre d’entre eux) | Par défaut |
| Luminosité min. (0–255), Luminosité max. (0–255) | Seuls les endroits dont la luminosité se situe entre ces valeurs reçoivent un point. Le ciel noir et les zones brûlées restent libres | 30, 230 |
| Seuil | Écarte les points les plus faibles. Déplacez-le vers la gauche pour plus de points, vers la droite pour moins. Le curseur va de 0 jusqu’au nombre de points trouvés ; après Placer les Alignpoints, il se trouve à environ un dixième | environ 10 % |
| Nombre d’alignpoints | Combien de points sont utilisés. Affiché seulement, ne peut pas être saisi | |
| Taille de boîte par point (px) | Côté du carré autour de chaque point, en pixels | 30 |
| Décalage max. du point (px) | De combien un point peut se déplacer entre le frame de référence et un autre frame, en pixels | 5 |

Seuil, Distance min. entre points et Distance min. du bord de l’image se trouvent dans l’étape *Alignpoints* ; Mesure de luminosité, Luminosité min., Luminosité max. et Nombre d’alignpoints se trouvent sous **Avancé**, dans le groupe *Placement des points*. Taille de boîte par point et Décalage max. du point se trouvent dans l’étape *Align*.

Placer les Alignpoints lit ces réglages quand vous cliquez dessus, et Align relit *Taille de boîte par point* et *Décalage max. du point*. Si vous modifiez un réglage qui touche les points, cliquez sur **Placer à nouveau les Alignpoints** avant de cliquer sur **Align**.

> **Frames qui dérivent.** Un frame peut se trouver jusqu’à 64 pixels environ du frame de référence. Siderea Planets trouve d’abord cette dérive sur une image réduite du frame entier, et ne cherche les points qu’ensuite, dans la limite du *Décalage max. du point* autour de cette position. Les points n’ont donc besoin de bouger que de 5 pixels au plus, quelle que soit la dérive de l’image entière.

## Aligner par centre de gravité

Si la planète saute de plus de 64 pixels environ d’un frame à l’autre (mauvais seeing, monture qui suit mal), la recherche ci-dessus la perd. **Aligner par centre de gravité**, sous **Avancé** dans l’étape *Align*, trouve la dérive autrement : à partir du centre de la luminosité de la planète, comme le milieu d’une pièce brillante sur une table sombre. Cela fonctionne quelle que soit la distance parcourue par la planète, tant qu’elle reste entière dans le frame. Les points cherchent ensuite, comme avant, dans la limite du *Décalage max. du point* autour de ce centre.

1. Dans l’étape *Align*, ouvrez **Avancé** et activez **Aligner par centre de gravité**.
2. **Seuil de luminosité** (0–255, 20 pour commencer) : les pixels jusqu’à cette luminosité ne comptent pas, pour que le ciel noir et son bruit n’attirent pas le centre vers le milieu du frame. Augmentez-le si une lune ou un bord brillant entraîne la planète ; gardez-le sous le bord faible de la planète.
3. Cliquez sur **Align** (ou **Relancer Align**). Stack utilise le même réglage pour aligner les frames.

- À utiliser pour une planète entière sur un ciel sombre. Pour la Lune, ou le Soleil en gros plan où la surface remplit le frame, laissez désactivé : il n’y a pas de centre à suivre, et la recherche trouve la dérive grâce aux détails.
- Le centre est mesuré dans le frame entier, même lorsqu’une région est tracée : la région reste où elle est, alors que la planète peut en sortir.
- Si aucun pixel n’est plus lumineux que le seuil, Siderea Planets revient à la recherche sur l’image réduite.

## Région d’intérêt

Tout ce qui se trouve dans le frame n’est pas la planète : une lune au bord, une bordure sombre, des pixels chauds. **Tracer une région** vous permet de tracer un rectangle sur lequel repose l’alignement. Ce rectangle s’appelle une région d’intérêt.

1. Dans l’étape *Alignpoints*, cliquez sur **Tracer une région**. Le bouton reste enfoncé et le pointeur devient une croix.
2. Tracez un rectangle sur l’image, autour de la planète avec un peu d’air autour. Un tracé de quelques pixels seulement n’est pas pris pour une région.
3. Le rectangle reste dans l’image sous forme de ligne en tirets. **Afficher la région** dans le menu **Afficher ▾** l’affiche ou le masque. Tracez de nouveau pour le remplacer.
4. Pour revenir au frame entier, cliquez deux fois sur **Tracer une région** : une fois pour commencer à tracer, une fois de plus pour retirer la région.
5. Cliquez sur **Placer les Alignpoints** (ou **Placer à nouveau les Alignpoints**) dans l’étape *Alignpoints*.

- Placer les Alignpoints ne place des points qu’à l’intérieur du rectangle. *Distance min. du bord de l’image* se compte à partir des bords du rectangle.
- La dérive entre les frames n’est mesurée qu’à l’intérieur du rectangle, de sorte que ce qui se trouve à l’extérieur n’entraîne pas le résultat.
- La région ne peut être modifiée qu’avant **Align**. Si elle est plus petite que deux fois *Distance min. du bord de l’image*, il n’y a pas de place pour un point et Placer les Alignpoints le signale.

Sans rectangle, le frame entier compte.

## Scan Frames

Avant de chercher les alignpoints, Align détermine de combien le frame entier a dérivé. Pour cela, il compare le frame au frame de référence ; avec **Aligner par centre de gravité**, il utilise à la place le milieu de la luminosité. Une lune ou une étoile brillante à côté de la planète, qui ne se déplace pas avec elle, fausse cette recherche. **Scan Frames** limite la recherche à un rectangle, le *scan frame*.

1. Ouvrez l’étape *Align* (c’est l’étape après *Alignpoints*), puis **Avancé**. Sous *Mode d’alignement*, cliquez sur **Scan Frames**. Le bouton reste enfoncé et le pointeur devient une croix.
2. Tracez un rectangle sur l’image : autour de la planète, avec de la place pour qu’elle se promène, mais sans la lune ni l’étoile. Un tracé de quelques pixels seulement n’est pas pris en compte.
3. Le rectangle reste dans l’image sous forme de ligne en pointillés (la région d’intérêt est en tirets). Pour le retirer, cliquez de nouveau sur **Scan Frames** ; cliquez deux fois pour arrêter de tracer.
4. Cliquez sur **Align**. Stack utilise le même scan frame pour aligner les frames.

- Seule la recherche de la dérive du frame entier regarde à l’intérieur du scan frame. Les alignpoints peuvent se trouver n’importe où ; ils sont cherchés autour de la position que donne la dérive.
- Avec un scan frame, la *région d’intérêt* ne décide plus où la dérive est cherchée. La région décide toujours où **Placer les Alignpoints** place les points.
- Avec **Aligner par centre de gravité**, seuls les pixels à l’intérieur du scan frame comptent pour le centre.
- Le scan frame ne peut être modifié qu’avant **Align**, comme la région. Il n’est pas enregistré dans le fichier de projet.

**Garder les points dans le scan frame** se trouve dans l’étape *Alignpoints*, sous **Avancé**, dans le groupe *Placement des points*. Lorsqu’il est activé, seuls les alignpoints situés dans le scan frame restent utilisés ; les autres sont écartés, comme si le curseur **Seuil** les avait retirés. Cela prend effet aussitôt, tant que l’étape *Alignpoints* est la dernière exécutée : quand vous tracez ou retirez le scan frame, et quand vous cochez ou décochez la case. Après **Align**, les points sont figés. S’il ne reste aucun point à l’intérieur, la barre d’état le signale. Sans scan frame, la case ne change rien.

## Estimer la rotation

Sur certaines montures, l’image tourne lentement pendant un long enregistrement, parce que la monture ne suit pas la rotation du ciel. Les points éloignés du milieu se déplacent alors plus que le *Décalage max. du point*, alors que le milieu bouge à peine, et sont perdus. Avec **Estimer la rotation** (étape *Align*, **Avancé**), Align recherche cette rotation dans chaque frame et la suit.

1. Activez **Estimer la rotation**.
2. Cliquez sur **Align** (ou **Relancer Align**). Stack utilise le même réglage.

Ce qu’il fait pour chaque frame :

- Il calcule l’angle dont l’ensemble des points a tourné autour de son milieu, et le décalage en ce milieu.
- Il cherche de nouveau les points aux endroits que donne cet angle, de sorte que les points au bord de l’image sont retrouvés.
- Il mesure *Différence* et les traits verts après Garder les meilleurs frames par rapport à cette rotation : ils montrent la déformation de l’image, pas la rotation elle-même.
- Stack et **Enregistrer la vidéo alignée** font pivoter le frame en sens inverse de cet angle, en plus du décalage.

L’angle de chaque frame figure dans la **Liste des frames** (**Afficher la liste des frames**), en degrés, positif dans le sens horaire. Quand Align est terminé, la barre d’état indique la plage : *Alignement terminé · rotation de champ de -0,40° à 1,20°*. Si les angles restent sous 0,05°, elle indique *aucune rotation de champ trouvée* ; l’enregistrement n’a fait que se déplacer. Avec moins de trois points pour déterminer l’angle, un frame n’a pas d’angle.

- Il s’agit de la rotation de l’image entière, pas de la rotation propre de la planète ; pour celle-ci, voir *Dérotation des images* dans [L’étape Stack](step-stack).
- Chaque frame reçoit son propre angle ; ils ne sont pas lissés sur l’enregistrement.
- Convient à des rotations de quelques degrés au plus. Cela demande plus de temps par frame, jusqu’à environ trois fois plus.
- Laissez désactivé pour un enregistrement qui ne tourne pas ; les angles ne montrent alors que du bruit.

## Ce que vous donne Align

Pour chaque frame, Align mesure et affiche dans la Liste des frames et le Graphique de qualité (**Afficher la liste des frames** et **Afficher le graphique de qualité** dans le menu **Afficher ▾**) :

- **Qualité** : la netteté du frame, voir [Qualité des frames et meilleurs frames](frame-quality-and-limit).
- **Différence** : de combien les points bougent les uns par rapport aux autres, en pixels. Une valeur faible signifie que le frame a seulement été décalé ; une valeur élevée signifie que l’image a été déformée.
- **Rotation**, avec **Estimer la rotation** activé : l’angle dont le frame a tourné par rapport au frame de référence, en degrés, voir plus haut.

Derrière les deux se trouve le décalage du frame entier. C’est la valeur médiane de tous les points, de sorte que quelques points mal suivis n’ont pas d’importance.

Un point qui n’a pas pu être trouvé dans un frame (le motif a disparu, ou le frame est trop petit) est écarté pour ce frame. Les frames d’une taille différente de celle de la référence ne sont pas suivis du tout.
