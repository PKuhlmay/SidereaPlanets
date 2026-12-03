---
title: Schärfen mit Wavelets
group: Bearbeitung
order: 40
---
# Schärfen mit Wavelets

Der Schritt Wavelets holt feine Details aus dem gestackten Bild heraus. Er zerlegt das Bild in sechs Layer, von den feinsten Strukturen (Layer 1) bis zu gröberen (Layer 6), und lässt dich jeden Layer einzeln verstärken oder abschwächen. Das ist der Schritt, der aus einem weichen Stack einen scharfen Planeten macht. Ein Begriff ist neu? Schau ins [Glossar](glossary).

> Neu beim Schritt Wavelets? [Wavelets in der Praxis](wavelets-in-practice) führt mit Beispielwerten hindurch.

> Braucht ein gestacktes Bild, funktioniert also, sobald der Schritt Stack gelaufen ist. Die Buttons des Schritts beschreibt [Wavelets und Speichern](step-wavelets-save).

## Die sechs Layer

Jeder Layer hat einen Schieber von −5,0 bis 100,0. Der Wert des Schiebers ist ein Faktor für diesen Layer:

| Schieber | Wirkung |
|---|---|
| 1,0 | Der Layer bleibt, wie er ist. Das ist der Startwert, ein frisches Bild wird also nicht verändert |
| Über 1,0 | Die Details des Layers werden stärker, das Bild wirkt schärfer |
| Zwischen 0 und 1,0 | Die Details werden schwächer |
| 0 | Der Layer wird entfernt |
| Unter 0 | Der Layer wird invertiert. Selten sinnvoll |

Fang mit den Layern 1 bis 3 an und zieh sie in kleinen Schritten hoch. Zu viel auf Layer 1 lässt mit den Details auch das Rauschen des Bildes wachsen.

Mit dem Gauß-Filter (Standard) enthält Layer 1 die feinsten Strukturen und das feinste Rauschen. Jeder der Layer 2 bis 6 enthält die Strukturen seiner eigenen Größe und trägt nur wenig vom feinsten Pixelrauschen (ab Layer 3 fast keines). Du kannst Layer 2 und 3 also für mittlere Strukturen wie Wolkenbänder anheben, ohne dass viel Rauschen dazukommt.

## Was du einstellen kannst

Die Layer stehen oben im Schritt. Die Gruppe *Wavelet-Einstellungen* mit **Layer-Abstufung**, **Wavelet-Filter**, **Größe des ersten Layers**, **Größenschritt**, **Automatisch alles anwenden**, **Layer-Werte für neuen Stack behalten** und **Alle Schieber gemeinsam bewegen** steht unter **Erweitert**.

| Element | Was es tut | Startwert |
|---|---|---|
| Checkbox eines Layers | Aus lässt den Layer unberührt, egal was sein Schieber sagt | An |
| Schieber | Stärke des Layers. Sein Wert steht als Text rechts neben dem Schieber. Der Button **Vorschau** des Layers (ein Auge) ist **Noch nicht verfügbar** | 1,0 |
| **Entrauschen** | Entfernt schwache Details des Layers, bevor er verstärkt wird. Was als schwach gilt, wird am Rauschen auf dem Planeten selbst beurteilt, nicht am dunklen Himmel drumherum, deshalb wirkt derselbe Wert auf einem großen und auf einem kleinen Planeten gleich (ein winziger Planet unter etwa 0,1 % des Bildes wird am ganzen Bild beurteilt). 0 ist aus | 0,00 |
| **Schärfen** | Breite der Glättung, die diesen Layer aus dem Bild herausschneidet. Größer fängt mehr von der feinsten Struktur und vom Rauschen in diesem Layer. 0 glättet nichts: Der Layer ist leer und sein Schieber tut nichts. Das Feld hält bei 0,5 mit dem Gauß-Filter und bei 0,16 mit Standard an; ein größerer Wert änderte nichts mehr. Die Stärke legt allein der Schieber fest | 0,100 |
| **Layer-Abstufung** | Wie die Layer in der Größe wachsen: Linear (gleichmäßig) oder Dyadisch (2^n: Verdopplung von Layer zu Layer) | Linear |
| **Wavelet-Filter** | Die Glättung, aus der die Layer gebildet werden: Standard (B3-Spline) oder Gauß | Gauß |
| **Größe des ersten Layers**, **Größenschritt** | Größe des feinsten Layers und wie stark jeder weitere Layer wächst | 1 und 0 |
| **Wavelets zurücksetzen** | Ein Link neben der Überschrift der Layer. Setzt alles auf die Startwerte zurück | |

Werte außerhalb des Bereichs der Schieber werden auf diesen Bereich zurückgesetzt. Entrauschen nimmt 0 bis 100. Schärfen nimmt 0 bis zur oben genannten Grenze des Filters; ein Projekt oder Schema mit einem größeren Wert wird beim Öffnen darauf zurückgesetzt. Wechselt der Filter von Gauß auf Standard, werden Schärfen-Werte über 0,16 auf 0,16 gekürzt; beim Zurückwechseln auf Gauß bleiben sie bei 0,16.

## Rauschen mit Layer 1 herausnehmen

Das feinste Rauschen steckt vor allem in Layer 1. Um mehr davon herauszunehmen, hebe **Schärfen** von Layer 1 von 0,10 auf 0,15 und dann auf 0,20 an (mit Standard endet das Feld bei 0,16) und zieh den Schieber von Layer 1 nach unten; bei 0 wird der Layer ganz entfernt. Je größer Schärfen ist, desto mehr Rauschen landet in Layer 1 und geht mit ihm, aber auch desto mehr vom feinsten Detail. Prüf das Ergebnis in der Vorschau.

