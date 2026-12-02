# Stacking

Was Siderea Planets beim Stacken tut und warum. Bedienelemente und Standardwerte stehen in `docs/ui.md` (Stack-Reiter), der Ablauf
in `docs/workflow.md`. Die Regressionsprüfung gegen gespeicherte eigene Referenzergebnisse steht am Ende des Verfahrens.
Parameter, die gewählt und nicht hergeleitet sind, stehen als Entwurfsentscheidung da.

## Stand

Rechenkern, Tauri-Befehle und Anbindung an den Stack-Reiter sind fertig. Die Tests in `stack.rs` (18) laufen grün; der
Regressionstest gegen die gespeicherten eigenen Ergebnisse ist bitgleich (Schwelle 60 dB), siehe „Regressionsprüfung“. Die beiden Tests
der Untersuchung (`scatter_of_the_points_does_not_distort_the_frame`, `matches_at_the_limit_of_the_search_range_are_not_followed`)
waren gegen den Stand davor rot.

## Ablauf und Standardwerte

Aus `docs/workflow.md` und `docs/ui.md`:

- Gestackt wird im Schritt **Stack**, nach Align und Limit. Ausgerichtet wird beim Stacken selbst, es gibt keinen
  eigenen Optimierungsschritt.
- Optionen im Panel *Stacking options*: *Use Nearestby Alignpoints* = 3, *Correct geometry* an, *Normalization of
  frame intensity* aus, *Do not stack n pixels at the frameedge* = 0.
- Das Ergebnis ist ein **Mittelwert**, keine Summe: Die Werte des Summenbilds liegen im Bereich der Einzelframes
  (0..255 bei 8 Bit, 0,0..1,0 im Bildtyp `Image`).
- Vor dem Mitteln wird jeder Frame lokal verschoben (Verfahren unten), nicht einfach ohne Ausrichtung gemittelt.

## Das Verfahren

Umgesetzt in `crates/core/src/stack.rs`.

1. **Registrierung.** Jeder Frame wird mit `Reference::align_frame` gegen das Bezugsframe registriert. Das liefert
   je Alignpoint die Verschiebung `(dx, dy)`: Dort, wo das Bezugsframe an `p` etwas zeigt, zeigt der Frame es bei
   `p + (dx, dy)`. Punkte, die nicht verfolgt werden konnten, fehlen und zählen nicht, ebenso Treffer am Rand des
   Suchbereichs (`at_limit`): Sie sagen nur, dass die Bewegung mindestens so groß ist.
2. **Verschiebungsfeld** (bei *Correct geometry* an). Für jeden Pixel werden die *n* nächsten Alignpoints
   (*Use Nearestby Alignpoints*) gemittelt, mit Gewichten, die zum (n+1)-ten Punkt hin auf null fallen, damit das Feld
   nicht springt, wenn sich die Menge der nächsten Punkte ändert. Ausgewertet wird das Feld auf einem Raster von 4 px und
   dazwischen bilinear interpoliert, das spart bei tausenden Frames die Suche nach den nächsten Punkten pro Pixel.
   Bei *Correct geometry* aus gilt für den ganzen Frame der Medianversatz.
   **Vertrauen in die Punkte:** Das Feld folgt den Punkten nur so weit, wie ihre Abweichungen vom Frameversatz räumlich
   zusammenhängen. Jeder Punkt wird aus den anderen vorhergesagt (wie ein Pixel) und aus dem Frameversatz allein; das Vertrauen
   ist `1 − Fehler(Nachbarn) / Fehler(Frameversatz)`, auf 0..1 begrenzt (`coherence` in `stack.rs`), und das Feld ist
   `Frameversatz + Vertrauen × (Nachbarmischung − Frameversatz)`. Bei einer echten Verzerrung liegt es nahe 1, bei Streuung
   der Zuordnung bei 0, dann bewegt sich der Frame als Ganzes. Das ist eine Entwurfsentscheidung.
3. **Abtasten.** Der Frame wird an der verschobenen Stelle bilinear abgetastet (Entwurfsentscheidung; bilinear glättet etwas,
   bikubische Abtastung oder ganzzahlige Verschiebungen wären Alternativen).
4. **Mitteln.** Je Pixel werden die Werte aller Frames summiert, die den Pixel abdecken, und durch deren Anzahl geteilt.
   Am Rand, den nicht jeder Frame erreicht, gilt der Mittelwert der abdeckenden Frames. Ein Pixel ohne Abdeckung bleibt schwarz.
