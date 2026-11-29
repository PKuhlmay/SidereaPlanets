---
title: Frame-Qualität und Beste Frames
group: Das Fenster bedienen
order: 5.2
---
# Frame-Qualität und Beste Frames

Nicht alle Frames sind gleich gut. Nach [Align](align-your-frames) hat jeder Frame eine Qualität, und der Schritt **Beste Frames** behält nur die besten für das Stacken. Sein Button heißt **Beste Frames behalten**. Ein Begriff ist neu? Schau ins [Glossar](glossary).

## Qualität

Die Qualität eines Frames sagt, wie scharf er ist. Gemessen wird in den Boxen um die Alignpoints, also dort, wo der Planet Details hat: Je schärfer die Kanten und Strukturen dort sind, desto höher der Wert. Der Wert ist auf die Helligkeit des Frames bezogen, damit ein länger belichteter Frame nicht nur deshalb gewinnt, weil er heller ist. Vor der Messung wird das Bild ganz leicht geglättet, damit das Korn einer verrauschten Aufnahme nicht als Detail zählt.

Es kommt nur auf die Reihenfolge und die Verhältnisse zwischen den Frames an. Der Wert ist kein Prozentsatz von irgendetwas und lässt sich nicht zwischen zwei Aufnahmen vergleichen.

Frames, die fast gleich scharf sind, tauschen in der Rangfolge leicht die Plätze.

## Frame-Liste und Qualitätsdiagramm

Beide findest du im Menü **Anzeigen ▾** oben rechts am Bild (in den Schritten Alignpoints, Align und Beste Frames).

Hak **Frame-Liste anzeigen** an, dann siehst du alle Frames mit je einem Häkchen. Nach Align steht der beste Frame oben, mit seiner Qualität in Prozent des besten Frames. Nimm ein Häkchen weg, um einen Frame aus dem Stack herauszulassen. **Alle auswählen** und **Keine auswählen** schalten alle Frames auf einmal.

Hak **Qualitätsdiagramm anzeigen** an, dann siehst du **Qualität** und **Differenz** als zwei Linien über alle Frames, in der Reihenfolge der Aufnahme. Ein Einbruch der Qualität ist ein unscharfer Moment. Eine hohe Differenz heißt, dass das Bild verbogen und nicht nur verschoben war. Vor Align bittet dich die Karte, zuerst die Frames auszurichten.

## Beste Frames

Wähle im Schritt *Beste Frames*, was behalten werden soll, und drück dann **Beste Frames behalten**. Mindestens ein Frame bleibt immer. Während der Lauf läuft, zeigt die Statusleiste zum Beispiel *8 von 10 Frames behalten*.

Unter den Einstellungen zeigt der Schritt die Qualität aller Frames als Balken, den schärfsten Frame links und den unschärfsten rechts. Behaltene Frames sind bernsteinfarben, verworfene grau, und eine gestrichelte Linie markiert die Grenze: waagerecht bei der gewählten Qualität für Mindestens % der besten Qualität, senkrecht hinter dem letzten behaltenen Frame für die anderen Modi. Das Diagramm folgt jeder Änderung des Werts sofort, sodass du siehst, wie viele Frames bleiben, bevor du **Beste Frames behalten** drückst.

| Modus | Was bleibt | Feld |
|---|---|---|
| Mindestens % der besten Qualität | Frames, deren Qualität mindestens diesen Anteil der Qualität des besten Frames erreicht. Bei 80 bleibt ein Frame, wenn er mindestens 80 % so scharf ist wie der beste | Prozentwert, Standard 80 |
| Beste % der Frames | Dieser Anteil aller Frames, die schärfsten, aufgerundet. Bei 10 Frames und 30 % bleiben drei Frames | Prozentwert |
| Beste Frames je Punkt | Jeder Alignpoint behält so viele seiner eigenen schärfsten Frames: die Frames, in denen gerade dieser Punkt am schärfsten ist. Ein Frame bleibt, wenn mindestens ein Punkt ihn behält | Anzahl Frames |
| Anzahl bester Frames | So viele Frames, die schärfsten | Anzahl Frames, Standard 200 |

Die Anzahl der Frames lässt sich nur in den beiden Modi frei wählen, die Frames zählen: **Beste Frames je Punkt** und **Anzahl bester Frames**. Ist die Zahl größer als die Anzahl der Frames, bleiben alle Frames.

**Beste Frames je Punkt** passt zu einem Planeten, dessen Teile in verschiedenen Frames scharf sind: Die linke Seite ist vielleicht in einem Frame am besten, die rechte in einem anderen. Jeder Punkt beurteilt nur seine eigene Box. Der Schritt Stack nimmt die verbleibenden Frames für das ganze Bild.

## Den besten Frame als Referenz nutzen

Alignpoints setzen und Ausrichten nehmen den Frame, der beim Drücken von **Alignpoints setzen** angezeigt wird, als Referenz für alle anderen. Eine scharfe Referenz ergibt bessere Punkte, und Align hat dir gerade gesagt, welcher Frame der schärfste ist. Drück **Zum besten Frame**, um ihn zu nutzen:

1. Führe Align aus. Bis dahin ist **Zum besten Frame** ausgegraut.
2. Drück **Zum besten Frame**, unter den Qualitätsbalken im Schritt *Beste Frames* oder in der Karte Frame-Liste. Der beste Frame, der erste der Rangfolge, erscheint im Bild und in der Frame-Leiste, und der Schritt *Alignpoints* öffnet sich.
3. Das Panel nennt den Frame, zum Beispiel *Bester Frame: 295. Führe Alignpoints setzen und Ausrichten erneut aus, um alle Frames an diesem auszurichten.* Die Nummer ist die, die auch die Frame-Leiste zeigt.
4. Drück **Alignpoints neu setzen** und dann **Neu ausrichten**, und führe **Beste Frames behalten** und **Stacken** noch einmal aus.

Der Sprung verwirft nichts: Die Bewertung, die Auswahl der Frames und der Stack bleiben, wie sie sind, bis du **Alignpoints setzen** erneut ausführst. Die neue Ausrichtung ersetzt sie dann, siehe [Frames ausrichten](align-your-frames). Wechselst du vor dem Drücken von **Alignpoints setzen** zu einem anderen Frame, wird stattdessen dieser Frame die Referenz.

## Nach Beste Frames behalten

Die Statusleiste meldet, wie viele Frames gestackt werden und wie gut der schwächste ist, zum Beispiel *8 Frames werden gestackt · schwächster behaltener: 72%* (die Qualität des schwächsten verbleibenden Frames in Prozent des besten). Der Schritt *Stack* öffnet sich. Die Alignpoints erscheinen jetzt als gelbe Ringe. Der grüne Strich an jedem Ring zeigt, wie weit dieser Punkt im Mittel über die verbleibenden Frames von der Stelle abweicht, an die ihn die Bewegung des ganzen Frames setzt, viermal vergrößert, damit man ihn sieht. Ein kurzer Strich bedeutet ein ruhiges Bild, ein langer ein Bild, das an dieser Stelle verbogen ist. Du kannst den Schritt *Beste Frames* wieder anklicken, den Modus ändern und **Beste Frames neu wählen** drücken; das verwirft einen vorhandenen Stack. Du kannst auch **Alignpoints setzen** oder **Ausrichten** erneut ausführen, was zusätzlich die Auswahl der Frames verwirft, siehe [Frames ausrichten](align-your-frames).
