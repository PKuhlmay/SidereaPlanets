---
title: Frames ausrichten
group: Das Fenster bedienen
order: 5.1
---
# Frames ausrichten

Ein Planet wackelt von Frame zu Frame: Die Luft lässt ihn tanzen, die Montierung driftet. **Alignpoints setzen** und **Ausrichten** ermitteln, wie weit sich jeder Frame verschoben hat und wie scharf er ist. Ist dir ein Begriff neu? Schau ins [Glossar](glossary). Die folgenden Seiten nutzen das, um die besten Frames auszuwählen und zu stacken.

## Schritt für Schritt

1. [Wähle eine Aufnahme aus](select-a-recording). Der erste Frame erscheint im Bildbereich, und der Schritt *Alignpoints* öffnet sich.
2. Geh mit **Gehe zu Frame** oder dem Schieber unten zu einem Frame, der scharf ist und den Planeten gut zeigt. Dieser Frame ist die Referenz für alle anderen. Nach dem ersten Ausrichten bringt dich **Zum besten Frame** zum schärfsten, siehe [Frame-Qualität und Beste Frames](frame-quality-and-limit). Statt eines Frames kannst du auch ein **Referenzbild** laden, siehe [Darkframe, Flatfield und Referenzbild](calibration).
3. Drück **Alignpoints setzen**. Rote Punkte erscheinen auf dem Planeten, und die Beschriftung des Schiebers Schwelle lautet etwa *Schwelle · 82 Punkte*. Der Schritt *Align* öffnet sich.
4. Optional: Öffne den Schritt *Alignpoints* noch einmal und schieb **Schwelle** in Richtung *weniger Punkte*, um weniger, dafür stabilere Punkte zu behalten, oder in Richtung *mehr Punkte*, um mehr zu behalten. Mehr dazu unten unter *Alignpoints*.
5. Optional: Drück vor **Alignpoints setzen** im Schritt *Alignpoints* auf **Bereich zeichnen** und zieh ein Rechteck über das Bild, um nur an einem Bereich auszurichten. Die Punkte landen dann innerhalb des Rechtecks. Mehr dazu unten unter *Interessierender Bereich*.
6. Optional: Drück im Schritt *Align* unter **Erweitert** auf **Suchrahmen** und zieh ein Rechteck um den Planeten, falls ein Mond, ein heller Stern oder der Rand des Frames die Suche ablenkt. Siehe *Suchrahmen* unten. Schalte **Drehung schätzen** ein, wenn sich die Frames während der Aufnahme langsam drehen, siehe *Drehung schätzen* unten.
7. Drück **Ausrichten**. Die Statusleiste zeigt *Frame wird ausgerichtet: n* und den Fortschritt, ebenso der Fenstertitel (`Siderea Planets · Ausrichten 40%`). **Abbrechen** hält an, **Pause** unterbricht und wird zu **Fortsetzen**.
8. Erscheint *Ausrichtung abgeschlossen*, öffnet sich der Schritt *Beste Frames*: [Frame-Qualität und Beste Frames](frame-quality-and-limit).

## Erneut ausrichten

**Alignpoints setzen** und **Ausrichten** bleiben verfügbar, nachdem sie gelaufen sind, auch nach Beste Frames, Stack und Wavelets. So kannst du andere Punkte, einen interessierenden Bereich oder eine andere Boxgröße ausprobieren, ohne die Aufnahme neu zu öffnen.

Klick in der Schrittleiste auf den Schritt *Alignpoints* oder *Align*; der Bereich bietet dann **Alignpoints neu setzen** oder **Neu ausrichten** an, mit dem Hinweis *Ein erneuter Lauf verwirft die Ergebnisse der späteren Schritte.* Beides startet die Ausrichtung von vorn. Alles, was auf der alten Ausrichtung aufbaut, wird sofort verworfen, damit kein altes Bild auf dem Schirm bleibt und **Bild speichern** keines schreiben kann:

- die Frame-Qualität und die Auswahl der Frames aus Beste Frames (alle Frames sind wieder ausgewählt),
- der Stack und das geschärfte Bild,
- die Farb- und Tonwertanpassung, die darauf angezeigt wurde,
- die Schritte Beste Frames, Stack, Wavelets und Speichern sind wieder gesperrt, und der nächste fällige Schritt öffnet sich (nach Alignpoints setzen ist das Align, nach Ausrichten ist es Beste Frames).

Lass danach Beste Frames behalten und Stacken erneut laufen. Deine Schieberwerte, die Wavelet-Einstellungen und das gemerkte Bild bleiben, wie sie sind. Brichst du **Ausrichten** ab, ist die alte Ausrichtung ebenfalls weg: Die Punkte sind noch gesetzt, aber Ausrichten muss neu laufen.