## Ein etwas dunkleres Bild

Auch wenn jeder Schieber auf 1,0 steht, macht **Alles anwenden** das Bild ein wenig dunkler, in den Mitteltönen um etwa ein Prozent: Das Ergebnis läuft durch eine feste Tonwertkurve. Die Vorschau zeigt die Kurve ebenfalls, ebenso das gespeicherte Bild. **Vorher** (im Schalter **Vorher/Nachher**) zeigt den Stack ohne sie.

## Farbe und Nur Helligkeit schärfen

Die beiden Checkboxen **Farbe** und **Nur Helligkeit schärfen** legen fest, wie mit Farbe umgegangen wird, in der Vorschau und bei **Alles anwenden**. Sie stehen oben im Schritt Wavelets, über den Layern:

| Farbe | Nur Helligkeit schärfen | Ergebnis |
|---|---|---|
| An | Aus | Rot, Grün und Blau werden jeweils für sich geschärft |
| An | An | Nur die Helligkeit wird geschärft. Farbton und Sättigung bleiben wie im Stack, so wächst das Farbrauschen nicht mit den Details |
| Aus | | Das Bild wird zuerst in Grau umgewandelt, und das Ergebnis ist ein Graustufenbild |

*Nur Helligkeit schärfen* zählt nur zusammen mit Farbe. Bei Graustufen-Aufnahmen, bei denen sich nichts ändert, sind beide ausgegraut.

## Vorschau aktualisieren und Alles anwenden

Ein bewegter Schieber aktualisiert die Vorschau sofort. Berechnet wird nur die *Preview Area*, standardmäßig ein Quadrat von 512×512 Pixeln, das du unter Einstellungen > Preview Area ändern und mit **Preview Area anzeigen** einblenden kannst. Die Statusleiste sagt, wie lange die letzte Vorschau gedauert hat, zum Beispiel *Vorschau in 85 ms berechnet*. Die Vorschau läuft nur im Schritt Wavelets: Wenn du Speichern öffnest oder nach **Alles anwenden** mit denselben Werten zu Wavelets zurückkommst, bleibt das Bild aus **Alles anwenden**, wie es ist. So bleibt die Vorschau schnell, auch bei großen Bildern. Die Fläche wird mit einem kleinen Rand drumherum berechnet, deshalb entspricht das, was du siehst, dem späteren Aussehen des ganzen Bildes.

**Vorschau aktualisieren** berechnet die Preview Area mit den aktuellen Einstellungen noch einmal. **Alles anwenden**, der Button unten im Schritt, wendet die Einstellungen auf das ganze Bild an und öffnet den Schritt Speichern (du kannst den Lauf abbrechen oder anhalten, siehe [Fortschritt, Abbrechen und Pause](progress-cancel-pause)); danach zeigt ein bewegter Schieber wieder die Vorschau der Fläche auf dem gestackten Bild. **Vorher** im Schalter **Vorher/Nachher** zeigt zum Vergleich das gestackte Bild ganz ohne Änderung.

> Mit Entrauschen verwenden die Vorschau und **Alles anwenden** denselben Rauschwert, die Vorschau zeigt also, was **Alles anwenden** ergibt.

## Automatisch alles anwenden, Layer-Werte behalten und Schieber gemeinsam bewegen

Diese drei Checkboxen stehen unter **Erweitert**, in der Gruppe *Wavelet-Einstellungen*:

| Checkbox | Was sie tut |
|---|---|
| Automatisch alles anwenden | Sobald du die Schieber etwa eine halbe Sekunde lang nicht mehr bewegst, läuft **Alles anwenden** von selbst |
| Layer-Werte für neuen Stack behalten | Behält die Layer-Werte, wenn ein neues gestacktes Bild kommt. Ohne sie gehen die Layer auf ihre Startwerte zurück. Layer-Werte aus einer Projektdatei bleiben für das erste gestackte Bild nach **Projekt öffnen…** in jedem Fall erhalten |
| Alle Schieber gemeinsam bewegen | Wird ein Schieber bewegt, verschieben sich alle sechs um denselben Betrag |

## Wavelet-Schemata

**Schema speichern…** und **Schema laden…** fragen nach einer Datei und speichern bzw. lesen die Einstellungen des Panels. Ein Wavelet-Schema ist eine kleine `.rwv`-Datei, so kannst du einmal erstellte Schemata in jeder späteren Sitzung wiederverwenden. Die Statusleiste meldet dann *Schema gespeichert* oder *Schema geladen* mit dem Dateinamen, oder den Fehler, wenn die Datei nicht geschrieben oder gelesen werden konnte. Nach **Schema laden…** wird die Vorschau mit den neuen Werten berechnet, und die Meldung bleibt stehen. Die Liste *Gespeicherte Schemata* ist **Noch nicht verfügbar**.

## Was heute funktioniert

| Teil | Stand |
|---|---|
| Sechs Layer mit Stärke, Entrauschen und Schärfen, Layer-Abstufung Linear und Dyadisch, beide Filter | Funktioniert |
| Vorschau der Preview Area, **Vorschau aktualisieren**, **Alles anwenden** und **Vorher/Nachher** | Funktioniert |
| **Farbe** und **Nur Helligkeit schärfen** in der Vorschau und bei **Alles anwenden** | Funktioniert |
| **Schema speichern…** und **Schema laden…** | Funktioniert |
| Liste **Gespeicherte Schemata** | **Noch nicht verfügbar** |
| Button **Vorschau** eines Layers | Abgeblendet: **Noch nicht verfügbar** |
| **Mit Bearbeitetem neu ausrichten** | Abgeblendet: **Noch nicht verfügbar** |
| **Neu stacken** | Abgeblendet: **Noch nicht verfügbar** |
