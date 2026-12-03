---
title: Enregistrer et exporter
group: Résultats
order: 8
---
# Enregistrer et exporter

Cliquez sur **Enregistrer l’image** pour écrire un résultat dans un fichier. C’est le bouton de l’étape *Enregistrer* (l’image accentuée). Pour l’image empilée, cliquez sur l’étape *Stack* dans la barre des étapes une fois le stack terminé : **Enregistrer l’image** se trouve alors sous le résultat. La boîte de dialogue de fichier est celle de votre système d’exploitation. **⌘S** (Windows et Linux : **Ctrl+S**) fait la même chose sans la liste : il enregistre dans le dernier type de fichier choisi, *TIFF (16 bit)* au départ.

Dans l’étape *Enregistrer*, le fichier ressemble à l’image de la fenêtre : les valeurs de RGB Align, Mixage des couleurs, RGB Balance, Histogram, Gamma et Contraste/Luminosité sont appliquées à l’image accentuée avant l’écriture, en pleine précision (et non à partir de l’image 8 bits à l’écran). Avec toutes ces valeurs à leur point de départ, l’image accentuée est écrite telle quelle. L’étape *Stack* enregistre le stack sans ces valeurs. L’image accentuée est le résultat de **Tout appliquer**. Vous n’avez pas besoin de le lancer avant d’enregistrer : voir plus bas.

## Choisir le format

Un clic sur **Enregistrer l’image** ouvre d’abord une courte liste de types de fichier, comme *TIFF (16 bit) · .tif…* : sept pour l’image empilée (étape Stack), cinq pour l’image accentuée (étape Enregistrer). Choisissez-en un et la boîte de dialogue de fichier de votre système d’exploitation s’ouvre pour ce type. C’est le type de fichier qui décide du format, pas l’extension que vous saisissez : si l’extension ne convient pas, Siderea Planets la remplace. La boîte de dialogue propose le nom de votre enregistrement et s’ouvre dans son dossier.

La liste montre les types dans cet ordre :

| Type de fichier | Extension | Ce qu’il écrit | Étape Stack | Étape Enregistrer |
|---|---|---|---|---|
| BMP (8 bit) | .bmp | 8 bits par canal | Proposé | Proposé |
| JPEG (8 bit) | .jpg | 8 bits par canal, avec perte | Proposé | Proposé |
| FITS (16 bit) | .fit | Entiers 16 bits | Proposé | Proposé |
| FITS (32 bit) | .fit | Entiers 32 bits | Proposé | Non proposé |
| TIFF (16 bit) | .tif | 16 bits par canal, non compressé | Proposé | Proposé |
| PNG (16 bit) | .png | 16 bits par canal | Proposé | Proposé |
| FITS (32 bit float) | .fit | Virgule flottante 32 bits | Proposé | Non proposé |

- **Pour un traitement ultérieur** dans d’autres programmes, choisissez TIFF ou PNG (16 bit), ou FITS si le programme attend des fichiers d’astronomie. Ils conservent les fins échelons de tonalité que produit l’accentuation.
- **Pour partager**, choisissez JPEG. Il est plus petit, mais perd un peu de détail.
- Le noir est la valeur la plus basse et le blanc la valeur la plus haute du format : un fichier 16 bits utilise donc toute la plage de 0 à 65535.
- **Enregistrer l’image** dans l’étape Enregistrer écrit ce que produisent les réglages actuels. L’étape peut être ouverte dès que le stack existe. Si vous avez déplacé un curseur, modifié une valeur d’une couche, basculé **Couleur** ou **Accentuer la luminosité seule**, fait un nouveau **Stack**, ou si vous n’avez pas encore cliqué sur **Tout appliquer**, Siderea Planets lance d’abord **Tout appliquer** avec les valeurs actuelles, puis enregistre. Cette exécution montre sa progression comme n’importe quelle autre et peut être interrompue avec **Annuler** ; si vous l’annulez, ou si elle échoue, rien n’est enregistré et la barre d’état le dit. Si rien n’a changé depuis le dernier **Tout appliquer**, le fichier est écrit aussitôt. Modifier la Preview Area ne lance pas de nouveau **Tout appliquer**, car elle décide seulement de ce que montre l’aperçu. Les cartes de couleur et de tonalité (RGB Align, Mixage des couleurs, RGB Balance, Histogram, Gamma, Contraste/Luminosité) sont appliquées à l’écriture du fichier, elles n’ont donc jamais besoin d’un nouveau **Tout appliquer**. **Actualiser l’aperçu** ne change que la Preview Area et n’est pas enregistré.
- Une image en couleur est écrite avec ses trois canaux dans un seul fichier. Un fichier FITS les contient sous forme de trois plans (rouge, vert, bleu). Les images en noir et blanc restent à un seul canal.

