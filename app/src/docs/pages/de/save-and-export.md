---
title: Speichern und exportieren
group: Ergebnisse
order: 8
---
# Speichern und exportieren

Drück **Bild speichern**, um ein Ergebnis in eine Datei zu schreiben. Das ist der Button des Schritts *Speichern* (das geschärfte Bild). Für das gestackte Bild klickst du in der Schrittleiste auf den Schritt *Stack*, sobald der Stack fertig ist: **Bild speichern** steht dann unter dem Ergebnis. Der Dateidialog ist der deines Betriebssystems. **⌘S** (Windows und Linux: **Ctrl+S**) macht dasselbe ohne die Liste: Es speichert im zuletzt gewählten Dateityp, anfangs *TIFF (16 bit)*.

Im Schritt *Speichern* sieht die Datei aus wie das Bild im Fenster: Die Werte von RGB Align, Farbmischung, RGB Balance, Histogram, Gamma und Kontrast/Helligkeit werden vor dem Schreiben auf das geschärfte Bild angewendet, in voller Genauigkeit (nicht aus dem 8-Bit-Bild auf dem Bildschirm). Stehen alle auf ihren Startwerten, wird das geschärfte Bild unverändert geschrieben. Der Schritt *Stack* speichert den Stack ohne diese Werte. Das geschärfte Bild ist das Ergebnis von **Alles anwenden**. Du musst es vor dem Speichern nicht selbst ausführen: siehe unten.

## Das Format wählen

Ein Druck auf **Bild speichern** öffnet zuerst eine kurze Liste von Dateitypen, etwa *TIFF (16 bit) · .tif…*: sieben für das gestackte Bild (Schritt Stack), fünf für das geschärfte Bild (Schritt Speichern). Wähl einen aus, dann öffnet sich der Dateidialog deines Betriebssystems für diesen Typ. Das Format bestimmt der Dateityp, nicht die Endung, die du eintippst: Passt die Endung nicht, ersetzt Siderea Planets sie. Der Dialog schlägt den Namen deiner Aufnahme vor und öffnet sich in ihrem Ordner.

Die Liste zeigt die Typen in dieser Reihenfolge:

| Dateityp | Endung | Was geschrieben wird | Schritt Stack | Schritt Speichern |
|---|---|---|---|---|
| BMP (8 bit) | .bmp | 8 Bit pro Kanal | Angeboten | Angeboten |
| JPEG (8 bit) | .jpg | 8 Bit pro Kanal, verlustbehaftet | Angeboten | Angeboten |
| FITS (16 bit) | .fit | 16-Bit-Ganzzahl | Angeboten | Angeboten |
| FITS (32 bit) | .fit | 32-Bit-Ganzzahl | Angeboten | Nicht angeboten |
| TIFF (16 bit) | .tif | 16 Bit pro Kanal, unkomprimiert | Angeboten | Angeboten |
| PNG (16 bit) | .png | 16 Bit pro Kanal | Angeboten | Angeboten |
| FITS (32 bit float) | .fit | 32-Bit-Gleitkomma | Angeboten | Nicht angeboten |

- **Zum Weiterbearbeiten** in anderen Programmen nimm TIFF oder PNG (16 bit), oder FITS, wenn das Programm Astronomie-Dateien erwartet. Sie erhalten die feinen Tonwertstufen, die beim Schärfen entstehen.
- **Zum Teilen** nimm JPEG. Die Datei ist kleiner, verliert aber etwas Detail.
- Schwarz ist der kleinste und Weiß der größte Wert des Formats, eine 16-Bit-Datei nutzt also den vollen Bereich von 0 bis 65535.
- **Bild speichern** im Schritt Speichern schreibt, was die aktuellen Einstellungen ergeben. Der Schritt lässt sich öffnen, sobald es einen Stack gibt. Hast du einen Schieber bewegt, einen Wert eines Layers geändert, **Farbe** oder **Nur Helligkeit schärfen** umgeschaltet, neu gestackt oder **Alles anwenden** noch nicht gedrückt, führt Siderea Planets zuerst **Alles anwenden** mit den aktuellen Werten aus und speichert dann. Dieser Lauf zeigt seinen Fortschritt wie jeder andere und lässt sich mit **Abbrechen** abbrechen; brichst du ihn ab oder schlägt er fehl, wird nichts gespeichert, und die Statusleiste sagt das. Hat sich seit dem letzten **Alles anwenden** nichts geändert, wird die Datei sofort geschrieben. Eine Änderung der Preview Area startet kein neues **Alles anwenden**, weil sie nur bestimmt, was die Vorschau zeigt. Die Karten für Farbe und Tonwerte (RGB Align, Farbmischung, RGB Balance, Histogram, Gamma, Kontrast/Helligkeit) werden beim Schreiben der Datei angewendet und brauchen deshalb nie ein neues **Alles anwenden**. **Vorschau aktualisieren** ändert nur die Preview Area und wird nicht gespeichert.
- Ein Farbbild wird mit seinen drei Kanälen in eine Datei geschrieben. Eine einzelne FITS-Datei enthält sie als drei Ebenen (Rot, Grün, Blau). Schwarzweißbilder bleiben einkanalig.

