---
title: Das Fenster im Überblick
group: Erste Schritte
order: 3
---
# Das Fenster im Überblick

Das Fenster führt dich in sieben Schritten durch die Arbeit; wo eine Einstellung sitzt, entscheidet der Schritt, zu dem sie gehört. Ist ein Begriff neu für dich, schlag ihn im [Glossar](glossary) nach. Von oben nach unten:

| Teil | Was er tut |
|---|---|
| Werkzeugleiste | **Aufnahme auswählen…** öffnet eine Aufnahme. Daneben stehen die Menüs Letzte Aufnahmen und Einstellungen (nicht am Mac, siehe [Menüs und Einstellungen](menus-and-settings)), danach **Projekt öffnen…** und **Projekt speichern…** für Projektdateien. **Abbrechen** und **Pause** sitzen in der Mitte; **Hilfe**, **Über** und unter Windows und Linux die Zahl der genutzten CPU-Kerne (Threads für die Berechnungen, standardmäßig alle Kerne) rechts; am Mac steht dieses Feld im Einstellungsfenster |
| Schrittleiste | Die sieben Schritte **Öffnen · Alignpoints · Align · Beste Frames · Stack · Wavelets · Speichern**. Rechts: Dateiname, Größe, Anzahl der Frames und Codec |
| Schritt-Panel (links) | Zeigt nur den Schritt, auf dem du gerade bist: was er tut, seine Einstellungen und unten den einen Button, der ihn ausführt |
| Bildbereich | Das Bild. **Anzeigen ▾** oben rechts enthält die Checkboxen, die Dinge auf dem Bild ein- und ausschalten; im Schritt Wavelets sitzt **Anpassen ›** daneben |
| Panel Anpassungen (rechts) | Nur im Schritt Wavelets: die Buttons der Anpassungen, Kontrast/Helligkeit sowie Merken, Zurückholen, Differenz |
| Frame-Leiste | Nur in Alignpoints, Align und Beste Frames: Zustand, **Gehe zu Frame**, **Abspielen** mit seiner Dauer und ein Schieber über alle Frames |
| Statusleiste | Links die CPU-Last der App als Anteil aller Kerne (**CPU (12)** heißt 12 Kerne) und der belegte Arbeitsspeicher, die du in den Einstellungen ausblenden kannst; dann Fortschritt, aktuelle Aktion, Ergebnis, Position unter dem Mauszeiger und Zeit; rechts Version, Build und wann er erstellt wurde, zum Beispiel `0.1.0 · a4e826b · 2026-11-13 13:38` |

> Das Fenster entsteht Schritt für Schritt. Teile, die noch nicht funktionieren, sind abgeblendet und als **Noch nicht verfügbar** markiert; fahr mit dem Mauszeiger darüber, um den Hinweis zu sehen.

## Die sieben Schritte

| Schritt | Was er tut | Button unten | Beschrieben in |
|---|---|---|---|
| 1 Öffnen | Eine Aufnahme wählen | **Aufnahme auswählen** | [Eine Aufnahme auswählen](select-a-recording) |
| 2 Alignpoints | Die Details markieren, an denen die Frames ausgerichtet werden | **Alignpoints setzen** | [Alignpoints, Align und Beste Frames](steps-alignpoints-align-limit) |
| 3 Align | Jeden Frame ausrichten und seine Schärfe bewerten | **Ausrichten** | [Alignpoints, Align und Beste Frames](steps-alignpoints-align-limit) |
| 4 Beste Frames | Die schärfsten Frames behalten | **Beste Frames behalten** | [Alignpoints, Align und Beste Frames](steps-alignpoints-align-limit) |
| 5 Stack | Die behaltenen Frames zu einem Bild zusammenrechnen | **Stacken** | [Der Schritt Stack](step-stack) |
| 6 Wavelets | Den Stack schärfen | **Alles anwenden** (und **Vorschau aktualisieren**) | [Wavelets und Speichern](step-wavelets-save) |
| 7 Speichern | Das fertige Bild in eine Datei schreiben | **Bild speichern** | [Wavelets und Speichern](step-wavelets-save) |

## Bevor du eine Aufnahme öffnest

Nur der Schritt **Öffnen** ist verfügbar. Die anderen Schritte sind ausgegraut, und der Bildbereich bittet dich, eine Aufnahme zu wählen oder ein Video oder Bilder hineinzuziehen. Fahr mit dem Mauszeiger über einen ausgegrauten Schritt, um zu sehen, was vorher nötig ist, zum Beispiel *Vorher nötig: Ausrichten*.

## Was ein Schritt-Panel zeigt

Von oben nach unten:

1. Eine grüne Zeile mit dem Ergebnis des vorigen Schritts, zum Beispiel *Alignpoints · 82 Punkte* oder *Align · 10 Frames bewertet*. Sie erscheint, wenn du auf dem nächsten anstehenden Schritt bist.
2. Der Kopf: *Schritt 3 von 7*, der Name des Schritts und ein Satz dazu, was er tut.
3. Die Einstellungen, die du am häufigsten brauchst.
4. **Erweitert**: eine Zeile, die die übrigen Einstellungen des Schritts aufklappt. Es fehlt nichts, selten genutzte Einstellungen sind nur weggeräumt. Das Fenster merkt sich für jeden Schritt, ob Erweitert offen ist, auch über einen Neustart hinweg.
5. Ganz unten der Button, der den Schritt ausführt, und darunter *Danach:* mit dem nächsten Schritt.

