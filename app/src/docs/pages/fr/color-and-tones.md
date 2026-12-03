---
title: Couleur et tonalité
group: Traitement
order: 41
---
# Couleur et tonalité

Après l’empilement, l’étape Wavelets propose une série d’outils pour corriger la couleur et la luminosité du résultat. Ils se trouvent dans le panneau **Ajustements** à droite (affichez-le ou masquez-le avec **Ajuster ›** en haut de la zone d’image) : chaque bouton ouvre une petite carte au-dessus de l’image, et l’image suit chaque modification aussitôt. Un terme vous est inconnu ? Voir le [Glossaire](glossary).

| Outil | Ce qu’il fait |
|---|---|
| RGB Align | Décale les canaux rouge, vert et bleu les uns par rapport aux autres |
| Mixage des couleurs | Compose chaque canal de couleur à partir d’un mélange de rouge, de vert et de bleu |
| RGB Balance | Renforce ou affaiblit un canal, aussi automatiquement |
| Histogram | Règle le point noir et le point blanc et étire ainsi la plage de luminosité de l’image |
| Gamma | Éclaircit ou assombrit les tons moyens |
| Contraste/Luminosité | Répartit les tons et les décale vers le haut ou vers le bas |
| Débruitage/Anti-ringing | Lisse le bruit et atténue l’anneau sombre le long des contours lumineux |
| Masque | Limite l’accentuation à la planète, pour que le ciel reste tel qu’il est dans le stack |
| Mémoriser, Restaurer, Différence | Conservent une image et la comparent à celle sur laquelle vous travaillez |
| Vue comparée | Montre le stack et le résultat côte à côte dans une même image, avec un séparateur que vous faites glisser |
| Retourner et pivoter | Retourne l’image en miroir, la fait pivoter de 90° ou d’un angle quelconque |
| Redimensionner l’image | Agrandit ou réduit l’image enregistrée, selon un pourcentage ou une taille en pixels |

**Recadrer** ouvre un outil à part, voir [Recadrer avant d’enregistrer](save-and-export). Les quatre autres boutons **Ajustements** (Vue agrandie, Vue taille du stack, Filtre Wavelet et Afficher le graphique en courbe) sont grisés et ne peuvent pas être activés : **Pas encore disponible**.

## Fonctionnement des cartes

- Un bouton **Ajustements** reste enfoncé tant que sa carte est ouverte. Cliquez de nouveau dessus, ou sur la croix de la carte, pour fermer la carte.
- Fermer une carte conserve ses valeurs. **Réinitialiser** dans la carte remet les valeurs de façon que l’image ne soit pas modifiée.
- Toutes les valeurs s’appliquent à l’image empilée (ou accentuée) dans cet ordre : Anti-ringing, Débruitage, Masque, RGB Align, Mixage des couleurs, RGB Balance, Histogram, Gamma, Contraste/Luminosité. **Avant** montre l’image sans aucune d’elles. Retourner et pivoter, Recadrer et Redimensionner l’image viennent après, dans cet ordre, et seulement quand un fichier est écrit (Retourner et pivoter agit aussi sur l’image à l’écran).
- Les valeurs modifient ce que montre la fenêtre, et **Enregistrer l’image** dans l’étape Enregistrer écrit l’image avec elles. **Tout appliquer** ne les inclut pas : l’image accentuée reste telle quelle et les cartes s’appliquent par-dessus.
- RGB Align et RGB Balance exigent une image en couleur. Avec un enregistrement en niveaux de gris, elles sont grisées. Le Mixage des couleurs fonctionne aussi sur des images en niveaux de gris, voir plus bas.
- Les cartes agissent sur l’image empilée, ou sur l’image accentuée dès qu’il y en a une. Cliquer sur **Actualiser l’aperçu** ou **Tout appliquer** place une nouvelle image accentuée dans la fenêtre ; les cartes s’appliquent alors à cette image.

## Débruitage/Anti-ringing

L’accentuation par Wavelets fait ressortir les détails, mais elle renforce aussi le bruit et peut laisser un anneau sombre dans le ciel, le long du bord lumineux d’une planète. Cette carte nettoie les deux. Elle a besoin d’un stack, car elle compare l’image accentuée au stack dont elle est issue.

