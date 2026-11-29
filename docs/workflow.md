# Ablauf

Der Weg von der Aufnahme zum geschärften Bild in Siderea Planets. Bedienelemente, Werte und Bereiche stehen in `docs/ui.md`,
das Aussehen der Schritte in `docs/design.md`, die Rechnung in `docs/stacking.md` und `docs/wavelets.md`.

## Überblick

Die Schrittleiste oben im Fenster zeigt sieben Schritte, das Panel links nur den offenen Schritt mit seiner Aktion:

```
Open ► Alignpoints ► Align ► Best Frames ► Stack ► Wavelets ► Save
Select     Set          Align   Keep Best    Stack   Do All     Save
Recording… Alignpoints          Frames                          Image
```

Jeder Schritt hat einen Zustand: erledigt (✓), nächster offener Schritt, möglich oder gesperrt. Ein Schritt lässt sich erst
anwählen, wenn der vorige gelaufen ist; nach jedem Lauf öffnet sich der nächste offene Schritt von selbst. Die Zustände und das
Verhalten beim erneuten Ausrichten stehen in `docs/design.md`, Abschnitt „Zustände“. Hinter dem Schritt Best Frames steckt die
Funktion *Limit* des Rechenkerns (`crates/session/src/align.rs`); die Namen im Code und in den Tickets sind deshalb „Limit“.

## 1. Laden (Open)

1. **Select Recording…** (Werkzeugleiste oder Schritt Open, auch per Drag and Drop auf das Fenster) öffnet einen Dateidialog
   „Open file(s)“. Dateitypen siehe `docs/formats.md`. *Recent Recordings* öffnet eine der zuletzt benutzten Aufnahmen.
2. Nach dem Laden erscheint das erste Frame im Bildbereich. Rechts in der Schrittleiste stehen Größe, Frame-Zahl und Codec,
   unten die Frame-Leiste mit *Go to frame*, Pfeiltasten und einem Regler über alle Frames („Frame 5 of 10“).
3. Ob die Aufnahme farbig ist, erkennt die App am Inhalt (Mono oder Farbe) und setzt danach das Häkchen **Color**; eine Rückfrage gibt
   es nicht.
4. Danach ist **Set Alignpoints** möglich. **Align**, **Keep Best Frames** und alle weiteren Schritte sind gesperrt.
5. Optional, im Schritt Open unter *Calibration*: ein **Darkframe** und ein **Flatfield** laden. Jeder Frame wird dann beim Lesen kalibriert
   (Darkframe abziehen, durch das normierte Flatfield teilen), alle folgenden Schritte arbeiten mit den kalibrierten Frames. Einzelheiten und
   Grenzen: `docs/stacking.md`, „Darkframe und Flatfield“.

## 2. Alignpoints, Align und Best Frames

### 2.1 Set Alignpoints
- Setzt automatisch Ausrichtungspunkte auf das aktuelle Frame, als rote Punkte über dem Bild. Ist unter Advanced ein **Referenzbild**
  geladen, setzt es sie stattdessen auf dieses Bild, und Align und Stack richten alle Frames daran aus (`docs/stacking.md`, „Referenzbild“).
- Wie viele Punkte entstehen, hängt von *Min. distance between points*, *Min. distance from image edge*,
  *Brightness measure* mit *Min. brightness* und *Max. brightness* und vom Regler *Threshold* ab. Eine Region (**Draw Region**) schränkt
  die Punkte auf einen Bildausschnitt ein.
- Die Beschriftung über dem Regler wechselt von „Threshold“ zu „Threshold · n points“, das Feld *Number of alignpoints* zeigt n. Der Regler
  reicht nach dem Setzen von 0 bis zur Zahl aller Kandidaten: links bleiben mehr Punkte, rechts weniger.
- Danach ist **Align** möglich.

