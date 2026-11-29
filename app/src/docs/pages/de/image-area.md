---
title: Der Bildbereich
group: Das Fenster bedienen
order: 4
---
# Der Bildbereich

Das Bild liegt auf dunklem Hintergrund in der Mitte des Fensters. Es zeigt den Frame, auf dem du gerade bist (Schritte Alignpoints, Align, Beste Frames und, solange es noch keinen Stack gibt, Stack), das gestackte Bild (Stack, nach dem Stacken) und das geschärfte Bild (Wavelets und Speichern). Oben links sagt eine Beschriftung, welches es ist: *Frame 3 von 10*, *Stack aus 8 Frames* oder *Geschärfter Stack*. Bevor eine Aufnahme offen ist, steht im Bereich *Wähle eine Aufnahme oder zieh ein Video oder Bilder hierher*; gibt es noch nichts zu zeigen, steht dort *Noch kein Bild zum Anzeigen*.

## Menü Anzeigen

Am Mac findest du dieselben Häkchen in der Menüleiste unter **Darstellung ▸ Bildanzeige**.

**Anzeigen ▾** oben rechts am Bild enthält die Checkboxen, die festlegen, was auf dem Bild zu sehen ist. Welche es sind, hängt vom Schritt ab:

| Schritte | Checkboxen |
|---|---|
| Alignpoints, Align, Beste Frames | Ganzes Bild anzeigen · Bereich anzeigen · Alignpoints anzeigen (an) · Align-Daten anzeigen · Frame-Liste anzeigen · Qualitätsdiagramm anzeigen · Vorfilter anzeigen |
| Stack | Ganzes Bild anzeigen · Alignpoints anzeigen · Stack-Diagramm anzeigen · Stack-Liste anzeigen |
| Wavelets, Speichern | Ganzes Bild anzeigen · Alignpoints anzeigen · Preview Area anzeigen |
| Öffnen | Kein Menü |

**Ganzes Bild anzeigen**, **Align-Daten anzeigen**, **Vorfilter anzeigen**, **Stack-Diagramm anzeigen** und **Stack-Liste anzeigen** sind **Noch nicht verfügbar**: Sie stehen am Ende des Menüs unter einer Überschrift dieses Namens und lassen sich nicht wählen. **Bereich anzeigen** ist gesperrt, bis du einen Bereich gezeichnet hast.

Im Schritt Wavelets sitzt **Anpassen ›** links neben **Anzeigen ▾**. Es blendet das Panel Anpassungen rechts aus und ein; das Bild nutzt dann den frei werdenden Platz.

## Zoomen und verschieben

| Aktion | So geht's |
|---|---|
| Zoomen | Mausrad, oder **−** und **+** in der Zoomleiste. Das Mausrad zoomt um den Mauszeiger. Am Mac: auf dem Trackpad mit zwei Fingern aufziehen oder zusammenziehen, oder **⌥** bzw. **⌘** halten und scrollen, um die Finger oder den Zeiger herum zu zoomen; **⌘+** und **⌘-** im Menü **Darstellung** (Windows und Linux: **Ctrl+Plus** und **Ctrl+Minus**) zoomen um die Mitte. Ein Mausrad ohne Taste zoomt am Mac nicht |
| Verschieben | Bild ziehen. Am Mac verschiebt es auch das Scrollen mit zwei Fingern |
| Einpassen | **Einpassen** in der Zoomleiste zeigt das ganze Bild (**⌘0**, Windows und Linux **Ctrl+0**) |
| 100% | Klick auf die Skala in der Zoomleiste (**⌘1**, Windows und Linux **Ctrl+1**). Sie zeigt den Zoom in Prozent der Bildpixel |
| Einpassen oder 100% | Doppelklick ins Bild (auf dem Trackpad Doppeltippen mit einem Finger): Aus der eingepassten Ansicht zoomt er um den Zeiger auf 100 %, aus jedem anderen Zoom passt er das Bild wieder ein. Nicht, während du einen Bereich zeichnest oder das Zuschnittrechteck bearbeitest |