- **Débruitage (%)** supprime le bruit tout en gardant les contours et les structures faibles comme les bandes nuageuses. L’intensité est mesurée par rapport au bruit réel de votre image sur la planète, si bien que le même pourcentage agit de façon comparable avec un bruit fort ou faible et sur de grandes comme de petites planètes (une planète minuscule, sous environ 0,1 % de l’image, est jugée d’après l’image entière). Il atteint aussi les taches de bruit de quelques pixels, ces zones granuleuses qui apparaissent quand les couches 2 et 3 des Wavelets sont relevées, et pas seulement le grain d’un seul pixel. 0 désactive et laisse l’image exactement telle qu’elle était ; 100 supprime tout ce qui ressemble à du bruit, ce qui peut rendre les détails fins lisses. Commencez vers 40, essayez 30 à 60 et regardez la planète à 100 % de zoom ; baissez la valeur si les marques fines commencent à paraître lisses. Le bruit qui reste après un fort relèvement des couches 1 à 3 se traite le mieux ici ; pour le grain le plus fin, voyez aussi le champ Débruitage de la couche 1 dans les couches de Wavelets.
- **Anti-ringing (%)** cherche les pixels que l’accentuation a rendus plus sombres que tout ce que le stack non accentué avait à proximité, et les relève vers ce niveau. Il n’agit que près des contours marqués, de sorte que les détails de la planète, comme les bandes, restent aussi nets que vous les avez réglés. 100 ramène l’anneau entièrement au niveau du stack ; 0 désactive.
- **Rayon (px)** (1 à 10, 4 par défaut) est la distance à partir d’un contour sur laquelle l’anneau est recherché. Prenez à peu près la largeur de l’anneau que vous voyez.
- **Réinitialiser** remet tout sur désactivé.

L’anti-ringing ne fait que relever des pixels et n’en assombrit jamais. Si l’anneau est toujours là, augmentez d’abord le rayon, puis l’intensité.

## Masque

Un masque indique à l’accentuation où elle peut agir. Avec le masque activé, l’image n’est accentuée que là où le stack non accentué est plus clair que le **Seuil** ; partout ailleurs, en général dans le ciel, vous voyez le stack tel qu’il était. Cela garde le bruit du ciel hors du résultat.

1. Cliquez sur **Afficher le masque**. La partie qui sera accentuée est teintée en bleu sur l’image. Cela ne change que ce que vous voyez dans la fenêtre, pas l’image.
2. Déplacez **Seuil** (0 est noir, 255 est blanc) jusqu’à ce que le bleu recouvre la planète et non le ciel.
3. **Adoucissement (px)** adoucit le bord du masque sur quelques pixels, pour qu’aucune marche ne soit visible entre la partie accentuée et la partie non accentuée. 0 donne un bord net.
4. Activez **Utiliser le masque**. Désactivez **Afficher le masque** pour voir le résultat.
5. **Inverser** accentue la partie sombre au lieu de la partie claire. **Réinitialiser** remet la carte sur désactivé.

Tant que **Afficher le masque** est activé, la zone d’image montre le masque à la place de l’image. **Avant** montre toujours le stack.

## RGB Align

L’air agit comme un prisme faible : bas sur l’horizon, l’image rouge et l’image bleue d’une planète ne sont pas au même endroit, ce qui donne un bord rouge d’un côté et un bord bleu de l’autre. RGB Align remet les canaux les uns sur les autres.

1. Cliquez sur **Auto**. Siderea Planets cherche le décalage du rouge et du bleu qui place leurs contours sur ceux du vert, et remplit les champs. **Décalage max. (px)** (5 par défaut) est la distance sur laquelle il cherche.
2. Vérifiez le limbe de la planète. S’il reste une frange, modifiez à la main les champs **X (px)** et **Y (px)** d’un canal, par pas de 0,1 pixel.
3. **Réinitialiser** remet tous les canaux en place.

Un **X (px)** positif décale un canal vers la droite, un **Y (px)** positif le décale vers le bas. Les flèches à droite d’un champ, ou les touches haut et bas quand le champ est sélectionné, modifient la valeur de 0,1 pixel ; vous pouvez aussi saisir une valeur, de −20 à 20. Le décalage peut avoir des décimales : le canal est alors déplacé avec une interpolation douce qui conserve ses détails fins. L’image garde sa taille, et au bord le dernier pixel est répété. Les décalages sont enregistrés dans le fichier de projet.

Auto compare les contours des canaux, pas leur luminosité ; il fonctionne donc aussi quand la planète est bien plus sombre en bleu qu’en rouge. Il lui faut une planète ou une autre structure avec des contours : sur une image uniforme, il n’y a rien à trouver et les valeurs restent à 0. Si le meilleur décalage se trouve tout au bout de **Décalage max. (px)**, augmentez cette valeur et cliquez de nouveau sur **Auto**.

## Mixage des couleurs

