---
title: Eine Aufnahme auswählen
group: Erste Schritte
order: 2
---
# Eine Aufnahme auswählen

Drück **Aufnahme auswählen** im Schritt *Öffnen* (oder in der Werkzeugleiste) und wähle eine Aufnahme. Du kannst auch ein Video oder eine Bildserie auf das Fenster ziehen oder **⌘O** drücken (Windows und Linux: **Ctrl+O**). Am Mac kannst du die Dateien auch auf das Dock-Symbol ziehen oder im Finder **Öffnen mit ▸ Siderea Planets** wählen. Siderea Planets liest die Aufnahme Frame für Frame, deshalb müssen selbst lange Videos mit Tausenden Frames nicht in den Arbeitsspeicher passen.

## Unterstützte Dateien

| Format | Endungen | Was geht |
|---|---|---|
| SER | .ser | 8 bis 16 Bit, mono und Farbe |
| AVI-Video | .avi | Unkomprimiert, Lagarith, MJPEG, HuffYUV |
| Einzelbilder | .bmp .jpg .jpeg .tif .tiff .png | Ein Bild oder mehrere Bilder als eine Serie |
| FITS-Bilder | .fit .fits .fts | Ein Bild oder mehrere Bilder als eine Serie |

> Deine Aufnahme wird nur gelesen, nie verändert.

## Schritt für Schritt

1. Drück **Aufnahme auswählen** unten im Schritt-Panel oder oben links in der Werkzeugleiste. Beide tun dasselbe. Das Panel listet außerdem unter *Letzte Aufnahmen* die zuletzt geöffneten Dateien; ein Klick öffnet eine davon.
2. Wähle eine .ser- oder .avi-Datei oder ein oder mehrere Bilder. Die Liste der Dateitypen im Dialog bietet *Video (\*.avi \*.ser)*, *Einzelbilder (\*.bmp \*.jpg \*.tif \*.png)*, *FITS-Bilder (\*.fit \*.fits \*.fts)* und *Alle Dateien*. Um eine Bildserie zu öffnen, markiere im Dialog alle ihre Dateien auf einmal oder zieh sie auf das Fenster.
3. Die Aufnahme öffnet sich, und es folgt der Schritt *Alignpoints*. Name, Größe, Anzahl der Frames und Codec erscheinen rechts in der Schrittleiste, zum Beispiel `1024×680 · 10 Frames · DIB`. Der Schritt *Öffnen* listet die Datei dann im Detail: Format, Codec, Größe, Bittiefe, Anzahl der Frames, Farbe und Bildrate, dazu Beobachter, Instrument und Teleskop, wenn die Datei sie enthält.

Zwei optionale Hilfsbilder, ein **Darkframe** und ein **Flatfield**, kannst du im Schritt *Öffnen* laden, sobald die Aufnahme offen ist; siehe [Darkframe, Flatfield und Referenzbild](calibration).

Um später eine andere Aufnahme zu öffnen, klick wieder auf den Schritt *Öffnen* oder drück **Aufnahme auswählen** in der Werkzeugleiste. Eine neue Aufnahme beginnt die Arbeit von vorn; ist der Stack oder das geschärfte Bild nicht gespeichert, wirst du vorher gefragt (siehe [Speichern und exportieren](save-and-export)). **Liste leeren** unter der Liste der *Letzten Aufnahmen* leert sie. Bist du mit einer Aufnahme fertig, bietet der Schritt *Öffnen* **Andere Aufnahme auswählen…** an. Willst du stattdessen mit einem leeren Fenster neu beginnen, wähl **Datei ▸ Neues Projekt** (**⌘N**, Windows und Linux: **Ctrl+N**): Die Aufnahme und alle Ergebnisse werden geschlossen, deine Einstellungen und die *Letzten Aufnahmen* bleiben. Ist der Stack oder das geschärfte Bild nicht gespeichert, wirst du vorher gefragt.

## Bildserien

Mehrere Bilddateien öffnen sich als **eine Aufnahme mit einem Frame pro Datei**, zum Beispiel die Frames, die eine Kamera als einzelne PNG- oder TIFF-Dateien gespeichert hat. Die Dateien werden nach Namen sortiert, wobei Zahlen nach ihrem Wert zählen, `frame2` kommt also vor `frame10`. Der Name im Fenstertitel und in der Schrittleiste ist die erste Datei in dieser Reihenfolge, egal welche Datei du zuerst ausgewählt hast. PNG-, TIFF-, BMP-, JPEG- und FITS-Dateien lassen sich mischen, solange jedes Bild dieselbe Größe und denselben Farbaufbau (mono oder Farbe) hat wie das erste; sonst wird der Frame, der nicht passt, mit einer Meldung abgelehnt. Eine Videodatei lässt sich nicht mit Bildern mischen. Alphakanäle werden ignoriert, und Bilder mit mehr als 8 Bit bleiben mit bis zu 16 Bit erhalten.

Mehr zu den Dateien steht auf der Seite [Unterstützte Formate](supported-formats).

## Mehrere Videos

Mehrere SER- oder AVI-Dateien, die du im Dialog zusammen auswählst oder auf das Fenster ziehst, öffnen sich als **eine Aufnahme**: erst die Frames des ersten Videos, dann die des zweiten und so weiter, wie bei Bildern in natürlicher Reihenfolge nach Namen. So stackst du die Aufnahmen einer Nacht zusammen. Der Schritt *Open* listet die Videos unter *Dateien* in der Reihenfolge, in der sie laufen, jedes mit seiner Zahl an Frames, und der Name der Aufnahme zählt die weiteren Videos mit (`(+2)`); solange sie sich öffnen, steht das in der Statusleiste. Alle Videos müssen die Größe und die Farbe des ersten haben; sonst öffnet sich keines, und die Meldung nennt die Datei, die nicht passt. SER und AVI lassen sich mischen, Videos und Bilder nicht.

Für *Bilder derotieren* zählen die Pausen zwischen den Videos. SER-Dateien, deren Frames alle eine Zeit tragen, liefern diese Zeiten. Sonst beginnt jedes Video, als seine Datei zuletzt gespeichert wurde, minus seiner Länge; fehlen diese Daten oder überschneiden sie sich (eine Kopie kann allen Dateien dasselbe Datum geben), zählen die Videos als direkt hintereinander aufgenommen.
