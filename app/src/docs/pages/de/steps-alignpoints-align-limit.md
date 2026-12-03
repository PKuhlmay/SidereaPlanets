---
title: Alignpoints, Align und Beste Frames
group: Das Fenster bedienen
order: 5
---
# Alignpoints, Align und Beste Frames

Schritte 2 bis 4: den Planeten in jedem Frame finden, messen, wie weit jeder Frame verschoben werden muss, und die schärfsten behalten. Diese Seite benennt die Teile der drei Schritte; wie sie arbeiten, steht in [Frames ausrichten](align-your-frames) und [Frame-Qualität und Beste Frames](frame-quality-and-limit).

## Die drei Schritte

| Schritt | Button | Was er tut | Danach |
|---|---|---|---|
| 2 Alignpoints | Alignpoints setzen | Setzt Alignpoints auf den angezeigten Frame | Align |
| 3 Align | Ausrichten | Richtet alle Frames an ihnen aus und bewertet, wie scharf jeder Frame ist | Beste Frames |
| 4 Beste Frames | Beste Frames behalten | Behält die schärfsten Frames | Stack |

Die Schritte folgen in dieser Reihenfolge aufeinander: **Ausrichten** geht nach **Alignpoints setzen**, **Beste Frames behalten** nach Align. Jeder Button führt seinen Schritt aus, und der nächste Schritt öffnet sich von selbst. Ein erledigter Schritt trägt ein Häkchen; klick ihn an, um sein Ergebnis wieder zu sehen. Nach einem Lauf zeigt das Panel das Ergebnis in einer Zeile: *82 Punkte* bei Alignpoints, *10 Frames bewertet* bei Align, *8 von 10 Frames behalten* bei Beste Frames. **Alignpoints setzen**, **Ausrichten** und **Beste Frames behalten** bleiben verfügbar, sobald sie einmal gelaufen sind, auch nach Stack und Wavelets; das Panel bietet dann **Alignpoints neu setzen**, **Neu ausrichten** oder **Beste Frames neu wählen** an. Ein erneuter Lauf verwirft, was auf dem alten Ergebnis aufgebaut war: bei Alignpoints setzen und Ausrichten die Auswahl der Frames, den Stack, das geschärfte Bild und die Farbanpassung, bei Beste Frames behalten den Stack. Siehe [Frames ausrichten](align-your-frames).

## Einstellungen im Schritt-Panel

| Schritt | Was du zuerst siehst | Unter Erweitert |
|---|---|---|
| Alignpoints | Der Schieber **Schwelle** (*mehr Punkte* bis *weniger Punkte*, danach *Schwelle · 82 Punkte* oder ähnlich), Min. Punktabstand (px), Min. Abstand zum Bildrand (px), **Bereich zeichnen** | Die Gruppe *Punktplatzierung*: Helligkeitsmessung mit Min. Helligkeit (0–255) und Max. Helligkeit (0–255), Anzahl Alignpoints, Nur Punkte im Suchrahmen, und die Gruppe *Referenzbild* mit **Laden…** und **Entfernen** (siehe [Darkframe, Flatfield und Referenzbild](calibration)). Siehe [Frames ausrichten](align-your-frames) |
| Align | Boxgröße je Punkt (px), Max. Punktversatz (px) | *Ausrichtungsmodus* mit **Nicht ausrichten** und **Suchrahmen**, dazu die übrigen Einstellungen zur Ausrichtung: Ausrichtung zeigen, Am Helligkeitsschwerpunkt ausrichten, Helligkeitsschwelle, Drehung schätzen |
| Beste Frames | Die vier Modi Mindestens % der besten Qualität, Beste % der Frames, Beste Frames je Punkt und Anzahl bester Frames, jeder mit seinem Feld, und die Qualitätsbalken. Siehe [Frame-Qualität und Beste Frames](frame-quality-and-limit) | Nichts |

**Bereich zeichnen**, **Suchrahmen**, *Nur Punkte im Suchrahmen*, *Am Helligkeitsschwerpunkt ausrichten* mit seiner *Helligkeitsschwelle* und *Drehung schätzen* erklärt [Frames ausrichten](align-your-frames). **Nicht ausrichten** ist abgeblendet und als **Noch nicht verfügbar** markiert, ebenso *Ausrichtung zeigen*.

## Qualitätsbalken

Der Schritt Beste Frames zeigt die Qualität der Frames als Balken, ein Balken pro Frame, den schärfsten Frame links und den unschärfsten rechts. Behaltene Frames sind bernsteinfarben, verworfene grau. Eine gestrichelte Linie markiert die Grenze: bei Mindestens % der besten Qualität eine waagerechte Linie bei dieser Qualität, bei den anderen Modi eine senkrechte Linie hinter dem letzten verbleibenden Frame. Gibt es mehr Frames als Pixel, steht ein Balken für mehrere Frames. Das Diagramm folgt jeder Änderung des Werts sofort.