Chaque couleur du résultat est composée à partir des couleurs de l’image. La carte comporte une grille de 3 × 3 : pour chacune des trois sorties (**Sortie Rouge**, **Sortie Vert**, **Sortie Bleu**), il y a un curseur et un champ par canal d’entrée (**Rouge**, **Vert**, **Bleu**), en pourcentage de −200 à 200. La sortie est la somme des trois entrées, chacune multipliée par son pourcentage.

- Les valeurs de départ sont 100 sur la diagonale (rouge dans la sortie rouge, vert dans la sortie verte, bleu dans la sortie bleue) et 0 partout ailleurs. L’image reste alors telle quelle.
- **Préréglage** règle les neuf valeurs d’un coup : *Neutre* (les valeurs de départ), *Échanger rouge et bleu*, *Gris de luminance* (les trois sorties montrent la luminosité de l’image en couleur) et *Rouge vers tous les canaux* (pour des données prises à travers un seul filtre, par exemple un filtre passe-infrarouge).
- **Préserver la luminosité** met chaque pixel à l’échelle après le mixage pour qu’il garde la luminosité qu’il avait avant. Sans elle, un mélange dont la somme dépasse 100 % éclaircit l’image et un mélange dont la somme est inférieure à 100 % l’assombrit. Un pixel qui se mélange en noir devient gris à son ancienne luminosité.
- Le mixage ne peut qu’ajouter ou retirer de la lumière : un résultat inférieur à 0 devient 0, et un résultat au-dessus du blanc est coupé. Avec **Préserver la luminosité** activé, un pixel très lumineux qui est coupé peut changer un peu de couleur.
- **Réinitialiser** remet les valeurs de départ.

Usages typiques : une dominante de couleur identique dans tous les canaux (réduisez la part du canal trop fort dans les autres sorties), des données d’une caméra monochrome ou d’un filtre passe-infrarouge où un seul canal porte l’image (*Rouge vers tous les canaux*, puis donnez à chaque sortie sa propre part pour une teinte en fausses couleurs), ou un essai rapide d’un autre rendu des couleurs. Sur un enregistrement en niveaux de gris, les trois entrées sont égales ; chaque sortie reçoit donc simplement son propre pourcentage total, ce qui teinte l’image.

## Retourner et pivoter

Les planètes sont en général enregistrées avec le nord en haut, ou dans l’orientation d’une carte ou d’une autre image de la même planète. Cette carte retourne l’image en miroir et la fait pivoter, et l’image montre aussitôt le résultat, vous voyez donc ce qui sera enregistré.

- **Retourner** a deux commutateurs : **Horizontal** inverse l’image de gauche à droite, **Vertical** de haut en bas. Un commutateur reste enfoncé tant que l’image est en miroir ; cliquez de nouveau dessus pour l’annuler. Les deux agissent sur ce que vous voyez, même après avoir fait pivoter l’image.
- **Pivoter** propose **Gauche 90°**, **Droite 90°** et **180°**. Chaque clic fait pivoter l’image de cette valeur.
- **Angle (°)** fait pivoter l’image d’un angle quelconque de −180° à 180° par pas de 0,1°. Un angle positif tourne dans le sens horaire, un angle négatif dans le sens antihoraire. Les boutons ci-dessus modifient ce champ : Droite 90° ajoute 90°. Les rotations de 0°, 90°, 180° et 270° ne font que déplacer des pixels et ne perdent rien ; tout autre angle crée de nouveaux pixels entre les anciens.
- **Interpolation** est la manière dont ces nouveaux pixels sont calculés. **Bicubique** (la valeur de départ) conserve le plus de détails ; **Bilinéaire** est plus lisse et ne peut pas ajouter un faible halo le long d’un contour lumineux.
- Une image pivotée d’un angle libre reçoit une zone de travail plus grande, pour que rien ne soit coupé, et les coins sont noirs. **Recadrer pour ajuster** découpe l’image selon le plus grand rectangle de même forme sans coins noirs ; il est sans effet pour les rotations de 90°, 180° ou 270°.
- **Image** indique la taille de l’image après le retournement et la rotation. **Réinitialiser** remet la carte sur ni retournement, ni rotation.

L’image pivotée est celle de la zone d’image, dans les étapes Wavelets et Enregistrer, ainsi que le côté gauche de **Vue comparée**. Les repères qui appartiennent au stack (alignpoints et Preview Area) ne sont pas dessinés sur une image retournée ou pivotée. **Mémoriser**, **Restaurer** et **Différence** agissent sur l’image telle qu’elle est avant le retournement et la rotation.