> Un fichier existant du même nom n’est remplacé que lorsque le nouveau fichier a été écrit en entier. Si l’enregistrement échoue, l’ancien fichier reste tel quel.

## Retourner, pivoter et redimensionner avant d’enregistrer

**Retourner et pivoter** et **Redimensionner l’image** dans le panneau Ajustements de l’étape Wavelets modifient l’image qu’écrit **Enregistrer l’image**, pour chaque type de fichier des étapes *Wavelets* et *Enregistrer*. Voir [Couleur et tonalité](color-and-tones) pour les cartes. L’image passe par ces étapes dans cet ordre :

1. **Tout appliquer** et les cartes de couleur et de tonalité (l’image accentuée telle que vous la voyez)
2. **Retourner et pivoter** (la zone d’image montre le résultat aussitôt)
3. **Recadrer** (le rectangle est placé sur l’image retournée et pivotée, c’est donc exactement ce que vous voyez)
4. **Redimensionner l’image** (la toute dernière étape : elle met à l’échelle ce qui reste après le recadrage ; la zone d’image ne la montre pas, la carte et l’étape Enregistrer indiquent la taille)

L’étape Enregistrer indique la taille du fichier avant l’enregistrement : *L’image est enregistrée en 300 × 400 px.* L’image empilée enregistrée depuis l’étape *Stack* est toujours écrite telle quelle.

## Recadrer avant d’enregistrer

Utilisez **Recadrer** pour n’enregistrer qu’une partie de l’image accentuée, par exemple une planète au milieu d’une bordure sombre, dans un format adapté à l’impression ou à la publication. Le recadrage fonctionne pour tous les types de fichier de **Enregistrer l’image** dans les étapes *Wavelets* et *Enregistrer*.

Ouvrez l’outil de recadrage de l’une de deux façons : cliquez sur **Recadrer** dans le panneau Ajustements de l’étape Wavelets, ou sur **Recadrer…** dans l’étape Enregistrer au-dessus de **Enregistrer l’image**. C’est le même outil. Un rectangle apparaît sur l’image, tout ce qui est à l’extérieur étant assombri, et la carte **Recadrer** s’affiche en haut à droite.

- **Format** est **Libre**, **1:1**, **3:2** ou **4:3**. Avec un format fixe, le rectangle garde sa forme pendant que vous le faites glisser. Il reste couché (plus large que haut) ou debout (plus haut que large), comme il est ; pour changer cela, tracez un nouveau rectangle en glissant dans l’autre sens. Choisir un autre format remodèle le rectangle autour de son centre.
- **Déplacez** le rectangle en le faisant glisser à l’intérieur et **redimensionnez**-le avec les petits carrés sur ses bords et ses coins. Il ne peut pas sortir de l’image et ne peut pas être plus petit que 8 × 8 pixels. Glisser à l’extérieur du rectangle en trace un nouveau.
- Une **petite croix** marque le centre du rectangle, et de fines lignes le divisent en tiers, pour vous aider à placer la planète.
- La **taille** en pixels (largeur × hauteur) s’affiche dans le coin du rectangle et dans la carte.
- **Vue comparée** est désactivée tant que l’outil de recadrage est ouvert, car le rectangle est placé sur une seule image ; cliquez de nouveau dessus après **Terminé** ou **Annuler**.
- **Réinitialiser** rétablit l’image entière (le prochain glissement trace un nouveau rectangle). **Annuler**, ou la croix de la carte, ferme l’outil et abandonne vos modifications. **Terminé** conserve le rectangle.

