---
title: Formats pris en charge
group: Référence
order: 10
---
# Formats pris en charge

Ce que Siderea Planets sait lire aujourd’hui. Tout ce qui est prévu mais ne fonctionne pas encore est marqué **Pas encore disponible**.

## SER

Vidéo brute des caméras d’astronomie. Profondeurs de 8 à 16 bits, en monochrome ainsi qu’en couleur RGB et BGR. Les données Bayer sont conservées comme données brutes avec leur motif. Les vidéos enregistrées avec INDI s’ouvrent aussi.

## AVI

| Variante | État |
|---|---|
| Non compressé (8 bits avec palette, 24 et 32 bits), y compris les gros fichiers en plusieurs segments | Fonctionne |
| Lagarith | Fonctionne |
| MJPEG | Fonctionne |
| HuffYUV | Fonctionne |
| MPEG (.mpg, .mpeg) | Pas encore disponible |

Plusieurs fichiers SER ou AVI ouverts ensemble se suivent comme un seul enregistrement, voir [Sélectionner un enregistrement](select-a-recording).

## Images seules

Images fixes aux formats BMP, JPEG, TIFF, PNG et FITS. Un fichier s’ouvre comme un enregistrement d’un seul frame. Plusieurs fichiers, sélectionnés ensemble dans la boîte de dialogue ou déposés sur la fenêtre, s’ouvrent comme une série avec un frame par fichier, dans l’ordre naturel des noms (`frame2` avant `frame10`).

| Format | Extensions | Remarques |
|---|---|---|
| BMP, JPEG, TIFF, PNG | .bmp, .jpg .jpeg, .tif .tiff, .png | 8 bits et plus (jusqu’à 16 bits), monochrome et couleur ; l’alpha est ignoré |
| FITS | .fit, .fits, .fts | Monochrome et couleur (trois plans) |

Tous les frames d’une série doivent avoir la taille et la disposition des couleurs du premier. Voir [Sélectionner un enregistrement](select-a-recording).

## Fichiers de schéma Wavelets

Les réglages des couches Wavelets peuvent être enregistrés dans de petits fichiers `.rwv`, voir [Accentuation par Wavelets](wavelet-sharpening). Les fichiers de projet se terminent par `.sidereaplanets`, voir [Enregistrer et exporter](save-and-export).
