---
title: Der Schritt Stack
group: Das Fenster bedienen
order: 6
---
# Der Schritt Stack

Schritt 5: die besten Frames zu einem schärferen Bild zusammenrechnen. Der Schritt öffnet sich nach **Beste Frames behalten**. Ein Begriff ist neu? Schau ins [Glossar](glossary).

## Button

| Button | Was er tut | Stand |
|---|---|---|
| Stacken | Rechnet die Frames zusammen, die nach Beste Frames bleiben. Danach öffnet sich der Schritt Wavelets | Funktioniert |
| Bild speichern | Speichert das gestackte Bild. Er erscheint unter dem Ergebnis, wenn du den erledigten Schritt wieder öffnest (siehe [Speichern und exportieren](save-and-export)) | Funktioniert |

## So entsteht der Stack

1. Jeder Frame, der in der Frame-Liste angehakt ist, wird auf den Referenzframe zurückgeschoben, also den Frame, auf dem du die Alignpoints gesetzt hast. Mit **Bilder derotieren** wird jeder Frame vorher um die Rotation des Planeten zurückgedreht (siehe unten).
2. Die Verschiebung ist nicht überall gleich. Ein Planet, der im Seeing wabert, bewegt sich in jedem Teil des Bildes etwas anders, deshalb nimmt Siderea Planets die Bewegung der Alignpoints, die jedem Pixel am **nächsten** liegen, und mischt sie. So wird der Frame vor dem Addieren örtlich gerade gerückt. Den Bewegungen der Punkte wird nur so weit gefolgt, wie benachbarte Punkte übereinstimmen; auf weichen, unscharfen Frames, auf denen die Punkte streuen, wird stattdessen der ganze Frame um einen einzigen Wert verschoben.
3. Die verschobenen Frames werden gemittelt. Die Helligkeit bleibt die der Frames, sie wird nicht über den Wertebereich hinaus aufaddiert.

Genutzt werden nur Alignpoints mit Häkchen in der Karte *Alignpoints für das Stacking* (siehe *Alignpoints anzeigen*).

Die Summe wird in Gleitkomma-Genauigkeit geführt, deshalb lassen sich selbst Tausende 16-Bit-Frames ohne Überlauf und ohne sichtbare Rundung addieren. Die Frames werden nacheinander gelesen und addiert, ein langes Video muss also nicht in den Arbeitsspeicher passen.

Während **Stacken** läuft, zeigt die Statusleiste Fortschritt und Zeit. **Abbrechen** beendet den Lauf, **Pause** hält ihn an. Ist er fertig, steht in der Statusleiste zum Beispiel *10 Frames gestackt · 1024×680*, der Wertebereich des Ergebnisses wird als *Wertebereich 0–255* angezeigt, und der Schritt Wavelets öffnet sich.

Am Bildrand gibt es Stellen, die manche Frames nicht erreichen, weil sie verschoben wurden. Dort ist jedes Pixel der Mittelwert der Frames, die es abdecken; die Helligkeit stimmt also, nur das Rauschen ist etwas höher.

## Einstellungen im Schritt-Panel

Zuerst siehst du Nächste Punkte nutzen und Geometrie korrigieren. Alles andere steht unter **Erweitert**: die übrigen Stacking-Optionen und die Gruppe *AVI erstellen*.

| Einstellung | Standard | Stand |
|---|---|---|
| Nächste Punkte nutzen | 3 | Funktioniert. Wie viele der nächstgelegenen Alignpoints die Verschiebung eines Pixels bestimmen: mehr ergeben eine glattere Korrektur, weniger folgen der örtlichen Bewegung genauer |
| Geometrie korrigieren | an | Funktioniert. Verschiebt jeden Bildteil um seine eigene Bewegung; ausgeschaltet wird der ganze Frame um einen einzigen Wert verschoben |
| Frame-Helligkeit angleichen | aus | Funktioniert. Hellt jeden Frame vor dem Addieren auf die Helligkeit des Referenzframes auf oder dunkelt ihn ab, nützlich, wenn Wolken durchziehen |
| Histogram nach dem Stacken strecken | aus | Funktioniert. Spreizt den fertigen Stack auf den vollen Wertebereich (siehe unten) |
| Bilder derotieren | aus | Funktioniert. Dreht jeden Frame auf die Mitte der Aufnahme zurück (siehe *Bilder derotieren* unten) |
| Randpixel ignorieren (px) | 0 | Funktioniert. Lässt diesen Rand jedes Frames aus dem Stack heraus |