Après **Terminé**, l’image montre le rectangle avec l’extérieur assombri, et l’étape Enregistrer indique *Seule cette zone est enregistrée : 800 × 600 px.* **Supprimer le recadrage** l’enlève de nouveau. **Enregistrer l’image** n’écrit alors que l’intérieur du rectangle, en pleine précision et avec les valeurs de couleur et de tonalité appliquées ; le rectangle n’est ni réduit ni mis à l’échelle. Le rectangle est placé sur l’image après **Retourner et pivoter** (voir plus haut) : retourner ou pivoter l’image le supprime donc, et **Redimensionner l’image** met à l’échelle ce qu’il contient. Le rectangle appartient à l’image empilée : un nouveau **Stack**, ou un autre enregistrement, le supprime. Il n’est pas stocké dans un fichier de projet. L’image empilée enregistrée depuis l’étape *Stack* est toujours écrite en entier.

## Envoyer à Siderea (Mac)

Sur le Mac, **Enregistrer l’image** peut envoyer chaque image enregistrée à l’app Siderea, pour que vous la regardiez sur iPhone et iPad dans **Siderea Viewer**. Activez-le avec la case **Envoyer à Siderea lors de l’enregistrement** du groupe **Siderea** de l’étape *Enregistrer* ; le choix est mémorisé. Il vaut pour chaque **Enregistrer l’image**, pour tous les types de fichier, et aussi dans l’étape *Stack*. Le groupe n’apparaît que sur le Mac.

Siderea Planets écrit dans le dossier *Siderea* d’iCloud Drive, celui que Siderea Stack utilise ; iCloud Drive remet ensuite les fichiers à vos appareils. Ouvrez Siderea Stack une fois pour que le dossier existe. Tant qu’il manque, la case est grisée et le groupe le dit.

Chaque enregistrement obtient son propre projet dans le viewer, nommé d’après l’enregistrement avec *· Planets* à la fin, pour ne jamais se mélanger à un projet Siderea Stack du même nom. À chaque envoi, un aperçu de l’image entre dans le projet : l’image exactement comme enregistrée (avec les valeurs de couleur et de tons, le retournement et la rotation, le recadrage et le redimensionnement), d’au plus 2048 pixels sur le grand côté. Pour les trois types de fichier FITS, le fichier FITS enregistré est aussi envoyé en entier. Si vous enregistrez de nouveau sous le même nom de fichier, l’image remplace l’ancienne dans le projet et réapparaît si vous l’aviez masquée dans le viewer.

Un envoi qui échoue ne fait jamais échouer l’enregistrement : le fichier est écrit d’abord, puis la barre d’état indique *JUPITER.tif enregistré · envoyé à Siderea* ou *JUPITER.tif enregistré · envoi à Siderea impossible :* avec la raison. Siderea Planets ne coordonne pas l’écriture avec le viewer : une image que vous avez retirée dans le viewer peut revenir si iCloud Drive n’avait pas encore remis ce retrait à votre Mac quand vous enregistrez de nouveau.

## Quitter avec un résultat non enregistré

L’image empilée et l’image accentuée ne font pas partie d’un fichier de projet, et fermer l’app ne les écrit pas. Ouvrir un autre enregistrement ou projet, commencer un nouveau projet (**Nouveau projet**), fermer la fenêtre (le bouton de fermeture, **Alt+F4**, ou **⌘W** sur Mac) et quitter demandent donc *Abandonner le résultat non enregistré ?* quand le stack, ou l’image accentuée après **Tout appliquer**, n’a pas été écrit dans un fichier avec **Enregistrer l’image**. **Annuler** (le choix par défaut, aussi Échap) laisse tout tel quel ; **Abandonner et ouvrir**, **Abandonner et recommencer**, **Abandonner et fermer** ou **Abandonner et quitter** continue et le résultat est perdu. Il n’y a pas de question quand rien n’a encore été empilé, quand le stack a été enregistré et que rien n’a été accentué depuis, ou quand l’image accentuée a été enregistrée. La question ne concerne que ce qui est affiché dans la fenêtre : un fichier de projet restitue l’enregistrement et les réglages, pas les images.

Chaque fenêtre pose la question pour son propre résultat : fermer une fenêtre ne concerne que ce qu’elle contient. **Quitter** pose la question dans chaque fenêtre qui contient un résultat non enregistré, l’une après l’autre ; **Annuler** dans l’une d’elles arrête la fermeture (voir [Menus et réglages](menus-and-settings)).