Fahr mit dem Mauszeiger über einen Button oder eine Einstellung, um eine kurze Erklärung zu sehen. Einstellungen, die noch nichts bewirken, sind abgeblendet und als **Noch nicht verfügbar** markiert, damit du sie nicht versehentlich setzt.

## Der nächste Schritt öffnet sich von selbst

Außerhalb einer Berechnung ist im ganzen Fenster genau ein Button bernsteinfarben gefüllt: der Button unten im Schritt-Panel. Ist ein Schritt gelaufen, öffnet sich der nächste von selbst, und sein Button ist der gefüllte. Nach **Aufnahme auswählen** ist das Alignpoints, nach **Alles anwenden** Speichern. Während eine Berechnung läuft, ist der Button gesperrt, und nur **Abbrechen** ist gefüllt.

Nach **Bild speichern** bleibt der Schritt Speichern offen und zeigt das Ergebnis; statt *Danach:* bietet er **Bild erneut speichern** und **Andere Aufnahme auswählen…** an.

## Die Schrittleiste

| Aussehen eines Schritts | Bedeutung |
|---|---|
| Bernsteinfarbener Hintergrund | Der Schritt, den du gerade ansiehst |
| Grünes Häkchen | Erledigt. Klick, um ihn wieder anzusehen; fahr darüber, um sein Ergebnis zu sehen |
| Nummer | Möglich, noch nicht erledigt. Klick, um ihn zu öffnen |
| Grau | Noch nicht möglich. Der Tooltip sagt, welcher Schritt fehlt |

Während einer Berechnung lässt sich kein Schritt anklicken. **Alt+1** bis **Alt+7** (am Mac **⌥⌘1** bis **⌥⌘7**, auch im Menü **Ausführen ▸ Gehe zu Schritt**) öffnen die Schritte über die Tastatur, wie ein Klick darauf; ein grauer Schritt öffnet sich nicht. Alle Tastenkürzel stehen in [Menüs und Einstellungen](menus-and-settings).

## Zu einem Schritt zurückgehen

Klick einen Schritt mit Häkchen an, um sein Ergebnis und seine Einstellungen wieder zu sehen. Das Panel bietet dann an, die Aktion zu wiederholen, zum Beispiel mit **Neu ausrichten**, dazu einen gefüllten Button **Weiter:**, der dich zum nächsten noch offenen Schritt bringt. Würden spätere Schritte verworfen, sagt das Panel *Ein erneuter Lauf verwirft die Ergebnisse der späteren Schritte.*

**Alignpoints setzen**, **Ausrichten** und **Beste Frames behalten** lassen sich jederzeit erneut ausführen, sobald sie einmal gelaufen sind, auch nach Stack und Wavelets. Ein neuer Lauf verwirft, was auf dem alten aufgebaut war, und die Schrittleiste fällt auf den nächsten anstehenden Schritt zurück. Siehe [Frames ausrichten](align-your-frames).

Wavelets gilt als erledigt, solange das Ergebnis von **Alles anwenden** zu den aktuellen Einstellungen passt. Änderst du danach einen Layer oder eine andere Einstellung des Schritts, verliert er sein Häkchen, und Speichern ebenso.

## Hilfe

**Hilfe** in der Werkzeugleiste öffnet diese Dokumentation in einem eigenen Fenster vor dem Hauptfenster. Deine Arbeit bleibt, wo sie ist, du kannst die Hilfe also daneben offen lassen. Drück Escape im Hilfefenster oder schließ es, wenn du fertig bist. Das Kürzel ist **F1** (Mac: **⇧⌘H**, auch in der Menüleiste unter **Hilfe ▸ Siderea Planets-Hilfe**); siehe [Menüs und Einstellungen](menus-and-settings).

## Titel des Fensters

Der Titel zeigt den Namen der Datei. Während ein Schritt läuft, zeigt er den Schritt und den erledigten Anteil in Prozent, zum Beispiel `Siderea Planets · Ausrichten 40%`, damit du den Lauf in der Taskleiste verfolgen kannst.

## Hell und dunkel

Das Fenster ist standardmäßig dunkel, damit es nicht beeinflusst, wie du die Farben eines Bildes beurteilst. Wähl **Einstellungen ▸ Erscheinungsbild ▸ Hell** für das helle Erscheinungsbild. Die Fläche um das Bild bleibt in beiden dunkel. Die Wahl wird gemerkt. Am Mac folgt das Fenster stattdessen dem Erscheinungsbild von macOS (Systemeinstellungen ▸ Erscheinungsbild), und es gibt keinen Eintrag *Erscheinungsbild*.

Mehr zu den Teilen: [Der Bildbereich](image-area), [Menüs und Einstellungen](menus-and-settings), [Fortschritt, Abbrechen und Pause](progress-cancel-pause).