> Eine vorhandene Datei mit demselben Namen wird erst ersetzt, wenn die neue Datei vollständig geschrieben ist. Schlägt das Speichern fehl, bleibt die alte Datei, wie sie war.

## Vor dem Speichern spiegeln, drehen und skalieren

**Spiegeln und Drehen** und **Bildgröße ändern** im Panel Anpassungen des Schritts Wavelets verändern das Bild, das **Bild speichern** schreibt, für jeden Dateityp der Schritte *Wavelets* und *Speichern*. Die Karten beschreibt [Farbe und Tonwerte](color-and-tones). Das Bild durchläuft diese Stationen in dieser Reihenfolge:

1. **Alles anwenden** und die Karten für Farbe und Tonwerte (das geschärfte Bild, wie du es siehst)
2. **Spiegeln und Drehen** (der Bildbereich zeigt das Ergebnis sofort)
3. **Zuschneiden** (das Rechteck wird auf das gespiegelte und gedrehte Bild gesetzt, ist also genau das, was du siehst)
4. **Bildgröße ändern** (ganz zuletzt: Es skaliert, was nach dem Zuschneiden übrig ist; der Bildbereich zeigt das nicht, die Karte und der Schritt Speichern nennen die Größe)

Der Schritt Speichern nennt die Größe der Datei vor dem Speichern: *Das Bild wird mit 300 × 400 px gespeichert.* Das gestackte Bild aus dem Schritt *Stack* wird immer so geschrieben, wie es ist.

## Vor dem Speichern zuschneiden

Mit **Zuschneiden** speicherst du nur einen Teil des geschärften Bildes, zum Beispiel einen Planeten in der Mitte eines dunklen Rands, in einem Format für den Druck oder zum Posten. Der Zuschnitt gilt für jeden Dateityp von **Bild speichern** in den Schritten *Wavelets* und *Speichern*.

Das Zuschneiden öffnest du auf zwei Wegen: mit **Zuschneiden** im Panel Anpassungen des Schritts Wavelets oder mit **Zuschneiden…** im Schritt Speichern über **Bild speichern**. Es ist dasselbe Werkzeug. Über dem Bild erscheint ein Rechteck, alles außerhalb wird abgedunkelt, und oben rechts erscheint die Karte **Zuschneiden**.

- **Format** ist **Frei**, **1:1**, **3:2** oder **4:3**. Bei einem festen Format behält das Rechteck beim Ziehen seine Form. Es bleibt liegend (breiter als hoch) oder stehend (höher als breit), wie es ist; um das zu ändern, zieh ein neues Rechteck in die andere Richtung auf. Ein anderes Format formt das Rechteck um seine Mitte herum um.
- **Verschieben** kannst du das Rechteck, indem du in ihm ziehst, und **die Größe ändern** mit den kleinen Quadraten an seinen Kanten und Ecken. Es kann das Bild nicht verlassen und nicht kleiner als 8 × 8 Pixel werden. Ziehen außerhalb des Rechtecks zeichnet ein neues.
- Ein **kleines Kreuz** markiert die Mitte des Rechtecks, und dünne Linien teilen es in Drittel, damit du den Planeten leichter ausrichten kannst.
- Die **Größe** in Pixeln (Breite × Höhe) steht in der Ecke des Rechtecks und in der Karte.
- Die **Vergleichsansicht** ist ausgeschaltet, solange das Zuschneiden offen ist, weil das Rechteck auf einem einzigen Bild sitzt; schalte sie nach **Fertig** oder **Abbrechen** wieder ein.
- **Zurücksetzen** holt das ganze Bild zurück (das nächste Ziehen zeichnet ein neues Rechteck). **Abbrechen** oder das Kreuz der Karte schließt das Werkzeug und verwirft deine Änderungen. **Fertig** übernimmt das Rechteck.