### 2.2 Align
- Richtet alle Frames an den Alignpoints aus und bewertet dabei die Qualität jedes Frames.
- Fortschritt erscheint in der Statusleiste („Aligning frame: n“, Prozentbalken) und im Fenstertitel („Siderea Planets · Align 40%“).
  Zum Schluss steht in der Statusleiste „Alignment finished“ mit benötigter und verbleibender Zeit.
- Danach ist **Keep Best Frames** möglich. **Set Alignpoints** und **Align** bleiben bedienbar: Man kann nach Limit, Stack und
  Wavelets andere Punkte, eine andere Region oder eine andere Boxgröße ausprobieren, ohne die Aufnahme neu zu öffnen. Ein neuer Lauf
  verwirft Limit, Stack, Wavelet-Ergebnis, Farbanpassung und Frame-Auswahl (Einzelheiten in `docs/design.md`, Abschnitt „Zustände“).
- Mit *Show ▾ ▸ Show Frame List* erscheint die Frame-Liste, sortiert nach Qualität (bestes Frame oben), jedes Frame mit
  Häkchen. Mit *Show Quality Graph* erscheint ein Liniendiagramm mit Qualität und Differenz je Frame.

### 2.3 Keep Best Frames (Limit)
- Begrenzt die Frames nach den Einstellungen des Schritts. Standard: *At least % of the best quality* = 80.
- Die App wechselt danach **selbst in den Stack-Schritt**. Die Statusleiste meldet „Keeping n of m frames“ und
  „n frames will be stacked · weakest kept: x%“, wobei x die Qualität des schwächsten behaltenen Frames in Prozent des besten ist
  (Prozentwerte der Frame-Liste; Entwurfsentscheidung).
- Im Bild erscheinen die Alignpoints als gelbe Kreise mit grünen Strichen. Die Striche zeigen den mittleren Versatz des Punkts.
- *Go to Best Frame* zeigt das beste Frame der Rangliste und öffnet den Schritt Alignpoints, damit man alle Frames auf dieses
  Frame ausrichten kann.

### 2.4 Scan Frames und Estimate Rotation (Entwurfsentscheidung)

Beide Optionen stehen im Schritt Align unter Advanced (Gruppe *Alignment Setup*); *Keep points inside the scan frame* steht im Schritt
Alignpoints (Gruppe *Point Placement*). Die Beschreibung ist unsere eigene Festlegung.

**Scan Frames.** Der Scan Frame ist ein Rechteck im Bild, das sagt, **wo Align die Verschiebung der ganzen Frames sucht**: die grobe
Korrelation auf dem verkleinerten Bild und, bei *Align by center of gravity*, der Helligkeitsschwerpunkt. Was außerhalb liegt, zählt
dafür nicht, etwa ein heller Mond oder Stern am Rand, der den Schwerpunkt oder die Suche anzieht.

- Der Schalter *Scan Frames* im Segment *Alignment mode* funktioniert wie *Draw Region*: gedrückt zeichnet der nächste Zug im Bild den
  Scan Frame (gepunktetes Rechteck in `--info`, solange er existiert), nochmals gedrückt entfernt er ihn. Er lässt sich wie die Region nur
  vor Align ändern. *No Align* bleibt gesperrt.
- Für die Drift-Suche ersetzt der Scan Frame die Region (R.o.Interest). Die Region legt Punkte **und** Drift-Suche fest; der Scan Frame nur
  die Drift-Suche: die Punkte dürfen auch außerhalb liegen und werden dann an der gefundenen Drift gesucht. Beim Schwerpunkt gilt nur
  der Scan Frame; die Region wirkte dort nie und tut es weiter nicht.
