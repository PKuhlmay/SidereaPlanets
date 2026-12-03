---
title: Wavelets in der Praxis
group: Bearbeitung
order: 40.5
---
# Wavelets in der Praxis

Ein Durchgang durch den Schritt Wavelets mit Beispielwerten: was jedes Feld tut, wie du gute Werte für deinen eigenen Stack findest und was du tun kannst, wenn etwas falsch aussieht. Die vollständige Liste der Bedienelemente steht unter [Schärfen mit Wavelets](wavelet-sharpening); Wörter, die du nicht kennst, stehen im [Glossar](glossary).

> Die Werte unten sind **Startpunkte**, keine Regeln. Jede Aufnahme ist anders: Rauschen, Schärfe des Stacks und Größe des Planeten verändern, was gut aussieht. Beurteile das Ergebnis mit dem Auge in der Vorschau bei 100 % Zoom.

## Was die Layer enthalten

Der Stack wird nach der Größe der Strukturen in sechs Layer zerlegt. Mit den Startwerten (Layer-Abstufung Linear) ungefähr so:

| Layer | Was er enthält | Anheben, um … |
|---|---|---|
| 1 | Die feinsten Details und das feinste Korn des Bildes | Kleine Details und Kanten schärfer zu machen |
| 2 | Feine Details, die Kanten kleiner Zeichnungen | Zeichnungen schärfer zu machen |
| 3 | Mittlere Strukturen: die Kanten von Wolkenbändern, kleine Flecken, Krater | Bänder und den Kontrast darin hervorzuholen |
| 4 bis 6 | Grobe Strukturen: breite Bänder, Verläufe, das Leuchten nahe dem Scheibenrand | Selten nötig. Anheben gibt mehr lokalen Kontrast und kann hart wirken |

Layer 1 enthält das feinste Rauschen. Die Layer 2 bis 6 enthalten nur Strukturen ihrer eigenen Größe, du kannst Layer 2 und 3 also anheben, ohne das Korn zu verstärken.

## Was jedes Feld tut

| Feld | Was es tut | Typische Werte |
|---|---|---|
| Checkbox | Aus lässt den Layer, wie er ist, egal was die anderen Felder sagen | An |
| Schieber (die Zahl darunter) | Wie stark der Layer angewendet wird. 1,0 ändert nichts, höher ist schärfer, 0 entfernt den Layer | Layer 1: 3 bis 8. Layer 2 und 3: 1,5 bis 4. Layer 4 bis 6: 1,0 |
| **Entrauschen** | Entfernt schwache Details des Layers, bevor er verstärkt wird. Was schwach ist, wird am Rauschen auf dem Planeten gemessen. 0 ist aus | 0 bis 1,0 bei den Layern 1 bis 3. Über 2 ist der Layer fast leer |
| **Schärfen** | Die Breite der Glättung, die den Layer aus dem Bild herausschneidet: breiter fängt mehr vom feinsten Detail und Rauschen in diesem Layer. Die Stärke ändert es nicht, das tut der Schieber | 0,100 (Start). 0,15 bis 0,20 bei Layer 1, um mehr Rauschen zu fangen |

Was verschiedene Werte für Entrauschen bewirken, gemessen am Jupiter-Teststack: Mit Layer 1 bei Entrauschen 0,25 bleiben 73 % des Layers auf dem Planeten übrig; bei 1,0 sind es 23 %; bei 3,0 bleibt nichts. Verdoppelst du Entrauschen von 1,0 auf 2,0, nimmst du also den größten Teil des Rests weg, geh deshalb in kleinen Schritten vor.

## Ein erster Durchgang, Schritt für Schritt

1. Führe **Stack** aus und öffne den Schritt Wavelets. Lass **Farbe** an. Hat das Bild Farbrauschen, aktiviere zusätzlich **Nur Helligkeit schärfen**: Dann wird nur die Helligkeit geschärft.
2. Sieh dir die Vorschau bei 100 % an. Zeig die Preview Area mit **Preview Area anzeigen**, falls du sie nicht siehst.
3. Hebe den Schieber von **Layer 1** auf etwa 3 an. Die feinsten Details werden schärfer. Hebe ihn Schritt für Schritt an, bis das Korn zu stören beginnt, und geh dann ein Stück zurück.
4. Hebe **Layer 2** auf etwa 2 an, dann **Layer 3** auf etwa 2. Achte auf die Kanten der Wolkenbänder: Sie sollen schärfer werden, nicht härter.
5. Wenn Korn zu sehen ist, nimm es in Layer 1 heraus: Setze **Entrauschen** von Layer 1 auf 0,5 und hebe es an, bis das Korn ruhig ist, feine Zeichnungen aber noch da sind.
6. Vergleiche mit **Vorher** im Schalter **Vorher/Nachher**.
7. Drücke **Alles anwenden**. Es wendet die Werte auf das ganze Bild an und öffnet den Schritt Speichern.

