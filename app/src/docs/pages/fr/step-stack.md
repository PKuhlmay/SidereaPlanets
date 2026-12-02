---
title: L’étape Stack
group: Utiliser la fenêtre
order: 6
---
# L’étape Stack

Étape 5 : additionner les meilleurs frames en une seule image plus nette. L’étape s’ouvre après **Garder les meilleurs frames**. Un terme vous est inconnu ? Consultez le [Glossaire](glossary).

## Bouton

| Bouton | Ce qu’il fait | État |
|---|---|---|
| Stack | Additionne les frames qui restent après Meilleurs frames. L’étape Wavelets s’ouvre ensuite | Fonctionne |
| Enregistrer l’image | Enregistre l’image empilée. Il apparaît sous le résultat quand vous rouvrez l’étape terminée (voir [Enregistrer et exporter](save-and-export)) | Fonctionne |

## Comment le stack est fait

1. Chaque frame coché dans la Liste des frames est ramené sur le frame de référence, celui sur lequel vous avez placé les alignpoints. Avec **Dérotation des images** activée, chaque frame est d’abord ramené en arrière de la rotation de la planète (voir plus bas).
2. Le décalage n’est pas le même partout. Une planète qui ondule dans la turbulence est déplacée un peu différemment dans chaque partie de l’image : Siderea Planets prend donc le mouvement des alignpoints les **plus proches** de chaque pixel et le fond. Cela redresse localement le frame avant son addition. Les mouvements des points ne sont suivis que dans la mesure où les points voisins s’accordent entre eux ; sur des frames mous et flous, où les points se dispersent, tout le frame se déplace d’une seule valeur à la place.
3. Les frames décalés sont moyennés. La luminosité reste celle des frames, elle n’est pas additionnée au-delà de la plage.

Seuls les alignpoints cochés dans la carte *Alignpoints utilisés pour l’empilement* sont utilisés (voir *Afficher les Alignpoints*).

La somme est conservée en virgule flottante, de sorte que même des milliers de frames 16 bits s’additionnent sans dépassement ni arrondi visible. Les frames sont lus et additionnés l’un après l’autre : une longue vidéo n’a donc pas besoin de tenir en mémoire.

Pendant que **Stack** tourne, la barre d’état montre la progression et le temps. **Annuler** l’arrête, **Pause** le suspend. Une fois terminé, la barre d’état indique par exemple *10 frames empilés · 1024×680*, la plage de valeurs du résultat s’affiche sous la forme *Plage de valeurs 0–255*, et l’étape Wavelets s’ouvre.

Au bord de l’image, certains frames n’arrivent pas jusque-là, parce qu’ils ont été décalés. Là, chaque pixel est la moyenne des frames qui le couvrent, la luminosité reste donc juste, seul le bruit est un peu plus élevé.

## Réglages dans le panneau d’étape

Vous voyez d’abord : Utiliser les points les plus proches et Corriger la géométrie. Tout le reste est sous **Avancé** : les autres options d’empilement et le groupe *Créer un AVI*.

| Réglage | Par défaut | État |
|---|---|---|
| Utiliser les points les plus proches | 3 | Fonctionne. Combien d’alignpoints voisins décident du décalage d’un pixel : plus, c’est une correction plus lisse ; moins, elle suit de plus près le mouvement local |
| Corriger la géométrie | activé | Fonctionne. Décale chaque partie de l’image selon son propre mouvement ; désactivé, tout le frame se déplace d’une seule valeur |
| Égaliser la luminosité des frames | désactivé | Fonctionne. Éclaircit ou assombrit chaque frame à la luminosité du frame de référence avant l’addition, utile quand des nuages passent |
| Étirer l’histogramme après l’empilement | désactivé | Fonctionne. Répartit le stack sur toute la plage une fois fait (voir plus bas) |
| Dérotation des images | désactivé | Fonctionne. Ramène chaque frame au milieu de l’enregistrement (voir *Dérotation des images* plus bas) |
| Ignorer les pixels du bord (px) | 0 | Fonctionne. Laisse cette bordure de chaque frame en dehors du stack |

Le stack a toujours la taille des frames.

### Étirer l’histogramme après l’empilement

Un stack de planète est aussi lumineux que ses frames : le ciel est sombre et la partie la plus claire de la planète reste souvent bien en dessous du blanc. Avec cette case à cocher, le stack est étiré juste après sa création : sa valeur la plus sombre devient noire, sa valeur la plus claire devient blanche, et tout ce qui est entre les deux est réparti régulièrement. Le même étirement sert pour le rouge, le vert et le bleu, de sorte que les couleurs gardent leur équilibre. Un stack sans étendue (une seule valeur de gris partout) reste tel quel, tout comme un stack qui va déjà du noir au blanc.

Le stack étiré est l’image que l’étape Wavelets accentue et que l’étape Stack enregistre. C’est un moyen rapide de voir les détails faibles ; vous pouvez aussi régler vous-même les points noir et blanc plus tard avec **Histogram** dans l’étape Wavelets, voir [Couleur et tonalité](color-and-tones). La case est enregistrée dans le fichier de projet.

## Dérotation des images

Une planète tourne pendant que vous l’enregistrez : Jupiter fait un tour en environ 9 h 56 min, soit 36° par heure, Saturne un tour en 10 h 34 min, Mars un tour en 24 h 37 min. En quelques minutes, les détails vers le bord du disque se déplacent de plusieurs pixels et s’estompent dans le stack, et les alignpoints ne peuvent suivre que les petits décalages de l’ensemble du frame. **Dérotation des images** ramène chaque frame à un seul instant, le milieu de l’enregistrement, avant son empilement. Les détails au bord du disque restent alors nets. Vous n’avez besoin d’aucune donnée du télescope.

