---
title: Darkframe, flatfield et image de référence
group: Utiliser la fenêtre
order: 4.5
---
# Darkframe, flatfield et image de référence

Trois compléments facultatifs qui rendent le résultat plus propre. Aucun n’est nécessaire pour un premier stack. Un terme vous est inconnu ? Voir le [Glossaire](glossary).

## Darkframe et flatfield

Une caméra ajoute à chaque image un peu de choses qui n’ont rien à voir avec le ciel : des pixels chauds et un faible halo du capteur. Et le télescope n’éclaire pas l’image de façon uniforme : les coins sont plus sombres, et la poussière sur le capteur projette de petites ombres. Deux images auxiliaires corrigent cela :

- Un **darkframe** est une image prise avec l’objectif couvert, avec les mêmes réglages de caméra (exposition, gain, température) que l’enregistrement. Il ne montre que ce que la caméra ajoute.
- Un **flatfield** est une image d’une surface uniformément éclairée (un écran blanc ou un T-shirt devant le télescope), prise avec la même optique et la même mise au point. Il montre comment la lumière décroît et où se trouve la poussière.

Les deux se chargent dans l’étape **Ouvrir**, dans le groupe **Calibration**, une fois l’enregistrement ouvert. Cliquez sur **Charger…** dans la ligne du darkframe ou du flatfield et choisissez le fichier. Il peut s’agir de :

- une image (BMP, JPEG, TIFF, PNG ou FITS), ou
- une vidéo (AVI ou SER), ou plusieurs images sélectionnées ensemble. Siderea Planets fait alors la **moyenne** de tous leurs frames, qui est moins bruitée que n’importe quelle image isolée.

Le fichier doit avoir la taille et la disposition des couleurs de l’enregistrement (même largeur, même hauteur, et en couleur ou en gris comme l’enregistrement). Sinon il est refusé, et le message indique les deux tailles. **Remplacer…** charge un autre fichier, **Retirer** l’enlève de nouveau. Si vous ouvrez un autre enregistrement, un darkframe ou un flatfield est conservé s’il convient au nouvel enregistrement et abandonné sinon.

### Ce qu’on en fait

Chaque frame est corrigé au moment où il est lu, dans cet ordre :

1. Le darkframe est soustrait du frame, pixel par pixel. Un pixel ne peut pas devenir plus sombre que le noir.
2. Le frame est divisé par le flatfield. Auparavant, le flatfield est **normalisé** : chaque canal de couleur est divisé par sa propre moyenne, de sorte que la moyenne du flatfield devient 1. Le flatfield uniformise donc la lumière sans changer la luminosité globale. Diviser chaque couleur par sa propre moyenne supprime aussi la dominante de couleur de la lumière utilisée pour le flatfield. Là où le flatfield est très sombre (un pixel mort, moins d’un dixième de sa moyenne), il est traité comme un dixième, si bien qu’un frame n’y est jamais amplifié à l’excès.

Le résultat est limité à la plage du noir au blanc. Le darkframe n’est **pas** retiré du flatfield : si votre flatfield a besoin de son propre darkframe, soustrayez-le avant et chargez le flatfield terminé.

Les frames corrigés sont ce que vous voyez dans la zone d’image et ce qu’utilisent toutes les étapes suivantes : Placer les Alignpoints, Align, Garder les meilleurs frames, Stack et les deux vidéos **Enregistrer la vidéo alignée…** et **Enregistrer la vidéo moyennée…**. Votre fichier d’enregistrement n’est jamais modifié.

Charger, remplacer ou retirer un darkframe ou un flatfield modifie chaque frame ; Align, Garder les meilleurs frames, Stack et tout ce qui suit sont donc écartés et doivent être relancés. Les alignpoints restent.

## Image de référence

Normalement, le frame affiché quand vous cliquez sur **Placer les Alignpoints** sert de référence : les alignpoints sont placés dessus, et tous les autres frames sont alignés sur lui. Une **image de référence** remplace ce frame par une image que vous chargez. Usage typique : une image plus nette du même enregistrement, par exemple le stack d’une exécution précédente enregistré avec **Enregistrer l’image** dans l’étape Stack, pour que les frames soient alignés sur une image nette et non sur un frame bruité.

Chargez-la dans l’étape **Alignpoints**, sous **Avancé**, dans le groupe **Image de référence**. L’image de référence :

- doit être un seul fichier image (BMP, JPEG, TIFF, PNG ou FITS) avec exactement la largeur, la hauteur et la disposition des couleurs de l’enregistrement ;
- est utilisée telle quelle : un darkframe et un flatfield ne lui sont pas appliqués, parce que c’est une image terminée ;
- s’affiche dans la zone d’image dans l’étape Alignpoints (et dans l’étape Stack tant qu’il n’y a pas de stack) avec l’étiquette *Image de référence*, à la place d’un frame ; la barre des frames n’est pas affichée dans l’étape Alignpoints tant qu’elle est là ;
- est l’endroit où **Placer les Alignpoints** place les alignpoints, quel que soit le frame affiché ;
- est ce sur quoi **Align**, **Stack**, **Enregistrer la vidéo alignée…** et **Enregistrer la vidéo moyennée…** alignent tous les frames. Le stack se trouve là où est la planète dans l’image de référence, et **Égaliser la luminosité des frames** règle les frames sur la luminosité de l’image de référence ;
- avec **Dérotation des images** activée, est considérée comme prise au milieu de l’enregistrement, l’heure à laquelle tous les frames sont ramenés. La planète est mesurée sur elle.

Charger ou retirer une image de référence écarte les alignpoints et tout ce qui repose sur eux (Align, Garder les meilleurs frames, Stack et les étapes suivantes) : les points ont été placés sur l’ancienne référence. Placer les Alignpoints doit être relancé.

## Fichier de projet

Un projet mémorise les fichiers du darkframe, du flatfield et de l’image de référence (leurs chemins, pas les images). Quand vous ouvrez le projet, Siderea Planets les charge de nouveau ; un fichier qui a été déplacé ou supprimé est nommé dans la barre d’état et ignoré, et le reste du projet s’ouvre. Voir [Enregistrer et exporter](save-and-export).