Retourner et pivoter s’applique en dernier : après toutes les autres cartes, mais avant le recadrage. Le rectangle de recadrage se règle donc sur l’image telle que vous la voyez. Si vous retournez ou faites pivoter l’image après avoir cliqué sur **Terminé** dans l’outil de recadrage, le rectangle est supprimé (la barre d’état l’indique). Tant que l’outil de recadrage est ouvert, la carte ne peut pas être modifiée et indique *Terminez ou annulez d’abord le recadrage.* Ne modifier que l’**Interpolation** conserve le recadrage. Les valeurs restent pour un nouveau stack et sont enregistrées dans le fichier de projet.

## Redimensionner l’image

**Redimensionner l’image** modifie la taille de l’image qu’écrit **Enregistrer l’image**. Cela ne change pas ce que montre la fenêtre : la zone d’image garde la taille du stack (pivotée et recadrée si vous l’avez fait), et la carte indique le résultat.

- **Pourcentage** met les deux côtés à l’échelle de la même part, de 10 % à 400 %. 100 % ne change rien.
- **Pixels** met à l’échelle selon une **Largeur (px)** et une **Hauteur (px)**. Avec **Verrouiller les proportions** (la valeur de départ), vous saisissez un côté et l’autre suit, si bien que l’image garde sa forme ; les champs montrent les deux. Sans verrou, les deux côtés sont à vous, et l’image est étirée ou écrasée. Un côté mesure au moins 1 et au plus 16384 pixels.
- **Méthode** est la manière dont les nouveaux pixels sont calculés : **Lanczos3** (la valeur de départ) conserve le plus de détails, **Bicubique** est un peu plus doux, **Bilinéaire** plus doux encore, et **Plus proche voisin** copie des pixels, ce qui sert à agrandir pixel par pixel. Quand l’image devient plus petite, la méthode fait la moyenne des pixels qu’elle remplace, pour que le résultat ne soit pas crénelé.
- **Résultat** indique la taille du fichier qu’écrit **Enregistrer l’image**. **Réinitialiser** rétablit la taille entière.

Redimensionner l’image est la toute dernière opération avant l’écriture d’un fichier : **Tout appliquer** (ou l’aperçu) → cartes de couleur et de tonalité → Retourner et pivoter → Recadrer → Redimensionner l’image. Avec un recadrage, 50 % signifie la moitié du rectangle recadré, pas la moitié de l’image entière. Les valeurs restent pour un nouveau stack et sont enregistrées dans le fichier de projet.

## RGB Balance

Un curseur par canal, de 0 à 200 %, 100 ne change rien ; les champs portent le signe %. Baissez le rouge pour supprimer une dominante rouge, ou augmentez-le pour réchauffer l’image. Les valeurs qui deviennent plus claires que le blanc sont coupées.

**Auto** règle le rouge et le bleu pour que, sur la planète, ils aient le même niveau moyen que le vert. Siderea Planets ne mesure que la partie éclairée de l’image (chaque pixel ayant au moins un quart de la luminosité de l’extrémité claire), pour que le ciel noir ne compte pas. Le vert reste à 100 ; le rouge et le bleu sont ramenés dans la plage de 0 à 200 % des curseurs. Il mesure l’image telle qu’elle est après RGB Align et Mixage des couleurs, si bien que les valeurs déjà présentes dans la carte ne changent pas le résultat, et vous pouvez cliquer de nouveau dessus après avoir modifié l’une de ces deux cartes.

Auto supprime une dominante de couleur, mais il rend aussi la planète elle-même neutre : une planète à la couleur naturelle, comme le brun et l’orange de Jupiter, ressort plus grise qu’elle ne l’est. Servez-vous-en comme point de départ et ramenez les curseurs à votre goût. **Réinitialiser** remet les trois à 100. Les valeurs sont enregistrées dans le fichier de projet.

## Histogram

Le graphique montre combien il y a de pixels pour chaque luminosité, du noir à gauche au blanc à droite. Le rouge, le vert et le bleu sont les lignes colorées, la zone grise est la luminosité de l’image entière. La hauteur est logarithmique, pour que les quelques pixels clairs d’une planète restent visibles à côté du ciel noir.

- **Point noir** et **Point blanc** sont les deux repères sous le graphique. Tout ce qui est plus sombre que le point noir devient noir, tout ce qui est plus clair que le point blanc devient blanc, et la plage intermédiaire est étalée. Faites glisser les repères ou saisissez les valeurs (0 à 255). L’étirement est le même pour tous les canaux, les couleurs ne se décalent donc pas.
- **Auto** règle les deux repères pour que la part **Écrêtage (%)** des pixels les plus sombres et des plus clairs (0,1 par défaut) soit coupée. Utilisez-le comme première étape et affinez à la main.
- **Entrée** montre l’histogramme avant l’étirement, c’est-à-dire l’image sur laquelle se trouvent les repères. **Résultat** le montre après toutes les étapes.

