---
title: La zone d’image
group: Utiliser la fenêtre
order: 4
---
# La zone d’image

L’image se trouve sur un fond sombre au milieu de la fenêtre. Elle montre le frame sur lequel vous êtes (étapes Alignpoints, Align, Meilleurs frames et, tant que le stack n’existe pas, Stack), l’image empilée (Stack, une fois le stack fait) et l’image accentuée (Wavelets et Enregistrer). En haut à gauche, une étiquette indique laquelle : *Frame 3 sur 10*, *Stack de 8 frames* ou *Stack accentué*. Tant qu’aucun enregistrement n’est ouvert, la zone affiche *Sélectionnez un enregistrement ou déposez une vidéo ou des images ici* ; quand il n’y a encore rien à montrer, elle affiche *Aucune image à afficher pour l’instant*.

## Menu Afficher

Sur Mac, les mêmes cases à cocher se trouvent dans la barre des menus sous **Présentation ▸ Afficher l’image**.

**Afficher ▾** en haut à droite de l’image contient les cases à cocher qui décident de ce qui s’affiche sur l’image. Lesquelles dépend de l’étape :

| Étapes | Cases à cocher |
|---|---|
| Alignpoints, Align, Meilleurs frames | Afficher l’image entière · Afficher la région · Afficher les Alignpoints (activé) · Afficher les données d’alignement · Afficher la liste des frames · Afficher le graphique de qualité · Afficher le préfiltre |
| Stack | Afficher l’image entière · Afficher les Alignpoints · Afficher le graphique du stack · Afficher la liste du stack |
| Wavelets, Enregistrer | Afficher l’image entière · Afficher les Alignpoints · Afficher la Preview Area |
| Ouvrir | Pas de menu |

**Afficher l’image entière**, **Afficher les données d’alignement**, **Afficher le préfiltre**, **Afficher le graphique du stack** et **Afficher la liste du stack** sont marqués **Pas encore disponible** : ils figurent sous un titre de ce nom à la fin du menu et ne peuvent pas être choisis. **Afficher la région** est verrouillé tant que vous n’avez pas tracé de région.

Dans l’étape Wavelets, **Ajuster ›** se trouve à gauche de **Afficher ▾**. Il masque et affiche le panneau Ajustements à droite ; l’image occupe alors la place libérée.

## Zoomer et déplacer

| Action | Comment |
|---|---|
| Zoomer | Molette de la souris, ou **−** et **+** dans la barre de zoom. La molette zoome autour du pointeur. Sur Mac : pincez sur le trackpad, ou maintenez **⌥** ou **⌘** en faisant défiler, pour zoomer autour des doigts ou du pointeur ; **⌘+** et **⌘-** dans le menu **Présentation** (Windows et Linux : **Ctrl+plus** et **Ctrl+moins**) zooment autour du milieu. Sur Mac, une molette de souris sans touche ne zoome pas |
| Déplacer | Faites glisser l’image. Sur Mac, le défilement à deux doigts la déplace aussi |
| Ajuster | **Ajuster** dans la barre de zoom montre l’image entière (**⌘0**, Windows et Linux **Ctrl+0**) |
| 100 % | Cliquez sur l’échelle dans la barre de zoom (**⌘1**, Windows et Linux **Ctrl+1**). Elle indique le zoom en pourcentage des pixels de l’image |
| Ajuster ou 100 % | Double-cliquez sur l’image (double tapotement à un doigt sur le trackpad) : depuis la vue ajustée, elle zoome à 100 % autour du pointeur ; depuis tout autre zoom, elle s’ajuste de nouveau. Pas pendant que vous tracez une région ou modifiez le rectangle de recadrage |

Le pointeur indique ce que fait un glissement : une main ouverte sur l’image (une main fermée pendant que vous la déplacez), un réticule pendant que vous tracez une région ou un rectangle de recadrage, et la flèche de redimensionnement du bord ou du coin sous le pointeur sur le rectangle de recadrage. Là où il n’y a pas d’image, le pointeur reste une flèche.

Un enregistrement s’ouvre ajusté et suit la taille de la fenêtre jusqu’à ce que vous zoomiez ou déplaciez l’image (un clic sur l’image sans glisser ne compte pas). À chaque changement d’étape, l’image est de nouveau ajustée, car l’espace autour d’elle change d’une étape à l’autre. Au-delà de 200 %, les pixels isolés sont affichés sous forme de carrés.

## Images retournées et pivotées

Avec **Retourner et pivoter** (panneau Ajustements), les étapes Wavelets et Enregistrer montrent l’image en miroir et pivotée comme elle sera enregistrée ; un angle libre agrandit le canevas, avec des coins noirs sauf si **Recadrer pour ajuster** est activé, et l’image s’ajuste de nouveau à la zone. Les repères liés au stack, les alignpoints et la Preview Area, ne sont pas dessinés sur une telle image. **Avant/Après** et **Vue comparée** montrent le stack retourné et pivoté de la même façon. **Redimensionner l’image** ne change pas l’image dans la zone, voir [Couleur et tonalité](color-and-tones).

## Avant et après

Dans les étapes Wavelets et Enregistrer, la barre de zoom a un interrupteur **Avant/Après**. En position *Avant*, la fenêtre montre le stack tel qu’il était avant l’accentuation ; revenez en arrière pour voir l’image accentuée. Les deux vues diffèrent dès que vous avez cliqué sur **Actualiser l’aperçu** ou **Tout appliquer**. Pour voir les deux à la fois, cliquez sur **Vue comparée** dans le panneau Ajustements : une séparation partage l’image en stack à gauche et résultat à droite, voir [Couleur et tonalité](color-and-tones). Un clic sur **Avant/Après** y met fin.

## Repères sur l’image

| Repère | Quand |
|---|---|
| Points rouges | Les alignpoints après Placer les Alignpoints, avec **Afficher les Alignpoints** dans le menu Afficher |
| Anneaux jaunes avec un trait vert | Les alignpoints après Garder les meilleurs frames, avec **Afficher les Alignpoints** (Stack, Wavelets, Enregistrer). Le trait montre le décalage du point, agrandi |
| Carré orange en pointillés | La Preview Area dans les étapes Wavelets et Enregistrer, avec **Afficher la Preview Area**. Sa taille vient de **Réglages ▸ Preview Area** |

Les repères se déplacent et zooment avec l’image.

## Cartes sur l’image

Liste des frames, Graphique de qualité et Alignpoints utilisés pour l’empilement sont de petites cartes dans le coin supérieur droit de l’image, sous le bouton **Afficher ▾**, l’une sous l’autre. Une carte est affichée tant que sa case est cochée dans le menu Afficher. La croix de la carte décoche la case. Les cartes ne peuvent pas être déplacées.

## Position

Dans les étapes Wavelets et Enregistrer, la barre d’état indique le pixel sous le pointeur, par exemple `X=200 Y=201 Stack=10`.
