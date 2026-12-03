---
title: Wavelets und Speichern
group: Das Fenster bedienen
order: 7
---
# Wavelets und Speichern

Schritte 6 und 7: feine Details im gestackten Bild herausholen und das Ergebnis dann in eine Datei schreiben. Der Schritt Wavelets öffnet sich nach **Stacken**. Ein Begriff ist neu? Schau ins [Glossar](glossary).

## Buttons

| Button | Wo | Was er tut | Stand |
|---|---|---|---|
| Alles anwenden | Wavelets, unten im Panel | Wendet die Einstellungen auf das ganze Bild an. Danach öffnet sich der Schritt Speichern | Funktioniert, mit Fortschrittsanzeige; **Abbrechen** und **Pause** wirken, siehe [Fortschritt, Abbrechen und Pause](progress-cancel-pause) |
| Vorschau aktualisieren | Wavelets, links neben Alles anwenden | Berechnet die Preview Area mit den aktuellen Einstellungen. Er frischt nur die Vorschau auf: Was **Bild speichern** schreibt, ist das Ergebnis von **Alles anwenden** mit denselben Einstellungen | Funktioniert. **Abbrechen** verwirft das Ergebnis |
| Bild speichern | Speichern, unten im Panel | Speichert das geschärfte Bild mit den aktuellen Einstellungen und den Werten für Farbe und Tonwerte; führt zuerst **Alles anwenden** aus, wenn sich die Einstellungen seit dem letzten Mal geändert haben (siehe [Speichern und exportieren](save-and-export)) | Funktioniert |
| Mit Bearbeitetem neu ausrichten | Wavelets, unter Erweitert | Richtet erneut aus, mit dem geschärften Bild | Abgeblendet: Noch nicht verfügbar |
| Neu stacken | Wavelets, unter Erweitert | Stackt erneut | Abgeblendet: Noch nicht verfügbar |
| Anpassen › | Oben im Bildbereich | Blendet das Panel Anpassungen rechts ein oder aus | Funktioniert |
| Spiegeln und Drehen | Panel Anpassungen | Öffnet eine Karte, die das Bild spiegelt und um 90° oder einen beliebigen Winkel dreht, siehe [Farbe und Tonwerte](color-and-tones) | Funktioniert |
| Bildgröße ändern | Panel Anpassungen | Öffnet eine Karte, die das gespeicherte Bild um einen Prozentsatz oder auf eine Größe in Pixeln skaliert, siehe [Farbe und Tonwerte](color-and-tones) | Funktioniert |
| Zuschneiden | Panel Anpassungen | Öffnet das Zuschneiden: Wähle den Teil des Bildes, der gespeichert wird, siehe [Vor dem Speichern zuschneiden](save-and-export) | Funktioniert |
| Zuschneiden… | Speichern, im Panel | Dasselbe Werkzeug zum Zuschneiden | Funktioniert |

Speichern geht, sobald es einen Stack gibt: Ist **Alles anwenden** für die aktuellen Werte noch nicht gelaufen, führt **Bild speichern** es zuerst aus. Die Einstellungen des Schritts Wavelets werden in der Projektdatei gespeichert, siehe [Speichern und exportieren](save-and-export).

## Einstellungen im Schritt Wavelets

Zuerst siehst du die Checkboxen **Farbe** und **Nur Helligkeit schärfen** und die sechs Layer; der Rest steht unter **Erweitert**.

Sechs Layer, jeder mit einer Checkbox, **Entrauschen** (0,00), **Schärfen** (0,100) und einem Schieber; Entrauschen nimmt 0 bis 100 und Schärfen 0 bis zur Grenze des Filters (0,5 Gauß, 0,16 Standard), ein Wert außerhalb wird zurückgesetzt; der Wert des Schiebers steht als Text rechts daneben. Der Schieber reicht von −5,0 bis 100,0 und startet bei 1,0. Der Button **Vorschau** eines Layers (ein Auge) ist abgeblendet: **Noch nicht verfügbar**. **Wavelets zurücksetzen**, ein Link neben der Überschrift, setzt alle Layer auf diese Werte zurück.

**Farbe** und **Nur Helligkeit schärfen** legen fest, wie mit Farbe umgegangen wird, siehe [Schärfen mit Wavelets](wavelet-sharpening). Beide sind bei Graustufen-Aufnahmen gesperrt, *Nur Helligkeit schärfen* außerdem ohne Farbe.