## Beispielwerte

| Fall | Layer 1 | Layer 2 | Layer 3 | Layer 4 bis 6 | Entrauschen (Layer 1) | Schärfen (Layer 1) |
|---|---|---|---|---|---|---|
| Sanfter Start, jeder Planet | 3,0 | 2,0 | 1,5 | 1,0 | 0 | 0,100 |
| Scharfer Stack eines großen Planeten, etwa Jupiter | 6,0 | 3,0 | 3,0 | 1,0 | 0 bis 0,5 | 0,100 |
| Kleiner Planet, etwa Saturn | 6,0 | 3,0 | 3,0 | 1,0 | 0,5 bis 1,0 | 0,100 |
| Körniger Stack | 6,0 | 2,5 | 2,0 | 1,0 | 1,0 | 0,200 |

Alles, was nicht genannt ist, bleibt auf dem Startwert (Entrauschen 0, Schärfen 0,100, Schieber 1,0). Mit den Layern 1 bis 3 bei 6,0, 3,0 und 3,0 sieht der Planet auf beiden Testaufnahmen (Jupiter und Saturn) deutlich schärfer aus als der Stack, aber nicht hart; nimm das als Referenz, wenn du andere Werte ausprobierst.

## Rauschen herausnehmen

Es gibt drei Werkzeuge. Nutze die ersten beiden vor **Alles anwenden**, das dritte danach:

- **Entrauschen eines Layers.** Entfernt, was in diesem Layer schwach ist, bevor der Layer angehoben wird. Am besten für die Layer 1 und 2.
- **Schärfen von Layer 1.** Hebe es von 0,10 auf 0,15 und dann 0,20 an (mit Standard endet das Feld bei 0,16) und zieh den Schieber von Layer 1 ein Stück herunter: Jetzt steckt mehr vom Korn in Layer 1, es verschwindet also mit ihm. Der Preis ist ein wenig weniger vom feinsten Detail.
- **Entrauschen (%) auf der Karte Entrauschen/Deringing** (Anpassungen, siehe [Farbe und Tonwerte](color-and-tones)). Wirkt auf das fertige Bild und erreicht auch Korn von wenigen Pixeln Breite, das das Anheben der Layer 2 und 3 übrig lassen kann. Ein Wert um 40 % ist ein guter Start.

## Wenn etwas falsch aussieht

| Was du siehst | Was du tun kannst |
|---|---|
| Körniger, verrauschter Planet | Layer 1 senken, Entrauschen von Layer 1 auf 0,5 bis 1,0 setzen oder Schärfen von Layer 1 auf 0,15 bis 0,20 anheben (mit Standard höchstens 0,16). Dann Entrauschen (%) auf der Karte bei etwa 40 % |
| Fleckige Oberfläche | Layer 3 senken oder Entrauschen (%) auf der Karte nutzen |
| Dunkler oder heller Ring um den Planeten | Die Layer 1 und 2 senken, dann **Deringing** auf der Karte Entrauschen/Deringing nutzen |
| Wirkt glatt wie Plastik, feine Zeichnungen weg | Entrauschen ist zu hoch: senken, oder Entrauschen (%) auf der Karte senken |
| Nichts ändert sich | Das Checkbox des Layers ist aus, sein Schieber steht noch auf 1,0 oder Schärfen ist 0 (dann ist der Layer leer) |
| Farben wirken verrauscht | **Nur Helligkeit schärfen** aktivieren |

## Erweiterte Einstellungen in Kürze

Unter **Erweitert** kannst du ändern, wie die Layer geschnitten werden. Die Standardwerte sind für die meisten Stacks eine gute Wahl:

- **Layer-Abstufung**: Linear (die Layer wachsen gleichmäßig) oder Dyadisch (jeder Layer verdoppelt sich). Dyadisch macht die Layer 5 und 6 viel gröber.
- **Wavelet-Filter**: Gauß (Standard) oder Standard (eine andere Glättung). Gauß behält das feinste Korn in Layer 1, wodurch Entrauschen dort wirksam ist.
- **Größe des ersten Layers** und **Größenschritt**: die Größe von Layer 1 und wie stark jeder weitere Layer wächst.

Werte, die dir gefallen, kannst du mit **Schema speichern…** aufbewahren und mit **Schema laden…** wieder verwenden, siehe [Schärfen mit Wavelets](wavelet-sharpening).