Nach **Fertig** zeigt das Bild das Rechteck mit abgedunkeltem Umfeld, und der Schritt Speichern sagt *Nur 800 × 600 px wird gespeichert.* **Zuschnitt entfernen** nimmt es wieder weg. **Bild speichern** schreibt dann nur den Inhalt des Rechtecks, in voller Genauigkeit und mit den Werten für Farbe und Tonwerte; das Rechteck wird weder verkleinert noch skaliert. Das Rechteck sitzt auf dem Bild nach **Spiegeln und Drehen** (siehe oben), deshalb entfernt es ein Spiegeln oder Drehen des Bildes, und **Bildgröße ändern** skaliert seinen Inhalt. Das Rechteck gehört zum gestackten Bild: Ein neuer Stack oder eine andere Aufnahme entfernt es. In einer Projektdatei wird es nicht gespeichert. Das gestackte Bild aus dem Schritt *Stack* wird immer ganz geschrieben.

## An Siderea senden (Mac)

Auf dem Mac kann **Bild speichern** jedes gespeicherte Bild an die Siderea-App weiterschicken, damit du es auf iPhone und iPad im **Siderea Viewer** ansehen kannst. Schalte es mit der Checkbox **Beim Speichern an Siderea senden** in der Gruppe **Siderea** im Schritt *Speichern* ein; die Wahl bleibt erhalten. Sie gilt für jedes **Bild speichern**, für jeden Dateityp und auch im Schritt *Stack*. Die Gruppe gibt es nur auf dem Mac.

Siderea Planets schreibt in den Ordner *Siderea* in iCloud Drive, den auch Siderea Stack benutzt; iCloud Drive bringt die Dateien dann auf deine Geräte. Öffne Siderea Stack einmal, damit der Ordner existiert. Solange er fehlt, ist die Checkbox abgeblendet und die Gruppe sagt es.

Jede Aufnahme bekommt im Viewer ein eigenes Projekt, benannt nach der Aufnahme mit *· Planets* am Ende, damit es sich nie mit einem Siderea-Stack-Projekt gleichen Namens vermischt. Bei jedem Senden kommt eine Vorschau des Bildes ins Projekt: das Bild genau so, wie es gespeichert wurde (mit Farb- und Tonwerten, Spiegeln und Drehen, Zuschneiden und Skalieren), höchstens 2048 Pixel auf der langen Seite. Bei den drei FITS-Dateitypen wird zusätzlich die gespeicherte FITS-Datei vollständig mitgeschickt. Speicherst du noch einmal unter demselben Dateinamen, ersetzt das Bild im Projekt das alte und erscheint wieder, falls du es im Viewer ausgeblendet hattest.

Ein fehlgeschlagenes Senden lässt das Speichern nie fehlschlagen: Die Datei wird zuerst geschrieben, danach steht in der Statusleiste *JUPITER.tif gespeichert · an Siderea gesendet* oder *JUPITER.tif gespeichert · Senden an Siderea fehlgeschlagen:* mit dem Grund. Siderea Planets stimmt das Schreiben nicht mit dem Viewer ab: Ein Bild, das du im Viewer entfernt hast, kann wiederkommen, wenn iCloud Drive das Entfernen noch nicht auf deinen Mac geliefert hatte, als du erneut gespeichert hast.

## Beenden mit einem nicht gespeicherten Ergebnis

Das gestackte und das geschärfte Bild gehören nicht zur Projektdatei, und beim Schließen der App werden sie nicht geschrieben. Deshalb fragen das Öffnen einer anderen Aufnahme oder eines Projekts, ein neues Projekt (**Neues Projekt**), das Schließen des Fensters (der Schließen-Button, **Alt+F4** oder **⌘W** am Mac) und das Beenden *Nicht gespeichertes Ergebnis verwerfen?*, wenn der Stack oder das geschärfte Bild nach **Alles anwenden** noch nicht mit **Bild speichern** in eine Datei geschrieben ist. **Abbrechen** (die Vorgabe, auch Escape) lässt alles, wie es ist; **Verwerfen und öffnen**, **Verwerfen und neu beginnen**, **Verwerfen und schließen** oder **Verwerfen und beenden** macht weiter, und das Ergebnis ist weg. Die Frage kommt nicht, wenn noch nichts gestackt wurde, wenn der Stack gespeichert und danach nichts geschärft wurde oder wenn das geschärfte Bild gespeichert ist. Die Frage berücksichtigt nur, was im Fenster zu sehen ist: Eine Projektdatei bringt die Aufnahme und die Einstellungen zurück, nicht die Bilder.

Jedes Fenster fragt nach seinem eigenen Ergebnis: Das Schließen eines Fensters fragt nur nach dem, was dieses Fenster hält. **Beenden** fragt in jedem Fenster mit einem ungespeicherten Ergebnis, eines nach dem anderen; **Abbrechen** in einem davon stoppt das Beenden (siehe [Menüs und Einstellungen](menus-and-settings)).