## Alignpoints

Ein Alignpoint ist eine Stelle auf dem Referenzframe, die Siderea Planets in jedem anderen Frame sucht. Ein Punkt ist ein kleines Quadrat (die *Boxgröße je Punkt*); das Programm sucht dasselbe Muster in seiner Umgebung, bis zu *Max. Punktversatz* entfernt, und findet die Position auf Bruchteile eines Pixels genau. Viele Punkte über den Planeten verteilt zeigen außerdem, wie die Luft das Bild verbiegt, nicht nur, wie sie es verschiebt.

Die Punkte kommen auf helle, detailreiche Stellen. Eine gerade Kante ist ein schlechter Punkt, weil das Muster an ihr entlanggleiten kann; eine Ecke oder ein Fleck ist ein guter.

| Einstellung | Was sie bewirkt | Standard |
|---|---|---|
| Min. Punktabstand (px) | So weit halten Punkte Abstand voneinander. Siderea Planets rechnet *Max. Punktversatz* hinzu, damit sich die Suchbereiche zweier Punkte nie überlappen: mit den Standardwerten 35 Pixel | 30 |
| Min. Abstand zum Bildrand (px) | Keine Punkte nahe am Rand des Frames (oder des Bereichs) | 20 |
| Helligkeitsmessung | Welches Pixel entscheidet, ob eine Stelle hell genug ist: **Standard** (das mittlere), **3×3-Bereich** (der Mittelwert aus 3 mal 3 Pixeln), **Kleinster Pixelwert** (das dunkelste davon) | Standard |
| Min. Helligkeit (0–255), Max. Helligkeit (0–255) | Nur Stellen mit einer Helligkeit zwischen diesen Werten bekommen einen Punkt. Dunkler Himmel und ausgebrannte Stellen bleiben frei | 30, 230 |
| Schwelle | Wirft die schwächsten Punkte hinaus. Nach links für mehr Punkte, nach rechts für weniger. Der Schieber reicht von 0 bis zur Zahl der gefundenen Punkte; nach Alignpoints setzen steht er bei etwa einem Zehntel | etwa 10 % |
| Anzahl Alignpoints | Wie viele Punkte verwendet werden. Nur Anzeige, nicht eingebbar | |
| Boxgröße je Punkt (px) | Kantenlänge des Quadrats um jeden Punkt, in Pixeln | 30 |
| Max. Punktversatz (px) | Wie weit sich ein Punkt zwischen dem Referenzframe und einem anderen Frame bewegen darf, in Pixeln | 5 |

Schwelle, Min. Punktabstand und Min. Abstand zum Bildrand stehen im Schritt *Alignpoints*; Helligkeitsmessung, Min. Helligkeit, Max. Helligkeit und Anzahl Alignpoints findest du dort unter **Erweitert** in der Gruppe *Punktplatzierung*. Boxgröße je Punkt und Max. Punktversatz stehen im Schritt *Align*.

Alignpoints setzen liest diese Einstellungen, wenn du es drückst, und Ausrichten liest *Boxgröße je Punkt* und *Max. Punktversatz* noch einmal. Änderst du eine Einstellung, die die Punkte betrifft, drück **Alignpoints neu setzen**, bevor du **Ausrichten** drückst.

> **Frames, die driften.** Ein Frame darf bis zu etwa 64 Pixel von der Referenz entfernt liegen. Siderea Planets ermittelt diese Drift zuerst an einem verkleinerten Bild des ganzen Frames und sucht erst dann die Punkte im Umkreis von *Max. Punktversatz* darum. Die Punkte müssen sich also höchstens 5 Pixel bewegen, egal wie weit das ganze Bild gedriftet ist.

## Am Helligkeitsschwerpunkt ausrichten

Springt der Planet zwischen den Frames weiter als etwa 64 Pixel (starkes Seeing, eine Montierung, die schlecht nachführt), verliert ihn die Suche von oben. **Am Helligkeitsschwerpunkt ausrichten** unter **Erweitert** im Schritt *Align* findet die Drift auf andere Weise: über den Schwerpunkt der Helligkeit des Planeten, wie die Mitte einer hellen Münze auf einem dunklen Tisch. Das klappt, egal wie weit sich der Planet bewegt, solange er ganz im Frame bleibt. Die Punkte suchen dann wie zuvor im Umkreis von *Max. Punktversatz* um diesen Schwerpunkt.

1. Öffne im Schritt *Align* den Bereich **Erweitert** und schalte **Am Helligkeitsschwerpunkt ausrichten** ein.
2. **Helligkeitsschwelle** (0–255, zum Start 20): Pixel bis zu dieser Helligkeit zählen nicht mit, damit der dunkle Himmel und sein Rauschen den Schwerpunkt nicht zur Bildmitte ziehen. Erhöhe den Wert, wenn ein Mond oder ein heller Rand den Planeten wegzieht; bleib aber unter dem schwachen Rand des Planeten.
3. Drück **Ausrichten** (oder **Neu ausrichten**). Stacken verwendet dieselbe Einstellung, wenn es die Frames ausrichtet.