- Align und Stack (auch *Save Aligned/Integrated*) nehmen denselben Scan Frame. Er gehört zur Sitzung, nicht zur Projektdatei, wie die Region.
- **Keep points inside the scan frame** (Häkchen, aus) lässt nur die Punkte in Gebrauch, die im Scan Frame liegen (linke und obere Kante
  gehören dazu, rechte und untere nicht). Es wirkt wie der Threshold-Regler auf die gesetzten Punkte, ohne neues Set Alignpoints:
  beim Setzen, beim Zeichnen oder Entfernen des Scan Frames und beim Umschalten des Häkchens, solange der Schritt Alignpoints der letzte
  gelaufene ist; nach Align stehen die Punkte fest. Der Regler behält seinen Bereich, die Zahl der Punkte im Panel ist die der übrigen. Bleibt
  kein Punkt, sagt die Statusleiste es. Ohne Scan Frame ändert das Häkchen nichts.

**Estimate Rotation.** Gemeint ist die Drehung des **Bildfelds** über die Aufnahme (ein Gerät, das die Feldrotation nicht ausgleicht), nicht
die Eigendrehung des Planeten; die behandelt *De-rotate images* (`docs/stacking.md`).

- Modell: ein Punkt `p` der Referenz wandert um `t + (R(θ) − 1)·(p − c)`. `c` ist die Mitte der gefundenen Punkte, `t` die Verschiebung des
  Frames in `c`, `θ` der Winkel in Bildkoordinaten (y nach unten): positiv dreht im Uhrzeigersinn auf dem Bildschirm.
- Anpassung nach kleinsten Quadraten: mit `q = p − c` und der Bewegung `v = q + d − mittel(d)` ist `θ = atan2(Σ q×v, Σ q·v)`; `t` ist der Median
  der Bewegungen nach Abzug der Drehung. Punkte am Rand ihres Suchbereichs gehen nicht ein; Punkte, die mehr als das 2,5-fache der
  mittleren Abweichung (mindestens 0,5 px) vom Modell abliegen, werden bis zu zweimal verworfen. Unter drei Punkten gibt es keinen Winkel.
- Ablauf je Frame: erst wie bisher (Drift, dann jeder Punkt in *Max. point shift*), dann die Anpassung, dann werden die Punkte um die vom
  Modell vorhergesagte Stelle erneut gesucht, bis zu zweimal und nur solange sich die (gerundeten) Stellen ändern. So bleiben auch Punkte am
  Rand des Felds im Suchbereich, die allein durch die Drehung weiter als *Max. point shift* wandern (3° bei 150 px Abstand sind 8 px).
- Verwendung: `shift` ist die Bewegung in `c`. `difference` und die grünen Striche nach Limit messen die Abweichung der Punkte vom Modell,
  also die Verzerrung ohne die Drehung. Stack und *Save Aligned* drehen das Frame mit zurück: ohne *Correct geometry* als starre Drehung samt
  Verschiebung, mit *Correct geometry* ist das Modell die Grundlage des Verschiebungsfelds. Align und Stack lesen das Häkchen beide.
- Anzeige: je Frame der Winkel in Grad in der Frame List (*Show Frame List*), in der Statusleiste nach Align „Alignment finished · field
  rotation −0.40° to 1.20°" (kleinster bis größter Winkel der Aufnahme), unter 0,05° „no field rotation found"; ist kein Winkel zu bestimmen
  „field rotation not known: too few alignpoints were found".
- Grenzen: jedes Frame wird für sich angepasst, es gibt keine Glättung über die Zeit. Die Suchfenster der Punkte drehen nicht mit; bei mehreren
  Grad sinkt die Korrelation etwas, weil das Muster in der Box gedreht ist. Das Häkchen kostet bis zu dreimal so viel Suche je Frame.

## 3. Stack

- **Stack** summiert die behaltenen Frames. Die Statusleiste meldet danach „Stacked n frames · 1024×680“ und
  „Value range 0–255“, im Bild steht das Summenbild.
- Optional, vor dem Stacken einstellbar: die Stacking Options (*Use nearest points*, *Correct geometry*, *Even out frame
  brightness*, *Stretch histogram after stacking*, *De-rotate images*, *Ignore edge pixels*). Das Ergebnis hat immer die Größe der Frames.