## Checkboxen im Menü Anzeigen

In diesen drei Schritten enthält **Anzeigen ▾** oben rechts am Bild: Ganzes Bild anzeigen · Bereich anzeigen · Alignpoints anzeigen (an) · Align-Daten anzeigen · Frame-Liste anzeigen · Qualitätsdiagramm anzeigen · Vorfilter anzeigen. **Bereich anzeigen** ist gesperrt, bis ein Bereich gezeichnet ist. **Ganzes Bild anzeigen**, **Align-Daten anzeigen** und **Vorfilter anzeigen** sind **Noch nicht verfügbar**: Sie stehen im Menü unter einer Überschrift dieses Namens und lassen sich nicht wählen. Die übrigen beschreibt [Der Bildbereich](image-area).

## Frame-Leiste

Ganz unten: der Zustand (*Geladen*, nach Align *Ausgerichtet*), **Gehe zu Frame**, die Pfeile für den vorherigen und den nächsten Frame, ein Schieber über alle Frames und die Position, zum Beispiel `Frame 5 von 10`. Wenn du den Schieber bewegst, zeigt das Bild diesen Frame. Die Pfeile sind beim ersten und beim letzten Frame gesperrt. Auf der Tastatur tun die Pfeiltasten links und rechts dasselbe, solange kein Feld den Fokus hat; **⌘[** und **⌘]** (Windows und Linux: **Ctrl+[** und **Ctrl+]**) wirken sogar in einem Feld; am Mac auch **⌥⌘←** und **⌥⌘→** (Menü **Darstellung ▸ Vorheriger Frame** und **Nächster Frame**). Die Frame-Leiste gibt es nur in Alignpoints, Align und Beste Frames. Im Schritt Alignpoints ist sie ausgeblendet, solange ein Referenzbild geladen ist, weil der Bildbereich dann dieses Bild zeigt und keinen Frame.

**Abspielen** neben den Pfeilen zeigt die Frames nacheinander wie einen Film; beim Abspielen wird der Button zu **Pause**. **Dauer (s)** legt fest, wie lange ein Durchlauf über alle Frames dauert; jeder Frame bleibt so lange stehen, wie die Dauer geteilt durch die Zahl der Frames ergibt. Das Feld beginnt mit der echten Länge der Aufnahme: bei einer AVI die Zahl der Frames geteilt durch ihre Bildrate, bei einer SER-Datei die Zeit vom ersten bis zum letzten Frame, bei mehreren Videos die zusammengezählten Längen (die Pausen dazwischen zählen nicht). Einzelbilder haben keine eigene Zeit und beginnen mit 25 Frames pro Sekunde. Das Geschwindigkeits-Menü neben dem Schieber spielt 2×, 5× oder 10× schneller ab, als die Dauer sagt (1× ist die Dauer selbst); es lässt sich im Lauf ändern und bleibt beim Öffnen einer anderen Aufnahme stehen. Du kannst die Dauer ändern, während der Film läuft. Das Abspielen beginnt beim gezeigten Frame und hält am letzten Frame an; Abspielen am letzten Frame beginnt wieder bei Frame 1. **Pause** hält beim gezeigten Frame an, Abspielen läuft von dort weiter. Schieber, Pfeile, **Gehe zu Frame**, ein Klick auf einen anderen Schritt oder das Öffnen einer anderen Aufnahme halten den Film an. Die **Leertaste** tut dasselbe wie Abspielen und Pause, solange kein Feld und kein Button den Fokus hat. Ein Frame wird nie übersprungen: Lassen sich die Frames nicht so schnell laden, wie die Dauer es verlangt, läuft der Film so schnell, wie sie laden, und dauert länger als angegeben.

## Frame-Liste und Qualitätsdiagramm

**Frame-Liste anzeigen** listet jeden Frame mit einem Häkchen; nach Align steht der beste Frame oben, mit seiner Qualität in Prozent des besten Frames und, mit **Drehung schätzen**, dem Winkel des Frames in Grad. **Alle auswählen** und **Keine auswählen** funktionieren, **Liste leeren** ist **Noch nicht verfügbar**. **Zum besten Frame** in der Karte (und unter den Qualitätsbalken im Schritt Beste Frames) zeigt den besten Frame und öffnet den Schritt Alignpoints, damit du alle Frames an ihm ausrichten kannst; bis Align gelaufen ist, ist der Button ausgegraut. Siehe [Frame-Qualität und Beste Frames](frame-quality-and-limit). **Qualitätsdiagramm anzeigen** zeichnet Qualität und Differenz je Frame als zwei Linien; vor Align bittet es dich, zuerst auszurichten.

Ein Begriff ist neu? Schau ins [Glossar](glossary).