- Nimm es für einen ganzen Planeten vor dunklem Himmel. Beim Mond oder bei der Sonne in Nahaufnahme, wo die Oberfläche den Frame füllt, lass es aus: Dort gibt es keinen Schwerpunkt, dem man folgen könnte, und die Suche findet die Drift an den Details.
- Der Schwerpunkt wird im ganzen Frame gemessen, auch wenn ein Bereich gezeichnet ist: Der Bereich bleibt, wo er ist, während der Planet aus ihm herausspringen kann.
- Ist kein Pixel heller als die Schwelle, greift Siderea Planets auf die Suche im verkleinerten Bild zurück.

## Interessierender Bereich

Nicht alles im Frame ist der Planet: ein Mond am Rand, ein dunkler Rand, Hotpixel. Mit **Bereich zeichnen** zeichnest du ein Rechteck, auf das sich die Ausrichtung stützt. Dieses Rechteck heißt interessierender Bereich (Region of Interest, ROI).

1. Drück im Schritt *Alignpoints* auf **Bereich zeichnen**. Der Button bleibt gedrückt, und der Mauszeiger wird zum Kreuz.
2. Zieh ein Rechteck über das Bild, um den Planeten herum und mit etwas Luft drumherum. Ein Ziehen über nur wenige Pixel gilt nicht als Bereich.
3. Das Rechteck bleibt als gestrichelte Linie im Bild. **Bereich anzeigen** im Menü **Anzeigen ▾** blendet es ein oder aus. Zeichne neu, um es zu ersetzen.
4. Um zum ganzen Frame zurückzukehren, drück **Bereich zeichnen** zweimal: einmal, um das Zeichnen zu starten, und noch einmal, um den Bereich zu entfernen.
5. Drück im Schritt *Alignpoints* auf **Alignpoints setzen** (oder **Alignpoints neu setzen**).

- Alignpoints setzen setzt Punkte nur innerhalb des Rechtecks. *Min. Abstand zum Bildrand* zählt dann von den Kanten des Rechtecks aus.
- Die Drift zwischen den Frames wird nur innerhalb des Rechtecks gemessen, damit das, was außerhalb liegt, das Ergebnis nicht verzieht.
- Der Bereich lässt sich nur vor **Ausrichten** ändern. Ist er kleiner als das Doppelte von *Min. Abstand zum Bildrand*, bleibt kein Platz für einen Punkt, und Alignpoints setzen meldet das.

Ohne Rechteck zählt der ganze Frame.

## Suchrahmen

Bevor Ausrichten die Alignpoints sucht, ermittelt es, wie weit der ganze Frame gedriftet ist. Dazu vergleicht es den Frame mit dem Referenzframe; mit **Am Helligkeitsschwerpunkt ausrichten** nimmt es stattdessen den Schwerpunkt der Helligkeit. Ein heller Mond oder Stern neben dem Planeten, der sich nicht mit ihm bewegt, lenkt diese Suche ab. **Suchrahmen** beschränkt die Suche auf ein Rechteck, den *Suchrahmen*.

1. Öffne den Schritt *Align* (der Schritt nach *Alignpoints*) und dann **Erweitert**. Drück unter *Ausrichtungsmodus* auf **Suchrahmen**. Der Button bleibt gedrückt, und der Mauszeiger wird zum Kreuz.
2. Zieh ein Rechteck über das Bild: um den Planeten, mit Platz zum Wandern, aber ohne den Mond oder Stern. Ein Ziehen über nur wenige Pixel zählt nicht.
3. Das Rechteck bleibt als gepunktete Linie im Bild (der interessierende Bereich ist gestrichelt). Zum Entfernen drückst du **Suchrahmen** erneut; drück zweimal, um das Zeichnen zu beenden.
4. Drück **Ausrichten**. Stacken verwendet denselben Suchrahmen, wenn es die Frames ausrichtet.

- Nur die Suche nach der Drift des ganzen Frames schaut in den Suchrahmen. Die Alignpoints dürfen überall liegen; sie werden rund um die Stelle gesucht, die sich aus der Drift ergibt.
- Mit Suchrahmen entscheidet nicht mehr der *interessierende Bereich*, wo nach der Drift gesucht wird. Der Bereich entscheidet weiterhin, wo **Alignpoints setzen** die Punkte setzt.
- Mit **Am Helligkeitsschwerpunkt ausrichten** zählen nur die Pixel im Suchrahmen zum Schwerpunkt.
- Der Suchrahmen lässt sich wie der Bereich nur vor **Ausrichten** ändern. Er wird nicht in der Projektdatei gespeichert.