Der Stack hat immer die Größe der Frames.

### Histogram nach dem Stacken strecken

Der Stack eines Planeten ist so hell wie seine Frames: Der Himmel ist dunkel, und der hellste Teil des Planeten bleibt oft deutlich unter Weiß. Mit dieser Checkbox wird der Stack direkt nach dem Stacken gestreckt: Sein dunkelster Wert wird Schwarz, sein hellster Weiß, und alles dazwischen wird gleichmäßig verteilt. Für Rot, Grün und Blau gilt dieselbe Streckung, die Farben bleiben also im Gleichgewicht. Ein Stack ohne Wertebereich (überall derselbe Grauwert) bleibt, wie er ist, ebenso einer, der schon von Schwarz bis Weiß reicht.

Der gestreckte Stack ist das Bild, das der Schritt Wavelets schärft und der Schritt Stack speichert. So siehst du schnell schwache Details; Schwarz- und Weißpunkt kannst du später auch selbst mit **Histogram** im Schritt Wavelets setzen, siehe [Farbe und Tonwerte](color-and-tones). Die Checkbox wird in der Projektdatei gespeichert.

## Bilder derotieren

Ein Planet dreht sich, während du ihn aufnimmst: Jupiter einmal in etwa 9 Stunden 56 Minuten, das sind 36° pro Stunde, Saturn einmal in 10 Stunden 34 Minuten, Mars einmal in 24 Stunden 37 Minuten. In wenigen Minuten wandern die Details zum Rand der Scheibe hin um mehrere Pixel und verschmieren im Stack, und die Alignpoints können nur den kleinen Verschiebungen des ganzen Frames folgen. **Bilder derotieren** dreht jeden Frame vor dem Stacken auf einen Zeitpunkt zurück, die Mitte der Aufnahme. Details am Rand der Scheibe bleiben dann scharf. Daten vom Teleskop brauchst du dafür nicht.

Das lohnt sich bei Aufnahmen, die länger als ein, zwei Minuten dauern. Dreht sich der Planet in den behaltenen Frames um weniger als 1°, zeigt das Panel *Zu kurz, um etwas auszumachen*, und das Ergebnis ändert sich kaum.

Die Checkbox bleibt so, wie du sie gesetzt hast, wenn du eine andere Aufnahme öffnest; Planet und Startzeit werden für die neue Datei neu vorgeschlagen.

Die Einstellungen, die unter der Checkbox erscheinen, wenn sie an ist:

| Einstellung | Was sie ist |
|---|---|
| Planet | Jupiter, Saturn oder Mars. Siderea Planets schlägt den Planeten vor, wenn sein Name im Dateinamen steht. Er bestimmt, wie schnell sich der Planet dreht und wie stark er abgeplattet ist |
| Startzeit | Wann der erste Frame aufgenommen wurde. Füll jeden Teil des Feldes aus, Datum und Uhrzeit; der Wert zählt, sobald er vollständig ist. Fehlt er, bricht Stacken ab und fordert dich auf, ihn hier einzugeben. Gefragt wird nur, wenn die Datei keine Zeit für jeden Frame enthält (die meisten AVI-Videos; SER-Dateien aus den meisten Aufnahmeprogrammen haben die Zeiten, und das Feld bleibt weg). Das Feld zeigt die Zeit deines Computers; darunter siehst du dieselbe Zeit in UTC. Der Vorschlag ist der Zeitpunkt, an dem die Datei zuletzt gespeichert wurde, minus der Länge der Aufnahme, und die Zeile sagt das auch: Prüf ihn. Es kommt nur auf das Datum und die Uhrzeit auf wenige Minuten genau an, denn sie bestimmen, wie die Achse des Planeten zur Erde geneigt ist. Bei mehreren Videos ist es der Start des ersten; die Pausen dazwischen zählen von selbst, siehe [Eine Aufnahme auswählen](select-a-recording). |
| Kamerawinkel (°) | 0, wenn Himmelsnord in deinem Bild oben ist (Osten ist dann links). Hast du die Kamera gedreht, gib an, wie weit, in Grad gegen den Uhrzeigersinn auf dem Bildschirm |
| Gespiegeltes Bild | An, wenn dein Bild seitenverkehrt ist, wie es ein einzelner Spiegel im Strahlengang erzeugt: Osten liegt rechts, wenn Norden oben ist. Falsche Einstellungen drehen den Planeten in die falsche Richtung und machen den Stack schlechter, prüf deshalb den Umriss (unten) |

