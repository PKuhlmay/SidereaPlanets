---
title: Darkframe, Flatfield und Referenzbild
group: Das Fenster bedienen
order: 4.5
---
# Darkframe, Flatfield und Referenzbild

Drei optionale Extras, die das Ergebnis sauberer machen. Für einen ersten Stack brauchst du keines davon. Ist dir ein Begriff neu? Schau ins [Glossar](glossary).

## Darkframe und Flatfield

Eine Kamera fügt jedem Bild etwas hinzu, das nichts mit dem Himmel zu tun hat: Hotpixel und ein schwaches Glühen des Sensors. Und das Teleskop leuchtet das Bild nicht gleichmäßig aus: Die Ecken sind dunkler, und Staub auf dem Sensor wirft kleine Schatten. Zwei Hilfsbilder korrigieren das:

- Ein **Darkframe** ist ein Bild mit abgedecktem Objektiv, aufgenommen mit denselben Kameraeinstellungen (Belichtung, Gain, Temperatur) wie die Aufnahme. Es zeigt nur, was die Kamera selbst hinzufügt.
- Ein **Flatfield** ist ein Bild einer gleichmäßig beleuchteten Fläche (ein weißer Schirm oder ein T-Shirt vor der Teleskopöffnung), aufgenommen mit derselben Optik und demselben Fokus. Es zeigt, wie das Licht zum Rand hin abfällt und wo der Staub sitzt.

Beide lädst du im Schritt **Öffnen** in der Gruppe **Kalibrierung**, sobald eine Aufnahme geöffnet ist. Drück **Laden…** in der Zeile des Darkframes oder des Flatfields und wähle die Datei. Das kann sein:

- ein Bild (BMP, JPEG, TIFF, PNG oder FITS) oder
- ein Video (AVI oder SER) oder mehrere zusammen ausgewählte Bilder. Siderea Planets bildet dann den **Mittelwert** aller ihrer Frames, der weniger rauscht als jedes Einzelbild.

Die Datei muss die Größe und den Farbaufbau der Aufnahme haben (gleiche Breite, gleiche Höhe, farbig oder grau wie die Aufnahme). Sonst wird sie abgelehnt, und die Meldung nennt beide Größen. **Ersetzen…** lädt eine andere Datei, **Entfernen** nimmt sie wieder heraus. Öffnest du eine andere Aufnahme, bleibt ein Darkframe oder Flatfield erhalten, wenn es zur neuen Aufnahme passt, und fällt weg, wenn nicht.

### Was damit passiert

Jeder Frame wird in dem Moment korrigiert, in dem er gelesen wird, in dieser Reihenfolge:

1. Der Darkframe wird Pixel für Pixel vom Frame abgezogen. Kein Pixel wird dabei dunkler als Schwarz.
2. Der Frame wird durch das Flatfield geteilt. Vorher wird das Flatfield **normiert**: Jeder Farbkanal wird durch seinen eigenen Mittelwert geteilt, sodass der Mittelwert des Flatfields 1 wird. Das Flatfield gleicht also das Licht aus, ändert aber nicht die Gesamthelligkeit. Weil jede Farbe durch ihren eigenen Mittelwert geteilt wird, verschwindet auch ein Farbstich des Lichts, mit dem du das Flatfield aufgenommen hast. Wo das Flatfield sehr dunkel ist (ein toter Pixel, weniger als ein Zehntel seines Mittelwerts), wird es wie ein Zehntel behandelt, damit ein Frame dort nie übermäßig aufgehellt wird.

Das Ergebnis bleibt auf den Bereich von Schwarz bis Weiß begrenzt. Der Darkframe wird **nicht** vom Flatfield abgezogen: Braucht dein Flatfield einen eigenen Darkframe, zieh ihn vorher ab und lade das fertige Flatfield.

Die korrigierten Frames siehst du im Bildbereich, und alle späteren Schritte arbeiten mit ihnen: Alignpoints setzen, Ausrichten, Beste Frames behalten, Stacken und die beiden Videos **Ausgerichtetes Video speichern…** und **Gemitteltes Video speichern…**. Deine Aufnahmedatei wird nie verändert.

Laden, Ersetzen oder Entfernen eines Darkframes oder Flatfields ändert jeden Frame. Deshalb werden Ausrichten, Beste Frames behalten, Stacken und alles danach verworfen und müssen neu laufen. Die Alignpoints bleiben.

## Referenzbild

Normalerweise ist der Frame die Referenz, der angezeigt wird, wenn du **Alignpoints setzen** drückst: Auf ihm werden die Alignpoints gesetzt, und alle anderen Frames werden an ihm ausgerichtet. Ein **Referenzbild** ersetzt diesen Frame durch ein Bild, das du lädst. Typischer Fall: ein schärferes Bild derselben Aufnahme, zum Beispiel der Stack aus einem früheren Durchlauf, gespeichert mit **Bild speichern** im Schritt Stack. So werden die Frames an einem scharfen Bild ausgerichtet statt an einem einzelnen verrauschten Frame.

Du lädst es im Schritt **Alignpoints** unter **Erweitert** in der Gruppe **Referenzbild**. Für das Referenzbild gilt:

- Es muss eine einzelne Bilddatei sein (BMP, JPEG, TIFF, PNG oder FITS), mit genau der Breite, der Höhe und dem Farbaufbau der Aufnahme.
- Es wird so verwendet, wie es ist: Darkframe und Flatfield werden nicht darauf angewendet, denn es ist ein fertiges Bild.
- Es erscheint im Schritt Alignpoints (und im Schritt Stack, bis es einen Stack gibt) im Bildbereich mit der Beschriftung *Referenzbild*, statt eines Frames; die Frame-Leiste ist im Schritt Alignpoints ausgeblendet, solange es geladen ist.
- Auf ihm setzt **Alignpoints setzen** die Alignpoints, egal welcher Frame gerade angezeigt wurde.
- An ihm richten **Ausrichten**, **Stacken**, **Ausgerichtetes Video speichern…** und **Gemitteltes Video speichern…** alle Frames aus. Der Stack liegt dort, wo der Planet im Referenzbild ist, und **Frame-Helligkeit angleichen** gleicht die Frames an die Helligkeit des Referenzbilds an.
- Mit eingeschaltetem **Bilder derotieren** gilt es als in der Mitte der Aufnahme aufgenommen, also zu dem Zeitpunkt, auf den alle Frames zurückgedreht werden. Der Planet wird auf ihm vermessen.

Laden oder Entfernen eines Referenzbilds verwirft die Alignpoints und alles, was darauf aufbaut (Ausrichten, Beste Frames behalten, Stacken und die späteren Schritte): Die Punkte wurden auf der alten Referenz gesetzt. Alignpoints setzen muss neu laufen.

## Projektdatei

Ein Projekt merkt sich die Dateien von Darkframe, Flatfield und Referenzbild (ihre Pfade, nicht die Bilder). Öffnest du das Projekt, lädt Siderea Planets sie wieder; eine Datei, die verschoben oder gelöscht wurde, wird in der Statusleiste genannt und übersprungen, und der Rest des Projekts öffnet sich. Siehe [Speichern und exportieren](save-and-export).