- Unabhängig vom Stacken lassen sich ausgerichtete oder gemittelte Sequenzen als AVI speichern (Gruppe *Create AVI* unter Advanced).
- Der Schritt Wavelets ist nach dem Stacken möglich.

## 4. Wavelets

- Das Summenbild erscheint im Bildbereich. Links liegt der Schritt Wavelets mit 6 Ebenen, rechts das Panel *Adjustments*
  (Histogram, Gamma, RGB-Abgleich, Color Mixing und weitere) mit *Contrast/Brightness*; **Adjust ›** oben im Bild blendet es ein und aus.
- Verschiebt man einen Ebenen-Regler, rechnet die App die Vorschau neu („Updating preview…“, danach „Preview calculated in n ms“).
  Die Vorschau rechnet nur im quadratischen Bereich in der Bildmitte, der *Preview area* (Settings, Standard 512 Pixel), sichtbar mit
  *Show Preview Area*.
- **Update Preview** rechnet die Vorschau mit den aktuellen Einstellungen neu. **Do All** wendet sie auf das ganze Bild an; mit dem
  Häkchen *Run Do All automatically* geschieht das kurz nach jeder Änderung.
- Wavelets gilt als erledigt, solange das Ergebnis von Do All zu den aktuellen Werten passt. Ändert man danach eine Ebene, ist
  Wavelets wieder der nächste offene Schritt.
- Update Preview ist nur die Vorschau; gespeichert wird das Ergebnis von **Do All** mit denselben Werten: *Save Image* holt Do All
  vor dem Schreiben nach, wenn es für die aktuellen Werte nicht gelaufen ist. Die Werte selbst stehen in der Projektdatei
  (Abschnitt `wavelet`) und gelten nach *Open Project…* wieder.
- Wavelet-Einstellungen lassen sich als Schema speichern und laden (*Save Scheme…*, *Load Scheme…*), Dateiformat siehe `docs/formats.md`.
- *Realign with Processed* und *Stack Again* sind angelegt, aber noch ohne Funktion (gesperrt).

## 5. Save

- **Save Image** schreibt das geschärfte Bild mit den Farb- und Tonwerten der Adjustments in die gewählte Datei (Formate siehe
  `docs/formats.md`). Ist das Ergebnis von Do All veraltet, wird Do All vorher nachgeholt; Save ist deshalb schon nach Stack
  möglich.
- Der Schritt Save zeigt außerdem die Gruppen *Crop* (Bild auf ein Rechteck zuschneiden) und *Size* (Größe der Datei nach Flip and
  Rotate und Resize Image).
- Der Schritt gilt als erledigt, solange das gespeicherte Bild dem aktuellen Do-All-Ergebnis entspricht; jede Änderung an den
  Wavelet-Werten, ein neuer Stack oder ein erneuter früherer Schritt nimmt den Haken wieder weg.

## 6. Ergänzende Funktionen außerhalb der Schritte

- **Recent Recordings**: zuletzt geöffnete Aufnahmen.
- **Open Project…** und **Save Project…** (Werkzeugleiste): die Aufnahme, die Einstellungen einer Sitzung und die Dateien von Darkframe,
  Flatfield und Referenzbild als Projektdatei,
  siehe `docs/formats.md`.
- **Settings**: *Preview Area*, *Theme*, *Show Advanced Controls* (öffnet den Abschnitt Advanced in jedem Schritt), *Show CPU and Memory
  Usage*. Einträge ohne Funktion sind gesperrt und unter „Not available yet“ zusammengefasst.
- **Cancel** und **Pause** unterbrechen laufende Berechnungen (Align, Stack, Update Preview, Do All, AVI-Speichern). **CPUs** legt die
  Zahl der Threads fest; Standard ist die Zahl der logischen Kerne.
- Fortschritt und Abbrechen gelten für Align, Stack, Do All und die AVI-Läufe.