## Gamma

Un curseur et un champ, 1,00 par défaut, de 0,10 à 5,00. Une valeur supérieure à 1 éclaircit les tons moyens, une valeur inférieure à 1 les assombrit. Le noir et le blanc restent où ils sont : c’est donc la manière douce de relever une planète sombre sans écrêter les parties claires.

## Contraste/Luminosité

- **Contraste** 100 ne change rien. Des valeurs plus élevées éloignent les tons du gris moyen, des valeurs plus basses les en rapprochent.
- **Luminosité** 0 ne change rien. Le curseur va de −512 à 512, soit toute la plage du noir au blanc.
- Le champ Contraste affiche la position du curseur divisée par 2,5 (250 donne 100).
- **Garder** est grisé : **Pas encore disponible**.

## Vue comparée

**Vue comparée** partage l’image en deux moitiés le long d’un **séparateur** vertical. À sa gauche, vous voyez le stack tel qu’il était avant l’accentuation (**Avant**), à sa droite l’image avec l’accentuation et toutes les cartes appliquées (**Après**). Les deux moitiés ont le même zoom et la même position, de sorte que le même détail s’aligne des deux côtés de la ligne.

- Cliquez sur **Vue comparée** dans le panneau Ajustements pour activer ou désactiver la séparation. Le bouton reste enfoncé tant qu’elle est activée.
- Faites glisser la poignée au milieu du séparateur vers la gauche ou vers la droite. Le séparateur ne peut pas quitter la zone d’image : une fine bande de chaque côté reste toujours. Zoomer et déplacer l’image ne déplacent pas le séparateur. Le séparateur peut aussi se déplacer comme un curseur : avec VoiceOver sur Mac, avec les flèches gauche et droite après un clic sur la poignée sous Windows.
- Les étiquettes **Avant** et **Après** se trouvent dans les coins inférieurs. Une étiquette est masquée quand le séparateur est trop près de son coin.
- Cela fonctionne dans l’étape Wavelets. Dans l’étape Enregistrer, l’image terminée est montrée en entier.
- **Avant/Après** dans la barre de zoom montre l’une des deux images en entier. Cliquer dessus désactive **Vue comparée**, et cliquer sur **Vue comparée** pendant que *Avant* est activé montre de nouveau le résultat sous forme de séparation. Les deux ne sont jamais actifs en même temps.
- Le bouton est enregistré dans le fichier de projet avec les autres boutons Ajustements enfoncés ; la position du séparateur ne l’est pas.

## Mémoriser, Restaurer et Différence

Servez-vous-en pour comparer deux versions de votre image, par exemple avant et après un étirement.

1. Cliquez sur **Mémoriser** pour conserver l’image que vous voyez maintenant, avec toutes les cartes appliquées. Elle s’appelle l’*Image mémorisée*.
2. Modifiez l’image, puis basculez entre **Image actuelle** et **Image mémorisée** sous *Afficher :* pour comparer.
3. **Différence** montre de combien les deux diffèrent, amplifié quatre fois pour que les petits changements se voient. Le noir signifie aucun changement. Elle suit l’image actuelle tant qu’elle est affichée.
4. **Restaurer** fait de l’image mémorisée votre image actuelle. Les cartes et Contraste/Luminosité reviennent à inchangé, parce que leur effet est déjà dans l’image mémorisée.

*Restaurer* et *Différence* ont d’abord besoin d’une image mémorisée (sinon la barre d’état indique *Restaurer : rien n’est encore mémorisé*), et *Différence* exige que les deux images aient la même taille.

## Couleur et Accentuer la luminosité seule

**Couleur** (en haut de l’étape Wavelets, au-dessus des couches) traite l’enregistrement en couleur ; sans elle, le résultat est en niveaux de gris. **Accentuer la luminosité seule** a besoin de Couleur et n’accentue que la luminosité, alors que la teinte et la saturation viennent du stack. Les couleurs restent ainsi calmes quand les Wavelets feraient sinon ressortir du bruit de couleur. Les deux agissent sur l’aperçu de l’étape Wavelets et sur **Tout appliquer**, voir [Accentuation par Wavelets](wavelet-sharpening). Les deux sont grisées pour les enregistrements en niveaux de gris.

| Élément | État |
|---|---|
| Les deux cases à cocher et leurs règles | Fonctionne |
| Leur effet sur l’aperçu Wavelets et sur **Tout appliquer** | Fonctionne |
