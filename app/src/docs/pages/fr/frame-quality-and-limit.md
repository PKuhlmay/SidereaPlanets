---
title: Qualité des frames et Meilleurs frames
group: Utiliser la fenêtre
order: 5.2
---
# Qualité des frames et Meilleurs frames

Tous les frames ne se valent pas. Après [Align](align-your-frames), chaque frame a une qualité, et l’étape **Meilleurs frames** ne garde que les meilleurs pour l’empilement. Son bouton est **Garder les meilleurs frames**. Un terme vous est inconnu ? Consultez le [Glossaire](glossary).

## Qualité

La qualité d’un frame indique sa netteté. Elle est mesurée à l’intérieur des boîtes autour des alignpoints, là où la planète a du détail : plus les contours et les marques y sont nets, plus la valeur est élevée. Elle est liée à la luminosité du frame, de sorte qu’un frame exposé plus longtemps ne gagne pas simplement parce qu’il est plus lumineux. L’image est très légèrement lissée avant la mesure, pour que le grain d’un enregistrement bruité ne compte pas comme du détail.

Seuls l’ordre et les rapports entre les frames comptent. La valeur n’est pas un pourcentage de quoi que ce soit, et on ne peut pas la comparer entre deux enregistrements.

Des frames de netteté presque égale changent facilement de place dans le classement.

## Liste des frames et graphique de qualité

Les deux se trouvent dans le menu **Afficher ▾** en haut à droite de l’image (étapes Alignpoints, Align et Meilleurs frames).

Cochez **Afficher la liste des frames** pour voir tous les frames, chacun avec une case. Après Align, le meilleur frame vient en premier, avec sa qualité en pourcentage de celle du meilleur frame. Décochez un frame pour l’exclure du stack. **Tout cocher** et **Tout décocher** changent tous les frames d’un coup.

Cochez **Afficher le graphique de qualité** pour voir **Qualité** et **Différence** sous forme de deux courbes sur tous les frames, dans l’ordre de l’enregistrement. Un creux de Qualité correspond à un moment flou. Une Différence élevée signifie que l’image a été déformée, pas seulement déplacée. Avant Align, la carte vous demande de lancer d’abord Align.

## Meilleurs frames

Choisissez dans l’étape *Meilleurs frames* ce qu’il faut garder, puis cliquez sur **Garder les meilleurs frames**. Au moins un frame reste toujours. Pendant l’exécution, la barre d’état indique par exemple *8 frames gardés sur 10*.

Sous les réglages, l’étape montre la qualité de tous les frames sous forme de barres, le frame le plus net à gauche et le plus flou à droite. Les frames gardés sont en orange, les écartés en gris, et une ligne en pointillés marque la limite : horizontale à la qualité choisie pour Au moins % de la meilleure qualité, verticale après le dernier frame gardé pour les autres modes. Le graphique suit chaque modification de la valeur sur-le-champ : vous voyez combien de frames restent avant de cliquer sur **Garder les meilleurs frames**.

| Mode | Ce qui reste | Champ |
|---|---|---|
| Au moins % de la meilleure qualité | Les frames dont la qualité atteint au moins cette part de celle du meilleur frame. Avec 80, un frame reste s’il atteint au moins 80 % de la netteté du meilleur | Valeur en pourcentage, 80 par défaut |
| Meilleur % des frames | Cette part de tous les frames, les plus nets, arrondie au supérieur. Avec 10 frames et 30 %, trois frames restent | Valeur en pourcentage |
| Meilleurs frames par point | Chaque alignpoint garde ses propres frames les plus nets, en ce nombre : ceux dans lesquels ce point est le plus net. Un frame reste si au moins un point le garde | Nombre de frames |
| Nombre de meilleurs frames | Ce nombre de frames, les plus nets | Nombre de frames, 200 par défaut |

Le nombre de frames ne se règle que dans les deux modes qui comptent des frames, **Meilleurs frames par point** et **Nombre de meilleurs frames**. Si le nombre dépasse celui des frames, tous les frames restent.

**Meilleurs frames par point** convient à une planète dont les parties sont nettes dans des frames différents : le côté gauche peut être le meilleur dans un frame et le côté droit dans un autre. Chaque point ne juge que sa propre boîte. L’étape Stack prend les frames qui restent pour l’image entière.

## Utiliser le meilleur frame comme référence

Placer les Alignpoints et Align utilisent comme référence pour tous les autres le frame affiché quand vous cliquez sur **Placer les Alignpoints**. Une référence nette donne de meilleurs points, et Align vient de vous dire quel frame est le plus net. Cliquez sur **Aller au meilleur frame** pour l’utiliser :

1. Lancez Align. **Aller au meilleur frame** est grisé jusque-là.
2. Cliquez sur **Aller au meilleur frame**, sous le graphique de qualité dans l’étape *Meilleurs frames* ou dans la carte Liste des frames. Le meilleur frame, le premier du classement, s’affiche dans l’image et dans la barre des frames, et l’étape *Alignpoints* s’ouvre.
3. Le panneau nomme le frame, par exemple *Meilleur frame : 295. Relancez Placer les Alignpoints et Align pour aligner tous les frames sur celui-ci.* Le numéro est celui qu’affiche la barre des frames.
4. Cliquez sur **Placer à nouveau les Alignpoints** puis sur **Relancer Align**, et relancez **Garder les meilleurs frames** et **Stack**.

Ce saut n’écarte rien : l’évaluation, le choix des frames et le stack restent tels quels jusqu’à ce que vous relanciez **Placer les Alignpoints**. Le nouvel alignement les remplace alors, voir [Aligner vos frames](align-your-frames). Si vous passez à un autre frame avant de cliquer sur **Placer les Alignpoints**, c’est ce frame qui devient la référence.

## Après Garder les meilleurs frames

La barre d’état indique combien de frames seront empilés et la qualité du plus faible, par exemple *8 frames seront empilés · le plus faible gardé : 72 %* (la qualité du plus faible frame qui reste, en pourcentage de celle du meilleur). L’étape *Stack* s’ouvre. Les alignpoints apparaissent maintenant sous forme d’anneaux jaunes. Le trait vert sur chaque anneau montre de combien ce point s’écarte de l’endroit où le mouvement de l’ensemble du frame le place, en moyenne sur les frames qui restent, agrandi quatre fois pour être visible. Un trait court signifie une image stable, un trait long une image déformée à cet endroit. Vous pouvez recliquer sur l’étape *Meilleurs frames*, changer le mode et cliquer sur **Garder à nouveau les meilleurs frames** ; cela écarte un stack existant. Vous pouvez aussi relancer **Placer les Alignpoints** ou **Align**, ce qui écarte aussi le choix des frames, voir [Aligner vos frames](align-your-frames).