C’est utile pour les enregistrements qui durent plus d’une minute ou deux. Quand la planète tourne de moins de 1° dans les frames que vous gardez, le panneau indique *Trop court pour compter*, et le résultat ne change presque pas.

La case reste comme vous l’avez réglée quand vous ouvrez un autre enregistrement ; la planète et l’heure de début sont de nouveau proposées pour le nouveau fichier.

Réglages, affichés sous la case quand elle est cochée :

| Réglage | Ce que c’est |
|---|---|
| Planète | Jupiter, Saturne ou Mars. Siderea Planets propose la planète quand son nom figure dans le nom du fichier. Elle décide de la vitesse de rotation de la planète et de son aplatissement |
| Heure de début | Le moment où le premier frame a été pris. Remplissez chaque élément du champ, la date et l’heure ; la valeur compte une fois complète. Si elle manque, Stack s’arrête et vous dit de la saisir ici. Elle n’est demandée que quand le fichier n’a pas d’heure pour chaque frame (la plupart des vidéos AVI ; les fichiers SER de la plupart des programmes de capture ont les heures et le champ n’apparaît pas). Le champ montre l’heure de votre ordinateur ; en dessous, vous voyez la même heure en UTC. La proposition est l’heure de dernière modification du fichier moins la durée de l’enregistrement, et la ligne le dit : vérifiez-la. Seuls la date et l’heure à quelques minutes près comptent, car elles décident de l’inclinaison de l’axe de la planète vers la Terre. Avec plusieurs vidéos, c’est le début de la première ; les pauses entre elles comptent d’elles-mêmes, voir [Sélectionner un enregistrement](select-a-recording). |
| Angle de la caméra (°) | 0 quand le nord céleste est en haut dans votre image (l’est est alors à gauche). Si vous avez tourné la caméra, saisissez de combien, en degrés dans le sens antihoraire à l’écran |
| Image en miroir | Activé quand votre image est inversée comme dans un miroir, comme le produit un miroir unique sur le trajet optique : l’est est à droite quand le nord est en haut. De mauvais réglages font tourner la planète dans le mauvais sens et dégradent le stack, vérifiez donc le contour (ci-dessous) |

Sous les réglages, une ligne indique *Durée 3 min 12 s · rotation 5,8°* : le temps entre le premier et le dernier frame gardé et de combien la planète tourne pendant ce temps.

Dans l’étape Stack, l’image montre le frame de référence avec un contour orange : la planète telle que Siderea Planets l’a mesurée, un contour en pointillés pour le bord extérieur des anneaux de Saturne, et un **N** là où pointe le pôle nord de la planète. Si le contour ne se place pas sur la planète, ou si **N** pointe dans le mauvais sens, corrigez la planète, l’angle de la caméra ou le réglage du miroir.

Comment cela fonctionne : la planète est mesurée dans le frame de référence (son centre et son rayon, à partir du bord du disque ; un Mars qui n’est pas plein ou les anneaux de Saturne n’ont pas d’importance). L’inclinaison et la direction de son axe dans le ciel sont calculées à partir de la date et de l’heure, à environ un degré près. Chaque pixel du disque est ramené à la surface de la sphère aplatie, tourné de la rotation entre l’heure du frame et le milieu de l’enregistrement, et lu dans le frame à cet endroit. Les pixels hors du disque restent tels quels. Les anneaux de Saturne ne changent pas quand la planète tourne : là où ils passent devant le globe, rien n’est déplacé.

Bon à savoir :

- Le premier et le dernier frame d’un long enregistrement sont les plus tournés. Un détail qui vient d’apparaître au bord du disque n’a rien à lire dans le frame : les pixels du bord restent tels quels.
- Les nuages qui dérivent par rapport à la surface (le vent) et les ombres des anneaux ne sont pas pris en compte.
- La planète mesurée doit se trouver entièrement dans l’image du frame de référence. Utilisez le frame le plus net comme référence (*Aller au meilleur frame*).
- **Enregistrer la vidéo alignée…** et **Enregistrer la vidéo moyennée…** ne font pas de dérotation.
- Les réglages sont enregistrés dans le fichier de projet, dans une section à part.

## Cases à cocher du menu Afficher

Dans cette étape, **Afficher ▾** en haut à droite de l’image contient : Afficher l’image entière · Afficher les Alignpoints (montre la carte *Alignpoints utilisés pour l’empilement* avec une case à cocher par point) · Afficher le graphique du stack · Afficher la liste du stack. Afficher l’image entière, Afficher le graphique du stack et Afficher la liste du stack sont marqués **Pas encore disponible** : ils figurent sous un titre de ce nom dans le menu et ne peuvent pas être choisis.

## Créer un AVI

Sous **Avancé** dans l’étape Stack. Il enregistre les frames alignés sous forme de vidéo, par exemple pour des animations ou d’autres logiciels. La vidéo est toujours écrite non compressée, à la taille du frame de référence.

| Réglage | Par défaut |
|---|---|
| Cadence (fps) | 25 |
| Trier par qualité (vidéo alignée) | désactivé |
| Moyenne de … frames (vidéo moyennée) | 5 |

**Enregistrer la vidéo alignée…** écrit les frames qui restent après Meilleurs frames sous forme de vidéo, **Enregistrer la vidéo moyennée…** une moyenne glissante sur plusieurs d’entre eux. Les deux sont décrites sur la page [Enregistrer et exporter](save-and-export). Elles demandent que l’étape Align soit terminée.