**Nur Punkte im Suchrahmen** findest du im Schritt *Alignpoints* unter **Erweitert** in der Gruppe *Punktplatzierung*. Ist es eingeschaltet, bleiben nur die Alignpoints im Suchrahmen in Gebrauch; die übrigen fallen weg, als hätte der Schieber **Schwelle** sie entfernt. Es wirkt sofort, solange der Schritt *Alignpoints* der zuletzt gelaufene ist: wenn du den Suchrahmen zeichnest oder entfernst und wenn du das Kästchen ein- oder ausschaltest. Nach **Ausrichten** stehen die Punkte fest. Bleibt kein Punkt im Rahmen übrig, meldet das die Statusleiste. Ohne Suchrahmen ändert das Kästchen nichts.

## Drehung schätzen

Bei manchen Montierungen dreht sich das Bild während einer langen Aufnahme langsam, weil die Montierung der Drehung des Himmels nicht folgt. Punkte weit weg von der Mitte bewegen sich dann weiter als *Max. Punktversatz*, obwohl sich die Mitte kaum bewegt, und gehen verloren. Mit **Drehung schätzen** (Schritt *Align*, **Erweitert**) sucht Ausrichten diese Drehung in jedem Frame und gleicht sie aus.

1. Schalte **Drehung schätzen** ein.
2. Drück **Ausrichten** (oder **Neu ausrichten**). Stacken verwendet dieselbe Einstellung.

Was es für jeden Frame tut:

- Es ermittelt den Winkel, um den sich die Punkte als Ganzes um ihre Mitte gedreht haben, und die Verschiebung an dieser Mitte.
- Es sucht die Punkte erneut an den Stellen, die sich aus diesem Winkel ergeben, damit auch Punkte am Bildrand wiedergefunden werden.
- Es misst *Differenz* und die grünen Striche nach Beste Frames behalten gegenüber dieser Drehung: Sie zeigen die Verbiegung des Bildes, nicht die Drehung selbst.
- Stacken und **Ausgerichtetes Video speichern** drehen den Frame zusammen mit der Verschiebung um diesen Winkel zurück.

Den Winkel jedes Frames findest du in der **Frame-Liste** (**Frame-Liste anzeigen**), in Grad, im Uhrzeigersinn positiv. Ist Ausrichten fertig, nennt die Statusleiste den Bereich: *Ausrichtung abgeschlossen · Bildfelddrehung -0,40° bis 1,20°*. Bleiben die Winkel unter 0,05°, heißt es *keine Bildfelddrehung gefunden*; die Aufnahme hat sich dann nur verschoben. Gibt es weniger als drei Punkte, aus denen sich der Winkel bestimmen lässt, bekommt ein Frame keinen Winkel.

- Das ist die Drehung des ganzen Bildes, nicht die Eigenrotation des Planeten; dafür siehe *Bilder derotieren* unter [Der Schritt Stack](step-stack).
- Jeder Frame bekommt seinen eigenen Winkel; die Winkel werden nicht über die Aufnahme geglättet.
- Es eignet sich für Drehungen von höchstens ein paar Grad. Es braucht mehr Zeit je Frame, bis etwa das Dreifache.
- Lass es bei einer Aufnahme aus, die sich nicht dreht; die Winkel zeigen dann nur Rauschen.

## Was dir Ausrichten liefert

Für jeden Frame misst Ausrichten folgende Werte und zeigt sie in der Frame-Liste und im Qualitätsdiagramm (**Frame-Liste anzeigen** und **Qualitätsdiagramm anzeigen** im Menü **Anzeigen ▾**):

- **Qualität**: wie scharf der Frame ist, siehe [Frame-Qualität und Beste Frames](frame-quality-and-limit).
- **Differenz**: wie stark sich die Punkte gegeneinander bewegen, in Pixeln. Ein niedriger Wert heißt, der Frame wurde nur verschoben; ein hoher Wert heißt, das Bild wurde verbogen.
- **Drehung**, wenn **Drehung schätzen** eingeschaltet ist: der Winkel, um den sich der Frame gegenüber dem Referenzframe gedreht hat, in Grad, siehe oben.

Hinter beidem steckt die Verschiebung des ganzen Frames. Sie ist der mittlere Wert aller Punkte, sodass ein paar schlecht verfolgte Punkte nicht ins Gewicht fallen.

Ein Punkt, der in einem Frame nicht gefunden wurde (das Muster ist weg, oder der Frame ist zu klein), wird für diesen Frame weggelassen. Frames mit einer anderen Größe als die Referenz werden gar nicht verfolgt.