## Ein Projekt speichern

Ein Projekt merkt sich deine Sitzung: die Aufnahme und die Einstellungen der Schritte (Einstellungen der Alignpoints, Stacking-Optionen, Wavelet-Layer, Farbe) und die Dateien von Darkframe, Flatfield und Referenzbild, siehe [Darkframe, Flatfield und Referenzbild](calibration). Speichere es mit **Projekt speichern…** in der Werkzeugleiste und öffne es später wieder mit **Projekt öffnen…**. Beide Buttons stehen rechts neben den Menüs; **Projekt speichern…** ist gesperrt, bis eine Aufnahme offen ist, und beide sind gesperrt, solange eine Berechnung läuft. Projektdateien enden auf `.sidereaplanets`. Ein Doppelklick auf eine Projektdatei öffnet sie (Mac: im Finder; Windows und Linux: im Dateimanager, nach der Installation mit Installer oder Paket), ebenso das Ziehen auf das Fenster. Läuft Siderea Planets unter Windows oder Linux schon, öffnet sich das Projekt in dem Fenster, in dem du zuletzt gearbeitet hast, wenn es noch keine Aufnahme hat, sonst in einem neuen Fenster.

Öffnest du ein Projekt und eine Aufnahmedatei wurde verschoben oder gelöscht, sagt dir Siderea Planets, welche Datei fehlt. Die Bilder selbst stehen nicht im Projekt; Align und Stack laufen auf der Aufnahme erneut. Ein Darkframe, Flatfield oder Referenzbild, dessen Datei verschoben oder gelöscht wurde, wird in der Statusleiste genannt und weggelassen. Der Schritt Wavelets bleibt gesperrt, bis Stack gelaufen ist; die Layer-Werte des Projekts bleiben deshalb für dieses erste gestackte Bild erhalten, auch wenn **Layer-Werte für neuen Stack behalten** aus ist; du siehst sie wieder, sobald sich der Schritt Wavelets öffnet. Ein zweites gestacktes Bild setzt die Layer wie gewohnt auf ihre Startwerte zurück.

## Wavelet-Schemata

**Schema speichern…** und **Schema laden…** im Schritt Wavelets (unter **Erweitert**) legen die Einstellungen der sechs Layer in einer kleinen Wavelet-Schemadatei mit der Endung `.rwv` ab. Lade sie wieder, um dieselben Layer-Werte zurückzuholen.

## Ausgerichtete und gemittelte Videos

Im Schritt Stack hat unter **Erweitert** die Gruppe **AVI erstellen** zwei Buttons, **Ausgerichtetes Video speichern…** und **Gemitteltes Video speichern…**. Beide setzen voraus, dass der Schritt Align erledigt ist, und nutzen die Alignpoints und die Frames, die nach **Beste Frames behalten** bleiben (die angehakten Frames der Frame-Liste). Nach dem Drücken wählst du im Dateidialog einen Namen; danach wird das Video mit Fortschrittsanzeige geschrieben, und **Abbrechen** und **Pause** wirken wie beim Stacken. Ein abgebrochenes oder fehlgeschlagenes Video hinterlässt keine Datei. Beide schreiben ein unkomprimiertes AVI in der Größe des Referenzframes, die Datei wird also groß; es gibt keinen Codec und keine Qualitätseinstellung. Die Größengrenze liegt bei 4 GiB; ein längeres Video bricht mit einer Meldung ab.

| Button | Was das Video enthält |
|---|---|
| Ausgerichtetes Video speichern… | Jeden verbleibenden Frame, auf den Referenzframe verschoben wie beim Stacken (*Geometrie korrigieren*, *Frame-Helligkeit angleichen* und *Nächste Punkte nutzen* wirken mit). Was ein Frame nicht abdeckt, ist schwarz. *Nach Qualität sortieren* stellt den besten Frame an den Anfang. |
| Gemitteltes Video speichern… | Einen gleitenden Mittelwert: Jeder Frame des Videos ist der Mittelwert aus n aufeinanderfolgenden ausgerichteten Frames (Feld *Mittelwert aus n Frames*), und das Fenster rückt jeweils um einen Frame weiter. Aus N Frames entstehen N − n + 1 Video-Frames; bei weniger als n Frames ein Frame mit ihrem Mittelwert. |

Die Geschwindigkeit des Videos ist *Bildrate (fps)* (Standard 25). Ist ein Darkframe oder Flatfield geladen, werden die Frames des Videos damit korrigiert, siehe [Darkframe, Flatfield und Referenzbild](calibration).