Unter den Einstellungen steht eine Zeile wie *Dauer 3 min 12 s · Rotation 5,8°*: die Zeit vom ersten bis zum letzten behaltenen Frame und wie weit sich der Planet in dieser Zeit dreht.

Im Schritt Stack zeigt das Bild den Referenzframe mit einem orangefarbenen Umriss: den Planeten, wie Siderea Planets ihn vermessen hat, einen gestrichelten Umriss für den Außenrand der Saturnringe und ein **N** dort, wohin der Nordpol des Planeten zeigt. Sitzt der Umriss nicht auf dem Planeten oder zeigt das **N** in die falsche Richtung, korrigiere den Planeten, den Kamerawinkel oder die Einstellung zum Spiegel.

So funktioniert es: Der Planet wird im Referenzframe vermessen (Mittelpunkt und Radius, vom Rand der Scheibe aus; ein nicht voller Mars oder die Ringe des Saturn stören dabei nicht). Neigung und Richtung seiner Achse am Himmel werden aus Datum und Uhrzeit berechnet, auf etwa ein Grad genau. Jedes Pixel der Scheibe wird auf die Oberfläche der abgeplatteten Kugel zurückverfolgt, um die Rotation zwischen dem Zeitpunkt des Frames und der Mitte der Aufnahme gedreht und an dieser Stelle aus dem Frame gelesen. Pixel außerhalb der Scheibe bleiben, wie sie sind. Die Saturnringe ändern sich nicht, wenn der Planet sich dreht; wo sie vor der Kugel vorbeilaufen, wird deshalb nichts verschoben.

Gut zu wissen:

- Der erste und der letzte Frame einer langen Aufnahme werden am stärksten gedreht. Für ein Detail, das gerade erst über den Rand der Scheibe gekommen ist, gibt es nichts zu lesen; die Pixel am Rand bleiben, wie sie sind.
- Wolken, die gegenüber der Oberfläche driften (Wind), und die Schatten der Ringe werden nicht berücksichtigt.
- Der vermessene Planet muss im Referenzframe ganz im Bild liegen. Nimm den schärfsten Frame als Referenz (*Zum besten Frame*).
- **Ausgerichtetes Video speichern…** und **Gemitteltes Video speichern…** derotieren nicht.
- Die Einstellungen werden in der Projektdatei in einem eigenen Abschnitt gespeichert.

## Checkboxen im Menü Anzeigen

In diesem Schritt enthält **Anzeigen ▾** oben rechts am Bild: Ganzes Bild anzeigen · Alignpoints anzeigen (zeigt die Karte *Alignpoints für das Stacking* mit einer Checkbox pro Punkt) · Stack-Diagramm anzeigen · Stack-Liste anzeigen. Ganzes Bild anzeigen, Stack-Diagramm anzeigen und Stack-Liste anzeigen sind **Noch nicht verfügbar**: Sie stehen im Menü unter einer Überschrift dieses Namens und lassen sich nicht wählen.

## AVI erstellen

Unter **Erweitert** im Schritt Stack. Speichert die ausgerichteten Frames als Video, zum Beispiel für Animationen oder andere Software. Das Video wird immer unkomprimiert geschrieben, in der Größe des Referenzframes.

| Einstellung | Standard |
|---|---|
| Bildrate (fps) | 25 |
| Nach Qualität sortieren (ausgerichtetes Video) | aus |
| Mittelwert aus … Frames (gemitteltes Video) | 5 |

**Ausgerichtetes Video speichern…** schreibt die Frames, die nach Beste Frames bleiben, als Video, **Gemitteltes Video speichern…** einen gleitenden Mittelwert über mehrere von ihnen. Beide beschreibt die Seite [Speichern und exportieren](save-and-export). Sie setzen voraus, dass der Schritt Align erledigt ist.