5. **Normalisierung** (Option): Jeder Frame wird mit `Mittel(Bezugsframe) / Mittel(Frame)` skaliert.
6. **Randabstand** (Option): Abtaststellen näher als *n* Pixel am Rand des Frames werden ausgelassen.

### Genauigkeit und Speicher

- Die Summe liegt in `f64`, die Zählung in `u32` je Pixel. Samples sind in `f32` auf `0..1` normiert; tausende 16-Bit-Frames
  laufen ohne Überlauf und ohne sichtbares Rundungsrauschen auf (Test mit 70 000 Frames voller Aussteuerung).
  Der Preis ist Speicher: 8 Byte je Messwert, bei 4096 × 4096 RGB etwa 400 MB. Bei Bedarf auf `f32` mit Blocksummen umstellen.
- Gestreamt wird in Stapeln von etwa einem Frame je Thread des Pools (Feld *CPUs*; bei sehr großen Frames weniger, höchstens
  1 GiB für zwei Stapel): Ein Thread liest die Datei der Reihe nach, und während ein Stapel bearbeitet wird, liest er den nächsten
  (`crates/core/src/batch.rs`). Im Stapel werden die Frames parallel registriert (`rayon`, über die Frames, nicht nur über die
  Alignpoints) und dann in der Reihenfolge der Auswahl addiert, parallel nach Bildzeilen. Das Summenbild ist deshalb bitgleich zu
  dem, das Frame für Frame entsteht, und hängt nicht von der Zahl der Threads ab (Tests in `stack.rs` und
  `crates/session/tests/parallel.rs`). Fortschritt zählt 1, 2, 3, ... und kommt je Stapel gesammelt; Abbruch und Pause greifen
  nach einem Stapel (vorher nach jedem Frame, aber nur mit der Arbeit eines Frames auf wenigen Kernen). Gleiches gilt für
  Align; Save Aligned/Integrated arbeiten weiter Frame für Frame. Im Speicher liegen höchstens zwei Stapel und die Summen.
- Frames anderer Größe oder Kanalzahl werden ausgelassen und nicht mitgezählt (`StackResult::frames`).

### Schnittstelle für Folgetickets

- `planets_core::stack::stack_sequence(...) -> StackResult { image: Image, frames: u32 }`. Das Ergebnis ist der
  gewöhnliche Bildtyp `Image` (`f32`, `0.0..=1.0`, verschachtelte Kanäle), dieselbe Größe und Kanalzahl wie das Bezugsframe.
- `Stacker` (`new`, `add_aligned`, `finish`) nimmt Frames samt schon berechneter `FrameAlignment` entgegen. Damit lässt sich
  später das Ergebnis von *Align* wiederverwenden statt neu zu registrieren; `stack_sequence` registriert derzeit selbst.
- `stack::psnr(a, b)` ist die Messgröße der Regressionstests (Spitzenwert 1,0, bei 16 Bit also 65535).
- Frontend: `app/src/stack.ts` (Handler `stack` in `app/src/actions.ts`, über `runJob`), Anfrage aus dem Fensterzustand in
  `app/src/logic/stack.ts`. Das Bezugsframe steht in `session.referenceFrame`; *Set Alignpoints* muss es setzen,
  bis dahin gilt Frame 0.
- Sitzung: `planets_session::Session::stack` und `stacked_image` (`crates/session/src/stack.rs`) halten das letzte Summenbild; die
  Tauri-Befehle `stack`, `stacked_image`, `cancel_stacking`, `pause_stacking` sind dünne Hüllen darüber, Ereignis `stack-progress`.

### Warum das Vertrauen

Die Versätze der einzelnen Alignpoints streuen bei weichen Aufnahmen gegenüber dem Frameversatz: Bei der Testaufnahme R1 (Jupiter) um
median 3,4 bis 4,4 px (90 %-Wert 5,8 bis 6,7 px), 20 bis 30 von 78 Punkten liegen am Rand des Suchbereichs von ±5 px, und benachbarte
Punkte haben unabhängige Abweichungen. Die Korrelationswerte sind dabei hoch (im Mittel 0,88): Das Bild ist weich, die Korrelation hat
einen breiten Rücken, und das Maximum landet irgendwo darauf. Eine so große, unzusammenhängende Verzerrung ist bei einem Planeten
nicht echt. Folgte das Feld solchen Punkten, würde Bildinhalt aus hellen Bereichen weggeschoben und das Summenbild gleichmäßig dunkler.
Mit dem Vertrauen (Abschnitt Verfahren, Punkt 2) bewegt sich der Frame bei unzusammenhängender Streuung als Ganzes; bei einer echten,
zusammenhängenden Verzerrung folgt das Feld den Punkten (Test `local_correction_follows_a_coherent_distortion`).