## Enregistrer un projet

Un projet mémorise votre session : l’enregistrement et les réglages des étapes (réglages des alignpoints, options d’empilement, couches Wavelets, couleur) ainsi que les fichiers du darkframe, du flatfield et de l’image de référence, voir [Darkframe, flatfield et image de référence](calibration). Enregistrez-le avec **Enregistrer le projet…** dans la barre d’outils et rouvrez-le plus tard avec **Ouvrir un projet…**. Les deux boutons se trouvent à droite des menus ; **Enregistrer le projet…** est verrouillé tant qu’aucun enregistrement n’est ouvert, et les deux sont verrouillés pendant un calcul. Les fichiers de projet se terminent par `.sidereaplanets`. Un double-clic sur un fichier de projet l’ouvre (Mac : le Finder ; Windows et Linux : le gestionnaire de fichiers, après installation avec l’installateur ou le paquet), tout comme le dépôt sur la fenêtre. Si Siderea Planets tourne déjà sous Windows ou Linux, le projet s’ouvre dans la fenêtre où vous avez travaillé en dernier lorsqu’elle n’a pas encore d’enregistrement, et dans une nouvelle fenêtre sinon.

Quand vous ouvrez un projet et qu’un fichier d’enregistrement a été déplacé ou supprimé, Siderea Planets vous dit quel fichier manque. Les images elles-mêmes ne sont pas stockées dans le projet ; Align et Stack se relancent sur l’enregistrement. Un darkframe, un flatfield ou une image de référence dont le fichier a été déplacé ou supprimé est nommé dans la barre d’état et laissé de côté. L’étape Wavelets reste verrouillée jusqu’à ce que Stack ait tourné : les valeurs des couches du projet sont donc conservées pour ce premier stack, même quand **Garder les valeurs des couches pour un nouveau stack** est désactivé ; vous les retrouvez dès que l’étape Wavelets s’ouvre. Un deuxième stack remet les couches à leurs valeurs de départ comme d’habitude.

## Schémas Wavelets

**Enregistrer le schéma…** et **Charger un schéma…** dans l’étape Wavelets (sous **Avancé**) enregistrent les réglages des six couches dans un petit fichier de schéma Wavelets avec l’extension `.rwv`. Rechargez-le pour retrouver les mêmes valeurs de couches.

## Vidéos alignées et moyennées

Dans l’étape Stack, sous **Avancé**, le groupe **Créer un AVI** a deux boutons, **Enregistrer la vidéo alignée…** et **Enregistrer la vidéo moyennée…**. Les deux demandent que l’étape Align soit terminée et utilisent les alignpoints et les frames qui restent après **Garder les meilleurs frames** (les frames cochés de la Liste des frames). Après un clic, choisissez un nom dans la boîte de dialogue de fichier ; la vidéo est alors écrite avec sa progression, et **Annuler** et **Pause** fonctionnent comme pour Stack. Une vidéo annulée ou en échec ne laisse aucun fichier. Les deux écrivent un AVI non compressé de la taille du frame de référence, le fichier devient donc volumineux ; il n’y a ni codec ni réglage de qualité. La limite de taille est de 4 Gio ; une vidéo plus longue s’arrête avec un message.

| Bouton | Ce que contient la vidéo |
|---|---|
| Enregistrer la vidéo alignée… | Chaque frame qui reste, ramené sur le frame de référence comme le fait Stack (*Corriger la géométrie*, *Égaliser la luminosité des frames* et *Utiliser les points les plus proches* comptent). Les parties qu’un frame ne couvre pas sont noires. *Trier par qualité* place le meilleur frame en premier. |
| Enregistrer la vidéo moyennée… | Une moyenne glissante : chaque frame de la vidéo est la moyenne de *Moyenne de n frames* frames alignés consécutifs, et la fenêtre avance d’un frame à la fois. À partir de N frames, vous obtenez N − n + 1 frames de vidéo ; avec moins de n frames, un seul frame avec leur moyenne. |

La vitesse de la vidéo est *Cadence (fps)* (25 par défaut). Si un darkframe ou un flatfield est chargé, les frames de la vidéo sont corrigés avec eux, voir [Darkframe, flatfield et image de référence](calibration).
