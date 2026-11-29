---
title: Fortschritt, Abbrechen und Pause
group: Das Fenster bedienen
order: 9
---
# Fortschritt, Abbrechen und Pause

Ausrichten, Stacken und Alles anwenden können eine Weile dauern. Solange eines davon läuft, zeigt das Fenster, wie weit es ist, und du kannst es anhalten.

## Während ein Schritt läuft

| Wo | Was du siehst |
|---|---|
| Statusleiste, erstes Feld | Ein Fortschrittsbalken mit dem erledigten Anteil in Prozent. Ist der Schritt vorbei, ist er wieder leer – egal, ob er fertig wurde, abgebrochen wurde oder fehlgeschlagen ist |
| Statusleiste, zweites Feld | Was gerade passiert, zum Beispiel *Frame wird ausgerichtet: 4* |
| Statusleiste, letztes Feld | *Vergangen* und *Verbleibend* |
| Fenstertitel | Schritt und Prozent, zum Beispiel `Siderea Planets · Ausrichten 40%` |
| Schrittleiste | Kein Schritt lässt sich öffnen |
| Button unten im Schrittbereich | Gesperrt. Nur **Abbrechen** ist hervorgehoben |

## Abbrechen und Pause

**Abbrechen** wird bernsteinfarben, solange ein Schritt läuft, und hält ihn an (**⌘.**, unter Windows und Linux **Ctrl+.**); die Statusleiste meldet dann *Abgebrochen*. **Pause** (**⌘P**, unter Windows und Linux **Ctrl+P**) unterbricht den Schritt und heißt **Fortsetzen**, bis du erneut drückst; während der Pause läuft die vergangene Zeit nicht weiter. Außerhalb eines Schritts sind beide Buttons gesperrt.

## Meldungen

Das dritte Feld der Statusleiste zeigt das Ergebnis des letzten Schritts, zum Beispiel *Ausrichtung abgeschlossen*. Auch ein Problem erscheint dort, in der Form *‹Schritt› fehlgeschlagen: ‹Grund›*, zum Beispiel *Ausrichten fehlgeschlagen: …*. Ein Bedienelement, dessen Funktion noch nicht gebaut ist, ist abgeblendet und zeigt im Tooltip *Noch nicht verfügbar*.

Endet ein Lauf erfolgreich, öffnet sich der nächste Schritt von selbst. Brichst du ab, bleibt der Schritt, wo er ist.

## Alles anwenden und Vorschau aktualisieren

**Alles anwenden** (Schritt Wavelets) lässt sich wie Ausrichten und Stacken abbrechen und pausieren. Es arbeitet Layer für Layer und prüft zwischen zwei Layern, deshalb greifen **Abbrechen** und **Pause** erst nach dem Layer, der gerade berechnet wird; bei einem großen Bild ist das ein kurzer Moment. Der Fortschrittsbalken zählt die Layer. Ein abgebrochenes **Alles anwenden** ändert nichts: Das Bild behält das Ergebnis des vorigen Laufs, und **Bild speichern** schreibt weiterhin dieses, kein halbfertiges Ergebnis.

**Vorschau aktualisieren** berechnet nur die Preview Area. Das dauert den Bruchteil einer Sekunde, deshalb wird es nicht mittendrin angehalten. **Abbrechen** verwirft das Ergebnis, wenn es eintrifft, und das Bild bleibt, wie es war.