Treffer am Rand des Suchbereichs werden ausgelassen, weil `PointShift::at_limit` ausdrücklich sagt, dass die Bewegung dort größer sein
kann. Bei R1 ändert das am Ergebnis fast nichts.

**Was das für weiche Aufnahmen heißt:** Die Standardeinstellung liefert dort praktisch den Frameversatz-Stack (das Vertrauen liegt
nahe 0). Die lokale Korrektur wirkt bei einer Aufnahme mit starker Luftunruhe. Die Ursache der Streuung liegt in der Zuordnung der Punkte
(*Set Alignpoints*/*Align*: weiche Strukturen, breiter Korrelationsrücken), nicht im Stacken; eine robustere Zuordnung (Punkte nach Schärfe der
Korrelationsspitze wählen oder gewichten) würde die lokale Korrektur auch bei weichen Aufnahmen nutzbar machen.

### Regressionsprüfung

Tests: `crates/io/tests/stack_reference.rs` (Stack), `align_reference.rs` (Alignpoints, Qualitätsreihenfolge), `quality_reference.rs`
(Qualitätsmaß an einem Fall mit bekannter Schärfe, `docs/quality-measure.md`), `wavelet_reference.rs` und `color_reference.rs`
(`docs/wavelets.md`). Sie vergleichen das Ergebnis mit gespeicherten Ergebnissen **dieses Programms** für Referenzfall R1
(Jupiter-Testaufnahme `re-local/testdata/astropix/JUPITER.AVI`), die in `re-local/reference-own/` liegen. `re-local/` ist nicht in Git; fehlt
die Aufnahme oder `reference-own`, werden die Tests übersprungen (in einem Worktree findet der Test das `re-local/` des Haupt-Checkouts selbst,
sonst zeigt `PLANETS_RE_LOCAL` darauf). Die Tests fangen Änderungen am Verhalten ab; ob das Verhalten richtig ist, sagen sie nicht.

1. Alignpoints auf Frame 1 mit Standardwerten setzen und Standard-Schwelle, registrieren, alle 10 Frames stacken (Limit behält bei R1 alle).
2. Das Ergebnis auf 16 Bit runden (wie *Save image*) und gegen `jupiter-stack.tif` vergleichen: PSNR mit Spitzenwert 65535.
3. Schwelle: **≥ 60 dB**. Bei gleichem Code ist das Ergebnis bitgleich (unendlich dB; im Debug- und im Release-Bau am Mac gemessen).
   Gleitkomma-Unterschiede zwischen Plattformen (FMA, Bibliotheksmathematik, Summenreihenfolge) liegen weit über 90 dB, ein Prozent
   Helligkeit sind 54 dB, ein Graustufenwert von 255 über das ganze Bild 48 dB: 60 dB trennt beides.
4. Alignment: `jupiter-align.json` hält Zahl der Kandidaten und der Alignpoints (Toleranz ±2, weil Schwellen auf Gleitkommawerten sitzen) und
   die Qualitätsreihenfolge der Frames (bester Frame gleich, Spearman-Korrelation > 0,95).

**Erzeugen der Referenzen.** `scripts/gen-reference.sh` führt den `#[ignore]`-Test `generate_the_reference_results`
(`crates/io/tests/reference_gen.rs`) im Release-Bau aus. Er rechnet die aktuelle Pipeline über `JUPITER.AVI` und schreibt `jupiter-stack.tif`,
`jupiter-wavelet-default.tif`, `jupiter-wavelet-l1-10.tif`, `jupiter-l1-10.rwv`, `jupiter-align.json` sowie `jupiter-degraded-stack.tif` und
`jupiter-degraded-align.json` nach `re-local/reference-own/`
(Pipeline und Vergleich benutzen dieselben Funktionen in `crates/io/tests/common/mod.rs`). Das Skript nur **nach einer gewollten, geprüften
Änderung an den Algorithmen** aufrufen, danach die Abweichung ansehen (`cargo test -p planets-io --release --test stack_reference --test
wavelet_reference --test align_reference -- --nocapture` vor dem Erzeugen zeigt, wie weit sie ist) und die Kanalmittel in
`color_reference.rs` nachziehen, falls sich der Stack ändert. Nie neu erzeugen, um einen roten Test grün zu machen, dessen Ursache man nicht kennt.

Letzter Lauf (2026-11-27, Referenzen frisch erzeugt): Stack und beide Wavelet-Ergebnisse **unendlich dB** (bitgleich), Qualitätsreihenfolge
1, 3, 10, 2, 8, 9, 4, 5, 6, 7, 87 Kandidaten und 78 Alignpoints.

Mit PLANETS-23 glättet das Qualitätsmaß das Bild vor dem Messen (`docs/quality-measure.md`). Die Reihenfolge von R1 wird dadurch 1, 10, 2, 3, 8, 4, 9, 5, 7, 6
(Spearman 0,94 zur bisherigen); Stack und Wavelet-Ergebnisse bleiben bitgleich, weil der Stack von R1 alle Frames nimmt. `jupiter-align.json` und
die beiden `jupiter-degraded-*` sind danach neu zu erzeugen.

## Darkframe und Flatfield

Umgesetzt in `crates/core/src/calibration.rs` (Rechnung), `crates/io/src/calibration.rs` (Dateien), `crates/session/src/calibration.rs`
(Zustand der Sitzung), Befehle in `app/src-tauri/src/calibration_commands.rs`, Oberfläche im Schritt Open, Gruppe *Calibration*.

**Wo gerechnet wird.** Jeder Frame wird kalibriert, **wenn er aus der Aufnahme gelesen wird** (`Session::read`): Set Alignpoints,
Align, Limit, Stack, *Save Aligned*, *Save Integrated* und die Anzeige des Frames arbeiten alle mit dem kalibrierten Frame. Die
Aufnahmedatei bleibt unverändert. Ohne Darkframe und Flatfield liest `read` den Frame unverändert.

**Rechnung** (Samples `0,0..=1,0`, `Calibration::calibrate`), je Pixel und Kanal in dieser Reihenfolge:

1. `v = max(v − dark, 0)`: Darkframe abziehen, nicht unter Schwarz.
2. `v = min(v / gain, 1)`: durch den Gain des Flatfields teilen, nicht über Weiß.

**Normiertes Flatfield** (`normalized_flat`): Der Gain ist das Flatfield, **je Kanal durch den eigenen Mittelwert geteilt**, damit der
mittlere Gain 1 ist. Das Flatfield gleicht also nur das Licht aus (Vignettierung, Staubschatten) und ändert die Gesamthelligkeit nicht.
Weil jeder Kanal durch seinen eigenen Mittelwert geteilt wird, nimmt es auch einen Farbstich der Lichtquelle des Flats heraus. Gains
unter `FLAT_FLOOR = 0,1` (tote Pixel, Staubschatten ohne Licht) werden auf 0,1 gehoben, damit ein Frame dort höchstens zehnfach
verstärkt wird (Entwurfsentscheidung). Ein Flatfield mit Mittelwert 0 in einem Kanal wird abgelehnt („the flatfield is black …“).
**Das Darkframe wird nicht vom Flatfield abgezogen:** wer ein eigenes Flat-Dark braucht, zieht es vorher ab und lädt das fertige Flat.

**Dateien.** Ein Darkframe oder Flatfield ist **ein Standbild** (BMP, JPEG, TIFF, PNG, FITS) oder der **Mittelwert aller Frames** eines
Videos (AVI, SER) oder einer Bildserie (`planets_io::calibration::load_master`, Frame für Frame gelesen, Summe in `f64`). Frames
verschiedener Größe oder Farbe in einer Serie werden abgelehnt.

**Passung.** Darkframe und Flatfield müssen in Breite, Höhe und Kanalzahl (Mono oder Farbe) zum Frame 0 der Aufnahme passen; sonst wird
die Datei abgelehnt und nichts geladen. Die Meldung nennt beide Größen („the darkframe is 48×48 with 1 channel (gray), the recording
is 96×96 with 1 channel (gray)“). Wird eine andere Aufnahme geöffnet, bleibt, was zu ihr passt, und was nicht passt, wird verworfen
(`CalibrationState::keep_only_fitting`); das Fenster liest danach mit `calibration_info` nach.

**Folgen für die Ergebnisse.** Laden, Ersetzen und Entfernen ändern jeden Frame. Die Ergebnisse von Align und alles darauf (Limit,
Stack, Wavelets, Farbe, Speicherbilder) werden verworfen (`Session::forget_results`, wie bei einem neuen Align); die Alignpoints
bleiben. Das Fenster tut dasselbe (`discardResults`, Schritt fällt von aligned auf points zurück) und liest den gezeigten Frame neu.

**Projektdatei.** Abschnitt `calibration`: `{ "darkframe": [Pfade], "flatfield": [Pfade], "reference": Pfad | null }`, die Pfade, aus denen
geladen wurde (die Bilder stehen nicht in der Datei). Beim Öffnen werden die Dateien neu geladen (`restoreCalibration`); fehlt eine, steht
das in der Statusleiste, und der Rest des Projekts öffnet sich. Ältere Dateien ohne den Abschnitt öffnen ohne Kalibrierung.

**Tests.** `crates/core/src/calibration.rs` (Rechnung, Normierung, Reihenfolge, Grenzen, Mittelwert), `crates/io/src/calibration.rs`
(Dateien), `crates/session/tests/calibration.rs` (Anzeige, Stack, Passung, Verwerfen, andere Aufnahme),
`app/src/calibration.test.ts` (Fenster und Projekt). Alle waren zuerst rot.

## Referenzbild

Normalerweise ist das Frame, das beim Drücken von *Set Alignpoints* gezeigt wird, das Bezugsframe: Die Alignpoints liegen auf ihm, und
alle Frames werden an ihm ausgerichtet (`StackSettings::reference_frame`). Ein **Referenzbild** ersetzt dieses Frame durch ein geladenes
Bild. Geladen wird im Schritt Alignpoints unter Advanced (Gruppe *Reference Image*).

**Festlegung.**

- Ein **Standbild** (BMP, JPEG, TIFF, PNG, FITS), genau in Breite, Höhe und Kanalzahl der Aufnahme (gleiche Prüfung wie bei Darkframe und
  Flatfield, Name „reference image“). Ein Video oder eine Serie wird abgelehnt (`planets_io::calibration::load_reference`).
- Es wird **unverändert** benutzt, Darkframe und Flatfield wirken nicht auf es: Es ist ein fertiges Bild (zum Beispiel der gespeicherte
  Stack eines früheren Laufs) und wurde schon kalibriert, wenn es aus kalibrierten Frames entstand.
- `Session::reference_picture(index)` liefert es statt `read(index)`. Das gilt für **Set Alignpoints** (die Punkte werden auf dem
  Referenzbild gesucht, die übergebene Frame-Nummer ist ohne Belang), **Align**, **Stack**, *Save Aligned* und *Save Integrated*
  (Registrierung gegen das Referenzbild; der Stack liegt dort, wo der Planet im Referenzbild liegt) und **De-rotate images**.
- Die Helligkeitsangleichung (*Even out frame brightness*) gleicht auf den Mittelwert des Referenzbilds an (`Stacker::new` nimmt ihn aus dem
  Bezugsbild).
- **Derotation:** Das Referenzbild hat keine eigene Zeit. Es gilt als zur Referenzzeit aufgenommen, der Mitte der behaltenen Frames, auf
  die alle Frames gedreht werden; sein Versatz ist 0 (`Plan::reference_offset`). Die Scheibe wird auf ihm gemessen. Ohne Referenzbild
  zählt die Zeit des Bezugsframes.
- **Neues oder entferntes Referenzbild verwirft die Alignpoints** (sie lagen auf dem alten Bezug) und alles darauf: im Backend
  `Session::forget_alignment`, im Fenster Rückfall auf den Schritt `loaded`.
- **Anzeige:** Der Bildbereich zeigt es im Schritt Alignpoints und im Schritt Stack, bis es einen Stack gibt (`showsReference` in
  `app/src/logic/calibration.ts`), mit der Beschriftung *Reference image · ‹Name›*; die Frame-Leiste fehlt im Schritt Alignpoints dann.
  In Align und Best Frames zeigt der Bildbereich weiter die Frames.
- **Projektdatei:** nur der Pfad, im Abschnitt `calibration` (siehe oben).

**Tests.** `crates/session/tests/calibration.rs` (Punkte und Ausrichtung gegen das Bild, Größe, Verwerfen, unkalibriert),
`crates/session/tests/derotation.rs` (`a_loaded_reference_image_counts_as_taken_at_the_middle_of_the_recording`: ohne den Versatz 0 liegt
der Stack bei 27,9 dB, der Test verlangt über 30 dB), `app/src/calibration.test.ts`.

## Histogramm nach dem Stacken strecken

*Stretch histogram after stacking* im Schritt Stack (Advanced, Einstellung `stretchHistogram`, `StackSettings::stretch_histogram`).
`planets_core::tone::stretch_to_full_range`: Das Summenbild wird **linear so gedehnt, dass sein dunkelster Wert 0 und sein hellster Wert 1
wird**. Dunkelster und hellster Wert werden über **alle Kanäle zusammen** gesucht und für alle Kanäle gleich angewendet, damit der
Farbabgleich bleibt (`(v − min) / (max − min)`, begrenzt auf 0..1). Es gibt kein Abschneiden von Ausreißern (anders als *Auto* der
Histogram-Karte): das Summenbild ist ein Mittelwert, ein einzelner heißer Pixel überlebt dort nicht als Spitze. Ein Bild ohne Spanne
(alle Werte gleich) und eines, das schon von 0 bis 1 reicht, bleibt unverändert. Die Dehnung geschieht in `Session::stack` unmittelbar
nach dem Stacken, **vor** dem Weitergeben an Wavelets, Farbe und Export: Sie ist Teil des Summenbilds, das *Save Image* im Schritt Stack
schreibt. Aus- und wieder Anschalten braucht einen neuen Stack. *Save Aligned* und *Save Integrated* sind Videos von Frames und strecken nicht.

**Tests.** `tone.rs` (`the_full_range_stretch_*`), `crates/session/tests/calibration.rs` (`the_stack_can_be_stretched_to_the_full_range`),
`app/src/logic/stack.test.ts`.

## Derotation

Planeten drehen sich während der Aufnahme: Jupiter in 9 h 55 min 40,6 s (System II), Saturn in 10 h 33 min 38 s (System III), Mars in
24 h 37 min 22,7 s. *De-rotate images* ist ein Häkchen im Stack-Reiter; die Rechnung ist ein eigener Entwurf, geprüft gegen JPL Horizons und gegen
synthetische Szenen (unten). Code: `crates/core/src/planet.rs`
(Ephemeride), `derotate.rs` (Scheibe messen, Frame drehen), `stack.rs` (`stack_sequence_derotated`), `crates/session/src/derotate.rs`
(Zeiten, Plan, Angaben für das Panel), SER-Zeitstempel in `crates/io/src/ser.rs`.

**Zeit je Frame.** SER: der Nachspann der Datei hat je Frame einen 64-Bit-Wert in .NET-Ticks (100 ns seit 0001-01-01, UTC); er gilt nur,
wenn alle Werte zwischen 1990 und 2100 liegen (Kameras ohne Uhr schreiben Nullen), der Kopf (`DateTimeUTC`) liefert sonst die Startzeit.
Alles andere (AVI, Bildserien): Startzeit plus Frame-Nummer durch Bildrate. Die Startzeit gibt der Nutzer an; der Vorschlag ist die
Änderungszeit der Datei minus Länge der Aufnahme (die Datei wurde zuletzt am Ende geschrieben), er ist nur ein Vorschlag.
Mehrere verkettete Videos: haben alle Teile SER-Zeitstempel, gelten die aneinandergehängten Zeitstempel. Sonst ist die Zeit eines
Frames Startzeit plus Versatz seines Teils plus Frame-Nummer im Teil durch dessen Bildrate. Den Versatz liefern die Starts der Teile
(SER-Startzeit oder Änderungszeit minus Länge) relativ zum ersten — aber nur, wenn jeder Teil frühestens 1 s vor dem Ende des
vorigen beginnt (Entwurfsentscheidung: eine Kopie gibt allen Dateien dasselbe Datum, dann sagen die Daten nichts über die Pausen);
sonst folgen die Teile lückenlos aufeinander. Der Vorschlag für die Startzeit ist der Start des ersten Teils.
Ohne Bildrate und ohne Zeitstempel (SER ohne Nachspann) gibt es keine Zeiten: Fehler „De-rotation needs time stamps or a frame rate, and this recording has neither“.
Bezugszeit ist die Mitte zwischen dem ersten und dem letzten der ausgewählten Frames; das Bezugsframe, auf dem die Alignpoints stehen,
wird auf diese Zeit gedreht, bevor das `Reference` entsteht, sonst folgten die Alignpoints Strukturen, die gewandert sind.

**Achse.** Aus den mittleren Bahnelementen von Erde und Planet (Meeus, *Astronomical Algorithms*, 2. Aufl., Tabelle 31.A, auf das Äquinoktium
des Datums bezogen), der Lichtlaufzeit (Kap. 42, 43, 45) und dem IAU-Pol (Jupiter 268,0566° / 64,4953°, Saturn 40,589° / 83,537°, Mars
317,681° / 52,886°, jeweils mit der Änderung je Jahrhundert) folgen `D_E` (Breite der Erde im Planetensystem, bei Saturn Meeus' `B`) und der
Positionswinkel `P` des Nordpols. Störungen, Nutation und Aberration fehlen. Gegen **JPL Horizons** (geozentrisch, 0 h UT, 10 Daten von 1992
bis 2030 je Planet, Test `agrees_with_jpl_horizons_over_forty_years`): größte Abweichung **0,23° bei `D_E`** (Saturn 2026) und **0,32° bei
`P`**; Jupiter bleibt unter 0,02° bei `D_E`. Meeus' Beispiele (Test `meeus_worked_examples`, Toleranz 0,15° bis 0,3°; das Buch lag beim Schreiben nicht vor, die Zahlen sind deshalb zusätzlich gegen Horizons abgeglichen):
Jupiter 16.12.1992 0 h: `D_E` −2,48°, `P` 24,80°; Saturn 16.12.1992: `B` 16,42°, `P` 6,74°; Mars 9.11.1992: `D_E` 12,43°, `P` 347,64°. (Meeus' `D_E` ist die Breite des
Richtungsvektors zur Erde; Horizons' „ObsSub-LAT“ ist die planetographische Breite der Scheibenmitte und größer, `tan D_E = (1 − f)² tan φ`.)
Zeitbasis ist UTC statt TT (69 s, ohne Wirkung).

**Scheibe.** Im Bezugsframe: Otsu-Schwelle auf dem 3 × 3-geglätteten Grauwert, größter 4-zusammenhängender Fleck, Löcher gefüllt (dunkle
Bänder), Randpunkte jeweils auf halbem Weg zwischen Fleckpixel und Außenpixel (Punkte am Bildrand fallen weg, der Planet ist dort
abgeschnitten). An diese Punkte wird die Ellipse angepasst, die der Planet zeigen muss: Achsenverhältnis `sqrt(sin² D + (1 − f)² cos² D)`,
Richtung aus `P` und „Camera angle“ (zuerst Positionswinkel, dann gegebenenfalls Spiegelung, dann Kamerawinkel; Orientierung: bei Norden
oben ist Osten links). RANSAC (600 Dreierproben, deterministisch) findet die Ellipse, auf der die meisten Randpunkte liegen, wenige
Tukey-Schritte (Grenze 3 px) verfeinern sie: so ziehen ein Terminator (Mars) oder ein Mondrand nicht. **Saturn:** angepasst wird die
Vereinigung aus der Kugel (`1`, `k`) und der Außenkante des A-Rings (2,27 Äquatorradien, Verhältnis `|sin D|`); jeder Punkt gehört zum
Modell, dem er näher liegt, beide haben dieselbe Mitte und dasselbe `a`. Grenzen: der Ring muss sich von der Kugel abheben (die
Schwelle verläuft an der Außenkante des A-Rings, ± 1–2 % im Radius), eine Ringkante von fast 0° Neigung ist nur eine Linie (das Modell
wird dort auf `|sin D| ≥ 0,03` gehalten). Jeder weitere Frame: Mitte = Mitte der Bezugsscheibe plus Verschiebung seines Flecks
(Schwerpunkt) gegen den des Bezugsframes; das hebt alles auf, was die Schwelle der Form antut (Phase, Ring).

**Drehung.** Ein Pixel der Scheibe wird auf das abgeplattete Rotationsellipsoid zurückverfolgt (orthografische Projektion, Abplattung
0,06487 / 0,09796 / 0,00589), um Δλ = 360° · Δt / Periode um die Achse gedreht (Δt = Zeit des Frames minus Bezugszeit, die Oberfläche
läuft linksherum vom Nordpol aus gesehen, ein Merkmal wandert also vom Ost- zum Westrand: Test `the_wrong_direction_is_clearly_worse`),
zurückprojiziert und bilinear abgetastet; Pixel außerhalb der Scheibe bleiben, bei Δt = 0 wird der Frame unverändert (bitgleich)
zurückgegeben. Quelle hinter dem Limb (Tiefe ≤ 0) → Pixel bleibt. Saturn: wo der Ring vor der Kugel liegt (Strahl zum Beobachter
schneidet die Ringebene zwischen 1,239 und 2,27 Radien), bleibt der Pixel, am Ziel wie an der Quelle. Läuft im Batch vor `align_frame`,
parallel über die Frames (`rayon`), Frame für Frame gestreamt wie bisher; für Δt = 0 ist das Ergebnis bitgleich zum Stack ohne Derotation
(Test `without_time_differences_de_rotation_changes_nothing`). Nicht modelliert: Schatten des Rings und der Kugel, Wind
(Merkmale, die gegen die Oberfläche driften), Änderung von `D_E` und `P` während der Aufnahme (Hundertstelgrad in einer Stunde).
*Save Aligned* und *Save Integrated* derotieren nicht.

**Prüfung.** Synthetische, texturierte, abgeplattete Kugel (Bänder, Flecken, Sturm; Strahlverfolgung im Kamerasystem, unabhängig von den
Formeln des Moduls), PSNR nur innerhalb der Scheibe gegen das Bild zur Bezugszeit:

| Fall | mit Derotation | ohne |
|---|---|---|
| Jupiter (`D_E` −2,5°, `P` 24,8°), Frame 5 min später | 43,8 dB | 30,5 dB |
| Saturn mit Ring (`B` 19°), Frame 10 min später | 34,3 dB | 26,2 dB |
| Jupiter, Stack aus 3 Frames über 10 min, Bezug die Mitte (Kern) | 58,7 dB | 37,7 dB |
| dasselbe über die Sitzung mit einer SER-Datei samt Zeitstempeln | 52,1 dB | 35,6 dB |

Δt = 0 ist bitgleich; die falsche Drehrichtung ist um mehr als 10 dB schlechter; Kamerawinkel und Spiegelung sind mit einer um 40°
gedrehten und einer gespiegelten Szene geprüft. Alle neuen Tests waren zuerst rot (Stub oder umgekehrtes Vorzeichen, siehe Ticket).

**Laufzeit** mit `SaturnVideo.avi` (800 × 600, 3051 Frames, 30 fps, alle Frames, 12 Kerne, optimierter Bau): ohne Derotation 8,5 und 11,0 s,
mit Derotation 10,7 und 9,7 s (zwei Läufe je Fall; der Unterschied liegt im Rauschen der Plattenzugriffe). In dieser Aufnahme dreht sich
Saturn nur um 0,9°: das Panel sagt „Too short to matter“.

## Nicht umgesetzt

Nicht Teil von Siderea Planets und **aus der Oberfläche genommen** (PLANETS-27), samt den Einstellungen im Datenmodell:

- Eine andere **Ausgabegröße** des Stacks (*StackSize*: kleinste gemeinsame Fläche, größte Fläche, Region). Der Stack hat immer die
  Größe der Frames.
- **Resampling** (Bell, Bspline, Lanczos, Mitchell, Faktor) und **Drizzling**, die das Ergebnis vergrößern.
- Bei *Create AVI* die Auswahl von **Codec** und **Kompressionsqualität**, **andere Bildgrößen**, **Vorfilter** und die Methode
  *Compressed* des gemittelten Videos. Das Video ist immer unkomprimiert in der Größe des Bezugsframes (`docs/formats.md`, „Create AVI“).
  *Create AVI* selbst (*Save Aligned*, *Save Integrated*) ist gebaut.
- Stackgraph und Stacklist (*Show Stack Graph*, *Show Stack List*, weiter gesperrt).

Ältere Projektdateien, die die entfernten Schlüssel noch im Abschnitt `stack` tragen, öffnen ohne Fehler: Beim Öffnen werden nur Schlüssel
übernommen, die es gibt (`mergeKnown`).

## Offene Punkte

- Interpolation und Gewichtung der nächsten Punkte: bei weichen Aufnahmen ohne Wirkung (nur Frameversatz). Das gewichtete Mittel der nächsten
  Punkte gibt ein lineares Feld nicht exakt wieder (Fehler bis etwa 0,4 px bei Rasterpunkten); eine lokale Ebene durch die Punkte
  wäre genauer, wurde nicht umgesetzt, weil sie bei R1 nichts ändert.
- Der Stack registriert in `Session::stack` neu und liest die Ergebnisse von *Align* dort nicht (nur *Save Aligned* tut es); der Kern
  kann beides (`Stacker::add_aligned`).
- „Tests erst rot“: Der Regressionstest war rot (43,92 dB gegen 45), die beiden Tests der Untersuchung gegen den Stand ohne
  Vertrauen und ohne `at_limit`-Filter ebenfalls. Die übrigen Tests in `stack.rs` wurden nicht gegen kaputte Varianten geprüft.