| Einstellung unter Erweitert (Gruppe *Wavelet-Einstellungen*) | Standard |
|---|---|
| Automatisch alles anwenden, Layer-Werte für neuen Stack behalten, Alle Schieber gemeinsam bewegen | aus (siehe [Schärfen mit Wavelets](wavelet-sharpening)) |
| Layer-Abstufung | Linear (oder Dyadisch (2^n)) |
| Größe des ersten Layers | 1 |
| Größenschritt | 0 |
| Wavelet-Filter | Gauß (oder Standard) |

Die Vorschau aktualisiert sich, während du einen Schieber bewegst; wie das funktioniert und was jede Einstellung bewirkt, steht auf der Seite [Schärfen mit Wavelets](wavelet-sharpening). **Schema laden…** und **Schema speichern…** (unter Erweitert) öffnen und speichern Wavelet-Schemadateien (`.rwv`). Die Liste *Gespeicherte Schemata* ist **Noch nicht verfügbar**.

## Checkboxen im Menü Anzeigen

In den Schritten Wavelets und Speichern enthält **Anzeigen ▾** oben rechts am Bild: Ganzes Bild anzeigen · Alignpoints anzeigen · Preview Area anzeigen. **Ganzes Bild anzeigen** ist **Noch nicht verfügbar**. **Vorher/Nachher** in der Zoomleiste vergleicht mit dem ungeschärften Stack, siehe [Der Bildbereich](image-area).

## Anpassungen (rechts)

Fünfzehn Buttons in drei Spalten, von Histogram bis Zuschneiden. Histogram, Gamma, Farbmischung, RGB Align, RGB Balance, Entrauschen/Deringing, Maskierung, Spiegeln und Drehen und Bildgröße ändern funktionieren: Jeder schaltet seine eigene Karte über dem Bild ein und aus, siehe [Farbe und Tonwerte](color-and-tones). **Vergleichsansicht** schaltet die geteilte Ansicht von Stack und Ergebnis ein und aus. **Zuschneiden** öffnet das Werkzeug zum Zuschneiden, siehe [Vor dem Speichern zuschneiden](save-and-export). RGB Align und RGB Balance brauchen ein Farbbild und sind bei einer Graustufen-Aufnahme ausgegraut. Die übrigen vier (Vergrößert anzeigen, Stackgröße anzeigen, Wavelet-Filter und Liniendiagramm anzeigen) sind abgeblendet und lassen sich nicht drücken: **Noch nicht verfügbar**.

**Kontrast/Helligkeit** hat zwei Schieber, jeder mit Beschriftung und einem Feld darüber. Kontrast startet bei 100 und Helligkeit bei 0. **Zurücksetzen** stellt beide zurück. **Beibehalten** ist **Noch nicht verfügbar**. **Merken**, **Zurückholen** und **Differenz** halten Bilder fest und vergleichen sie, siehe [Farbe und Tonwerte](color-and-tones); *Gemerktes Bild* ist gesperrt, bis etwas gemerkt ist.

## Speichern

Der Schritt Speichern speichert den geschärften Stack mit deinen Einstellungen für Farbe und Tonwerte. Über **Bild speichern** steht die Gruppe **Zuschneiden** mit **Zuschneiden…**: Es schneidet das Bild beim Speichern auf ein Rechteck zu, siehe [Vor dem Speichern zuschneiden](save-and-export). Die Gruppe **Größe** nennt die Größe der Datei und ob das Bild gespiegelt oder gedreht ist; die Werte stellst du mit **Spiegeln und Drehen** und **Bildgröße ändern** im Schritt Wavelets ein. **Bild speichern** öffnet die Liste der Dateitypen, siehe [Speichern und exportieren](save-and-export). Passt das Ergebnis von **Alles anwenden** nicht zu den aktuellen Werten, sagt das Panel, dass deine letzten Änderungen zuerst auf das ganze Bild angewendet werden (Alles anwenden). Nach dem Speichern zeigt der Schritt den Dateinamen; **Bild speichern** bleibt verfügbar, für einen anderen Dateityp oder einen anderen Ort, und **Andere Aufnahme auswählen…** wirkt wie **Aufnahme auswählen**. Ist **Beim Speichern an Siderea senden** an (nur Mac), schickt die Gruppe **Siderea** jedes gespeicherte Bild an den Siderea Viewer weiter, siehe [Speichern und exportieren](save-and-export).