Der Mauszeiger zeigt, was ein Ziehen bewirkt: eine offene Hand über dem Bild (eine geschlossene, während du es verschiebst), ein Fadenkreuz, während du einen Bereich oder ein Zuschnittrechteck zeichnest, und am Zuschnittrechteck den Größenpfeil der Kante oder Ecke unter dem Zeiger. Wo kein Bild ist, bleibt der Zeiger ein Pfeil.

Eine Aufnahme startet eingepasst und folgt der Fenstergröße, bis du zoomst oder verschiebst (ein Klick ins Bild ohne Ziehen zählt nicht). Jedes Mal, wenn du zu einem anderen Schritt wechselst, wird das Bild neu eingepasst, weil sich der Platz drumherum von Schritt zu Schritt ändert. Ab 200 % werden einzelne Pixel als Quadrate dargestellt.

## Gespiegelte und gedrehte Bilder

Mit **Spiegeln und Drehen** (Panel Anpassungen) zeigen die Schritte Wavelets und Speichern das Bild so gespiegelt und gedreht, wie es gespeichert wird; ein freier Winkel vergrößert die Bildfläche, mit schwarzen Ecken, sofern **Passend zuschneiden** nicht an ist, und das Bild wird wieder in den Bereich eingepasst. Die Markierungen, die zum Stack gehören, also Alignpoints und Preview Area, werden auf einem solchen Bild nicht gezeichnet. **Vorher/Nachher** und **Vergleichsansicht** zeigen den Stack auf dieselbe Weise gespiegelt und gedreht. **Bildgröße ändern** verändert das Bild im Bereich nicht, siehe [Farbe und Tonwerte](color-and-tones).

## Vorher und nachher

In den Schritten Wavelets und Speichern hat die Zoomleiste einen Schalter **Vorher/Nachher**. In der Stellung *Vorher* zeigt das Fenster den Stack so, wie er vor dem Schärfen war; schalte zurück, um das geschärfte Bild zu sehen. Die beiden Ansichten unterscheiden sich, sobald du **Vorschau aktualisieren** oder **Alles anwenden** gedrückt hast. Um beide gleichzeitig zu sehen, drück **Vergleichsansicht** im Panel Anpassungen: Ein Trenner teilt das Bild, links der Stack, rechts das Ergebnis, siehe [Farbe und Tonwerte](color-and-tones). Ein Druck auf **Vorher/Nachher** beendet die Vergleichsansicht.

## Markierungen auf dem Bild

| Markierung | Wann |
|---|---|
| Rote Punkte | Alignpoints nach Alignpoints setzen, mit **Alignpoints anzeigen** im Menü Anzeigen |
| Gelbe Ringe mit grünem Strich | Alignpoints nach Beste Frames behalten, mit **Alignpoints anzeigen** (Stack, Wavelets, Speichern). Der Strich zeigt die Verschiebung des Punkts, vergrößert |
| Gestricheltes bernsteinfarbenes Quadrat | Die Preview Area in den Schritten Wavelets und Speichern, mit **Preview Area anzeigen**. Ihre Größe kommt aus **Einstellungen ▸ Preview Area** |

Die Markierungen bewegen und zoomen mit dem Bild.

## Karten über dem Bild

Frame-Liste, Qualitätsdiagramm und Alignpoints für das Stacking sind kleine Karten in der oberen rechten Ecke des Bildes, unter dem Button **Anzeigen ▾**, untereinander. Eine Karte ist zu sehen, solange ihr Häkchen im Menü Anzeigen gesetzt ist. Das Kreuz in der Karte entfernt das Häkchen. Karten lassen sich nicht verschieben.

## Position

In den Schritten Wavelets und Speichern zeigt die Statusleiste das Pixel unter dem Mauszeiger, zum Beispiel `X=200 Y=201 Stack=10`.
