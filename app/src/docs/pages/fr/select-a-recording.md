---
title: Sélectionner un enregistrement
group: Premiers pas
order: 2
---
# Sélectionner un enregistrement

Cliquez sur **Sélectionner un enregistrement** dans l’étape *Ouvrir* (ou dans la barre d’outils) et choisissez un enregistrement. Vous pouvez aussi déposer une vidéo ou une série d’images sur la fenêtre, ou appuyer sur **⌘O** (Windows et Linux : **Ctrl+O**). Sur Mac, vous pouvez aussi déposer les fichiers sur l’icône du Dock ou choisir **Ouvrir avec ▸ Siderea Planets** dans le Finder. Siderea Planets lit l’enregistrement frame par frame : même de longues vidéos de plusieurs milliers de frames n’ont pas besoin de tenir en mémoire.

## Fichiers pris en charge

| Format | Extensions | Ce qui fonctionne |
|---|---|---|
| SER | .ser | 8 à 16 bits, mono et couleur |
| Vidéo AVI | .avi | Non compressé, Lagarith, MJPEG, HuffYUV |
| Images fixes | .bmp .jpg .jpeg .tif .tiff .png | Une image, ou plusieurs images en une série |
| Frames FITS | .fit .fits .fts | Une image, ou plusieurs images en une série |

> Votre enregistrement est seulement lu, jamais modifié.

## Pas à pas

1. Cliquez sur **Sélectionner un enregistrement** en bas du panneau d’étape, ou en haut à gauche de la barre d’outils. Les deux font la même chose. Le panneau liste aussi les derniers fichiers ouverts sous *Enregistrements récents* ; un clic en ouvre un.
2. Choisissez un fichier .ser ou .avi, ou une ou plusieurs images. La liste des types de fichier de la boîte de dialogue propose *Vidéo (\*.avi \*.ser)*, *Images fixes (\*.bmp \*.jpg \*.tif \*.png)*, *Frames FITS (\*.fit \*.fits \*.fts)* et *Tous les fichiers*. Pour ouvrir une série d’images, sélectionnez tous ses fichiers d’un coup dans la boîte de dialogue, ou déposez-les sur la fenêtre.
3. L’enregistrement s’ouvre et l’étape *Alignpoints* suit. Le nom, la taille, le nombre de frames et le codec apparaissent à droite de la barre des étapes, par exemple `1024×680 · 10 frames · DIB`. L’étape *Ouvrir* liste ensuite le fichier en détail : format, codec, taille, profondeur de bits, nombre de frames, couleur et cadence, ainsi que l’observateur, l’instrument et le télescope quand le fichier les contient.

Deux images auxiliaires facultatives, un **darkframe** et un **flatfield**, peuvent être chargées dans l’étape *Ouvrir* une fois l’enregistrement ouvert ; voir [Darkframe, flatfield et image de référence](calibration).

Pour ouvrir un autre enregistrement plus tard, cliquez de nouveau sur l’étape *Ouvrir*, ou cliquez sur **Sélectionner un enregistrement** dans la barre d’outils. Un nouvel enregistrement fait repartir le travail de zéro ; si le stack ou l’image accentuée n’a pas été enregistré, la question vous est posée d’abord (voir [Enregistrer et exporter](save-and-export)). **Effacer les récents** sous la liste des *Enregistrements récents* la vide. Quand vous avez fini avec un enregistrement, l’étape *Ouvrir* propose **Sélectionner un autre enregistrement…**. Pour recommencer plutôt avec une fenêtre vide, choisissez **Fichier ▸ Nouveau projet** (**⌘N**, Windows et Linux : **Ctrl+N**) : l’enregistrement et tous les résultats sont fermés, tandis que vos réglages et les *Enregistrements récents* restent. Si le stack ou l’image accentuée n’a pas été enregistré, la question vous est posée d’abord.

## Séries d’images

Plusieurs fichiers d’image s’ouvrent comme **un seul enregistrement avec un frame par fichier**, par exemple les frames qu’une caméra a enregistrés sous forme de fichiers PNG ou TIFF isolés. Les fichiers sont classés par nom, les nombres étant comptés selon leur valeur : `frame2` vient donc avant `frame10`. Le nom affiché dans le titre de la fenêtre et dans la barre des étapes est celui du premier fichier dans cet ordre, quel que soit le fichier que vous avez choisi en premier. Des fichiers PNG, TIFF, BMP, JPEG et FITS peuvent être mélangés, tant que chaque image a la même taille et la même disposition des couleurs (mono ou couleur) que la première ; sinon, le frame qui ne convient pas est refusé avec un message. Un fichier vidéo ne peut pas être mélangé à des images. Les canaux alpha sont ignorés, et les images de plus de 8 bits sont conservées jusqu’à 16 bits.

Plus de détails sur les fichiers se trouvent sur la page [Formats pris en charge](supported-formats).

## Plusieurs vidéos

Plusieurs fichiers SER ou AVI, sélectionnés ensemble dans la boîte de dialogue ou déposés sur la fenêtre, s’ouvrent comme **un seul enregistrement** : d’abord les frames de la première vidéo, puis celles de la deuxième, et ainsi de suite, dans l’ordre naturel des noms comme pour les images. Ainsi, les captures d’une même nuit sont empilées ensemble. L’étape *Open* liste les vidéos sous *Fichiers* dans l’ordre où elles se suivent, chacune avec son nombre de frames, et le nom de l’enregistrement compte les autres vidéos (`(+2)`) ; pendant l’ouverture, la barre d’état l’indique. Toutes les vidéos doivent avoir la taille et la couleur de la première ; sinon aucune ne s’ouvre et le message nomme le fichier qui ne convient pas. SER et AVI peuvent être mélangés, vidéos et images non.

Pour *Dérotation des images*, les pauses entre les vidéos comptent. Les fichiers SER dont tous les frames portent une heure utilisent ces heures. Sinon, chaque vidéo commence à l’heure de dernière modification de son fichier moins sa durée ; si ces dates manquent ou se chevauchent (une copie peut donner la même date à tous les fichiers), les vidéos comptent comme enregistrées l’une juste après l’autre.
