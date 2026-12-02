---
title: Unterstützte Formate
group: Referenz
order: 10
---
# Unterstützte Formate

Was Siderea Planets heute lesen kann. Was geplant ist, aber noch nicht funktioniert, ist mit **Noch nicht verfügbar** gekennzeichnet.

## SER

Rohvideo von Astrokameras. Bittiefen von 8 bis 16 Bit, mono sowie in RGB- und BGR-Farbe. Bayer-Daten bleiben als Rohdaten mitsamt ihrem Muster erhalten. Auch mit INDI aufgenommene Videos lassen sich öffnen.

## AVI

| Variante | Status |
|---|---|
| Unkomprimiert (8 Bit mit Palette, 24 und 32 Bit), auch große Dateien in mehreren Segmenten | Funktioniert |
| Lagarith | Funktioniert |
| MJPEG | Funktioniert |
| HuffYUV | Funktioniert |
| MPEG (.mpg, .mpeg) | Noch nicht verfügbar |

Mehrere SER- oder AVI-Dateien, zusammen geöffnet, laufen nacheinander als eine Aufnahme, siehe [Aufnahme auswählen](select-a-recording).

## Einzelbilder

Einzelbilder im Format BMP, JPEG, TIFF, PNG und FITS. Eine einzelne Datei öffnet sich als Aufnahme mit einem Frame. Mehrere Dateien, die du im Dialog zusammen auswählst oder auf das Fenster ziehst, öffnen sich als eine Serie mit einem Frame je Datei, in natürlicher Reihenfolge nach Namen (`frame2` vor `frame10`).

| Format | Endungen | Hinweise |
|---|---|---|
| BMP, JPEG, TIFF, PNG | .bmp, .jpg .jpeg, .tif .tiff, .png | 8 Bit und mehr (bis 16 Bit), mono und farbig; ein Alphakanal wird ignoriert |
| FITS | .fit, .fits, .fts | Mono und farbig (drei Ebenen) |

Alle Frames einer Serie müssen dieselbe Größe und denselben Farbaufbau haben wie der erste. Siehe [Aufnahme auswählen](select-a-recording).

## Wavelet-Schemadateien

Die Einstellungen der Wavelet-Layer lassen sich in kleinen `.rwv`-Dateien speichern, siehe [Schärfen mit Wavelets](wavelet-sharpening). Projektdateien enden auf `.sidereaplanets`, siehe [Speichern und exportieren](save-and-export).
