# Wavelet-Schärfung

Was der Rechenkern (`crates/core/src/wavelet/`) tut und warum. Bedienelemente und Standardwerte stehen in `docs/ui.md`, der Ablauf in
`docs/workflow.md` (Abschnitt 4), das Schemaformat in `docs/formats.md`. Was gegen gespeicherte eigene Referenzergebnisse geprüft ist
und was nicht, steht im letzten Abschnitt „Regressionsprüfung und PSNR-Schwelle“; alles andere ist Entwurfsentscheidung.

## Modell

Das Bild wird in sechs Detailebenen und einen Rest zerlegt. Jede Ebene enthält die Strukturen einer Größenordnung (Ebene 1 die
feinsten). Jede Ebene bekommt Verstärkung, optional Entrauschen, dann wird alles wieder addiert:

```
Ebene_n    = Basis_n − Glätten(Basis_n, Abstand_n, Sharpen_n)
Ergebnis   = Bild + Σ_n ( Gain_n · Denoise(Ebene_n) − Ebene_n )      // der Rest bleibt unverändert
```

`Basis_1` ist das Bild. Jede weitere Basis ist das geglättete Bild der Ebene davor; nur beim Filter Gaussian beginnt Ebene 2 beim mit
B3-Spline geglätteten Bild (Abschnitt Glätten). Ebene 1 enthält so bei Gaussian das ganze feinste Pixelrauschen, das ihr schmaler Kern erreicht, die
Ebenen 2 bis 6 enthalten nur Strukturen ihrer Größe. Die Ebenen ergänzen sich daher nicht mehr zu „Bild − Rest“, solange der Filter Gaussian ist; das
macht nichts, denn die Summe über `Gain · … − Ebene` ändert das Bild nur, wo ein Regler abweicht.

Bei neutralen Einstellungen (alle Regler 1.0, Denoise 0) liefern die Ebenen **bitgleich** das Eingabebild (`wavelet::process`).
Danach folgt die Tonkennlinie (nächster Abschnitt); erst sie macht *Do All* und die Vorschau zum fertigen Ergebnis.
Jeder Farbkanal wird für sich gerechnet, solange *Colour* an und *LRGB* aus ist (Abschnitt Colour und LRGB). Ebenen, die nichts ändern, kosten nichts; hinter der letzten
veränderten Ebene wird nicht weiter zerlegt.

### Glätten

Getrennter 3- bzw. 5-Tap-Kern (erst waagerecht, dann senkrecht), Taps `Abstand_n` Pixel auseinander
(à trous), Bildränder durch Wiederholen der Randpixel. *Sharpen* einer Ebene bestimmt die Breite ihres Kerns (`Structure::taps`); je größer, desto
mehr zieht die Glättung von den Nachbarn heran und desto mehr vom Feinen bleibt in der Ebene hängen. Der Regler bestimmt allein die Verstärkung.

| Wavelet filter | Kern (eindimensional), `s` = Sharpen | Hinweis |
|---|---|---|
| Gaussian (Standard) | `s/2 · (1 − s) · s/2`, `s` auf 0 … 0,5 begrenzt; Standard 0,1 = `0.05 · 0.90 · 0.05` | Standardwert durch den Regressionstest für Ebene 1 gedeckt; `s = 0` glättet nichts (Ebene leer), `s = 0,5` ist der Binomialkern `1 2 1 / 4`, darüber würde der Kern kein Tiefpass mehr |
| Default | `t` mal B3-Spline `1 4 6 4 1 / 16` plus `(1 − t)` mal Identität, `t = s / 0,1` auf 0 … 1,6 begrenzt; Standard = B3-Spline | Entwurfsentscheidung; bei `t = 1,6` ist der mittlere Tap 0 |

| Waveletscheme | Abstand der Taps in Ebene `n` (n ab 0) | Hinweis |
|---|---|---|
| Linear (Standard) | `Initial + n · (1 + Step)`, mit Standardwerten 1, 2, 3, 4, 5, 6 | Ebene 1 und die Ebenen 2 bis 6 bei Gaussian (angehoben) durch den Regressionstest gedeckt |
| Dyadic (2^n) | `Initial · 2^n`: 1, 2, 4, 8, 16, 32 | Entwurfsentscheidung, nicht gegen eine Referenz geprüft |

**Warum Ebene 2 bei B3 beginnt (Gaussian).** Der Standardkern `0.05 · 0.90 · 0.05` zieht nur 10 % von den Nachbarn heran; auch mit größerem Abstand
bleibt jedes Pixelrauschen im geglätteten Bild fast erhalten und gelangt in jede Ebene. Gemessen an weißem Rauschen (512 × 512) lagen so 96 / 69 / 61 / 71 / 75 / 69 %
der Leistung von Ebene 1–6 bei Perioden von 2 bis 4 Pixeln: wer Ebene 2 oder 3 verstärkte, verstärkte das feinste Rauschen mit, und Denoise auf Ebene 1
erreichte es nicht. Ebene 1 selbst muss mit dem Standardwert bitgleich bleiben (der Wert ist durch den Regressionstest gedeckt und die Einstellungen aus
der Praxis bauen darauf auf), setzt man aber bei Ebene 2 mit dem davon geglätteten Bild fort, enthält das noch die Hälfte des feinsten Rauschens
(gemessen 76–92 % in Ebene 2). Deshalb beginnen die Ebenen ab 2 beim Bild, das einmal mit dem B3-Spline (Abstand 1) geglättet ist: das feinste Rauschen
kommt dort nicht mehr vor. Ebene 2 liegt damit bei etwa 21 %, Ebene 3 bis 6 bei höchstens 6 % ihrer Leistung bei 2 bis 4 Pixeln (Tests
`the_finest_noise_stays_in_layer_one_with_the_default_settings` und `…_in_the_dyadic_scheme_too`; Schwellen 30 % und 10 %). Der Preis: der Anteil
des feinsten Rauschens, den Ebene 1 mit ihrem schmalen Kern nicht erreicht, gehört zu keiner Ebene, bleibt also vom Regler unberührt (wie
zuvor, nur dass er jetzt auch nicht mehr in den Ebenen 2 bis 6 steckt). Der Filter Default (B3) braucht das nicht: sein Kern entfernt das feinste Rauschen
schon in Ebene 1, die Ebenen bleiben eine lückenlose Folge geglätteter Bilder.

Wegen des Taps-Abstands hängt ein Pixel des Ergebnisses von Pixeln höchstens `Σ Abstand · Reichweite` entfernt ab, bei Gaussian ab Ebene 2 dazu zwei Pixel für
den B3-Spline (Standard 23 px, Dyadic mit Gaussian 65 px). Das ist eine obere Schranke, keine genaue Reichweite: bei Gaussian liegt Ebene 1 nicht in der Kette der
Glättungsschritte, aus der die Ebenen ab 2 entstehen, die wirkliche Reichweite ist um den Beitrag von Ebene 1 kleiner (22 bzw. 64 px); beim Filter Default ist sie genau.
Diesen Rand (`Structure::margin`) rechnet die Vorschau mit. Der Test `the_margin_makes_the_composed_area_equal_to_the_whole_image_in_float_linear` (und `…_dyadic`) vergleicht das
Fließkomma-Ergebnis des erweiterten Ausschnitts mit *Do All* auf dem ganzen Bild (Toleranz 1e-6, Ebenen 2 bis 6 angehoben, Sharpen 0,5); ein um zwei Pixel zu kleiner Rand fällt dort durch,
im 8-Bit-Vergleich der Vorschau nicht.

### Tonkennlinie

Das Bild bekommt auch bei neutralen Reglern eine leichte Tonkennlinie. Sie wird am Ende von *Do All* und der Vorschau angewendet
(`wavelet/output.rs`, `output_curve`), nach den Ebenen und vor dem Zurückholen der Farbe bei LRGB:

```
y = 0,988231 · x + 0,015595 · x³          x, y auf 0…1 bezogen, x vorher auf 0…1 begrenzt, y höchstens 1
```

Eigenschaften der Kennlinie, wie der Code sie anwendet:

| Punkt | Festlegung |
|---|---|
| Ein Eingabewert gibt immer denselben Ausgabewert, für alle Kanäle gleich; es gibt keinen räumlichen Anteil | Entwurf: reine Punktabbildung |
| Form: ungerades Polynom dritten Grades ohne quadratischen Anteil. Eine freie Anpassung `a·x + b·x² + c·x³` an die Stützwerte ergibt `b ≈ −0,0005`, also null; ein Polynom zweiten Grades verfehlte bis zu 18 von 65535, dieses höchstens 3 | Die Koeffizienten sind angepasste Parameter (Test `the_curve_follows_the_reference_samples`, Toleranz 3 von 65535) |
| Wirkung: dunkelt die Mitten um etwa ein Prozent ab; Abstand zur Identität bis zu einer 8-Bit-Stufe (256 von 65535) um die Mitte des Wertebereichs der Stützwerte, in den Tiefen etwa 1,2 % | Entwurf |
| Bereich: die Stützwerte reichen nur bis 40063 (0,61). Darüber ist die Kurve eine Fortsetzung. Sie steigt weiter, erreicht bei 1,0 den Wert 1,0038 und wird dort auf 1 begrenzt | Entwurfsentscheidung |
| Auflösung: Der Code rechnet in Fließkomma und rundet erst beim Speichern; die Kennlinie wirkt also in 16-Bit-Auflösung, nicht auf einer 8-Bit-Treppe | Entwurf |

*Before* zeigt das Summenbild ohne die Kennlinie. Bei Graustufen wird sie auf alle Kanalzahlen gleich angewendet.

### Colour und LRGB

Die Häkchen *Colour* und *LRGB* (Align- und Stack-Reiter, ein Wert für alle Reiter, `docs/ui.md`) wählen `wavelet::ColourMode`:

| Colour | LRGB | `ColourMode` | Rechnung |
|---|---|---|---|
| an | aus | `Colour` | jeder Kanal für sich |
| an | an | `Lrgb` | Ebenen auf der Luminanz (`Image::to_luma`), danach Kennlinie, dann `color::with_luminance`: Farbton und Sättigung des Summenbilds, Luminanz = Ergebnis |
| aus | | `Gray` | Luminanz des Summenbilds, Ebenen, Kennlinie; das Ergebnis hat einen Kanal |

LRGB zählt ohne Colour nicht. Bei Bildern mit weniger als drei Kanälen (Graustufenaufnahmen) ändert sich nichts. Die Zuordnung folgt den
Namen der Häkchen (Entwurfsentscheidung).

### Einstellungen je Ebene

| Feld | Wirkung | Hinweis |
|---|---|---|
| Regler (Gain, −5.0 … 100.0, Reglerposition ÷ 10) | Faktor der Ebene, 1.0 = unverändert, 0 = Ebene entfernt, negativ kehrt sie um | Ebene 1 mit 10.0 und die Ebenen 2 bis 6 mit 5.0 / 10.0 / 8.0 / 6.0 / 4.0 durch den Regressionstest gedeckt |
| Sharpen (Standard 0.100) | Breite des Glättungskerns der Ebene (Abschnitt Glätten); der Regler wird nicht mehr davon skaliert | Entwurfsentscheidung; nur 0.100 ist durch den Regressionstest gedeckt |
| Denoise (Standard 0.00) | Soft-Threshold der Ebene vor der Verstärkung: Schwelle = `Denoise · σ`, σ nach dem Abschnitt Rauschmaß (je Kanal). 0 = aus | Entwurfsentscheidung |
| Häkchen | aus = Ebene bleibt unverändert (Gain 1, kein Denoise) | Entwurfsentscheidung |

Grenzen: Gain wird auf −5 … 100 begrenzt, Denoise auf 0 … 100, Sharpen auf 0 … `Filter::max_sharpen` (Gaussian 0,5, Default 0,16: darüber ändert sich der Kern nicht
mehr, Abschnitt Glätten), Initial Layer auf 1 … 64, Step Increment auf 0 … 64 (`WaveletSettings::clamped`); beim Tippen werden also beliebige Werte angenommen und
auf diese Grenzen gekürzt. Die Grenzen für Sharpen stehen im Kern als `MAX_SHARPEN_GAUSSIAN` und `MAX_SHARPEN_DEFAULT` (`settings.rs`) und im Frontend als
`SHARPEN_MAX` (`app/src/logic/settings.ts`); ein Test vergleicht beide. Das Feld nimmt die Grenze des gewählten Filters, beim Wechsel des Filters werden die Werte auf die
Grenze des neuen gekürzt, und Projekte und Schemata mit größeren Werten (aus der Zeit ohne Grenze) laden geklemmt; das Bild bleibt dabei dasselbe, denn der Kern hat sie ohnehin
nur bis zur Grenze genutzt.

### Rauschmaß

σ ist die robuste Standardabweichung der Ebene: 1,4826 · Median der Beträge (`noise::Probe::sigma`), je Kanal. Ein Planetenbild ist meist fast
rauschfreier Himmel, auf dem Planeten ist das Rauschen viel stärker; über das ganze Bild gemessen war σ beim Jupiter-Stack (Planet 22 % des Bildes) 2- bis 5-mal,
beim Saturn vom 2022-09-22 (Planet 1 %) 7- bis 720-mal zu klein, und derselbe Denoise-Wert wirkte je nach Planetengröße völlig verschieden. σ wird deshalb nur
auf den Pixeln des Objekts gemessen (Entwurfsentscheidung):

1. Helligkeit eines Pixels = Mittel seiner Kanäle im Bild, aus dem die Ebenen gebaut werden (also Luminanz bei LRGB und Gray).
2. Himmel = Median der Helligkeit, hell = 99,9. Perzentil (einzelne heiße Pixel setzen den Maßstab nicht); beide aus höchstens 65 536 gleichmäßig gewählten Pixeln.
3. Objekt = alle Pixel, deren Helligkeit mehr als 10 % des Wegs vom Himmel zum hellen Wert über dem Himmel liegt.
4. Ist der Unterschied zwischen Himmel und hellem Wert kleiner als 1e-5 (ebenes Bild), liegt er zwischen dem Zweifachen und dem Fünffachen des Himmelsrauschens, oder ist das
   Objekt kleiner als 256 Pixel, gilt das ganze Bild. Das Himmelsrauschen ist 1,4826 · (Himmel − unteres Quartil der Helligkeit); solange das Objekt weniger als die Hälfte des
   Bildes bedeckt, kommt es aus der dunkleren Hälfte der Pixel, die ein Objekt nicht verändert. Gauß-Rauschen allein erreicht am 99,9. Perzentil etwa das Dreifache seiner Breite,
   fünf Breiten brauchen also ein echtes Objekt (Obergrenze), und weniger als zwei Breiten gibt es mit einem Himmel nicht (Untergrenze, siehe Grenzfall „Objekt über der Hälfte“).
5. σ jeder Ebene folgt aus höchstens 65 536 gleichmäßig aus dem Objekt gewählten Pixeln (immer dieselben für alle Ebenen).

Grenzfall (Entwurfsentscheidung): Das Objekt muss mehr als 0,1 % des Bildes bedecken, sonst liegt das 99,9. Perzentil im Himmel. Auf rauschfreiem Himmel gilt dann das ganze
Bild (Schritt 4, Unterschied unter 1e-5); auf verrauschtem Himmel verhindert die Schwelle von fünf Himmelsrauschen, dass die obere Flanke des Himmelsrauschens als Objekt gewählt und σ
auf Himmelspixeln gemessen wird. Ein kleiner Mars oder Uranus auf großem Ausschnitt wird so wie ein Bild ohne Objekt behandelt, σ gilt dort für das ganze Bild und ist
vom Himmel bestimmt; ab einer Fläche von etwa 0,1 % des Bildes (ein Planet von 40 px Durchmesser auf 1280 × 960) trägt das Maß. Tests: `a_tiny_disc_on_a_noisy_sky_does_not_pick_the_upper_flank_of_the_sky_noise`,
`an_image_of_sky_noise_alone_is_measured_everywhere`, `a_disc_on_a_noisy_sky_is_still_found`.

Grenzfall „Objekt über der Hälfte“ (Entwurfsentscheidung): Bedeckt das Objekt mehr als die Hälfte des Bildes, liegt der Median auf dem Objekt, und das Himmelsrauschen ist dessen
Helligkeitsstreuung (oder die Stufe Himmel → Objekt), nicht Himmelsrauschen. Die Schwelle von fünf Breiten wäre dann fast immer unterschritten und würde das ganze Bild wählen.
Sie greift deshalb nur im Bereich, den Rauschen allein erreichen kann: der helle Wert liegt mindestens zwei Himmelsrauschen über dem Himmel (Gauß-Rauschen am 99,9. Perzentil
etwa 3,1; ein Verlauf oder eine Scheibe mit Limbverdunklung kommt auf unter 1,5). Ein Mond, der das Bild füllt, wird so wie vor der Schwelle gemessen: auf den Pixeln über
Median + 10 % des Wegs zum hellen Wert, also im Wesentlichen auf der helleren Hälfte des Objekts. Ein völlig ebenes Objekt über der Hälfte hat nichts über dem Median und gilt
als ganzes Bild. Grenze: ein Bild, dessen Helligkeit nur breit und nach oben begrenzt verteilt ist (gleichverteiltes Rauschen statt Gauß), ist von einem bildfüllenden Verlauf nicht
zu unterscheiden und wird wie dieser auf seiner helleren Hälfte gemessen. Tests: `a_disc_covering_two_thirds_of_the_image_is_measured_on_its_bright_part`,
`an_image_filled_by_a_brightness_gradient_is_measured_on_its_brighter_half`.

Die Wahl ist ein Maß, kein Segmentieren: der Schwellenwert 10 % lässt das Objekt samt Rand und dunklem Limb drin und den Himmel draußen; fehlt ein klarer Himmel (Mond füllt
das Bild), ist es die hellere Hälfte. Kanten sind in der Ebene stark, ändern den Median aber kaum.

**Vorschau gleich *Do All*.** *Do All* misst σ der Ebenen beim Durchlauf am ganzen Bild. Die Vorschau bekommt dieselben Werte: `Previewer` zerlegt einmal
das ganze Arbeitsbild (`noise_levels`, bis zur letzten Ebene mit Denoise) und behält die Werte, bis sich Waveletscheme, Filter, Initial Layer,
Step Increment, Sharpen, der Farbmodus oder die Zahl der entrauschten Ebenen ändern. Das kostet beim ersten Denoise ein Mal die Zerlegung des ganzen Bildes
(2048 × 2048: 170 statt 30 ms, dann wieder 4 ms je Reglerschritt); Regler und Denoise-Wert ändern σ nicht.

*Automatic*, *Hold Wavelet Setting*, *Use Linked Wavelets* und die Schaltfläche *Preview* je Ebene betreffen nur
die Bedienung und liegen nicht im Rechenkern.

## Vorschau und Do All

Maßnahmen aus `docs/gui-toolkit.md` (Spike):

- **Ausschnitt statt Gesamtbild**: `Previewer::render` verarbeitet nur den Bereich (*Processing Area*, Standard
  512 px, `Region::centered`) plus den Rand, den die Ebenen brauchen. Das Ergebnis ist pixelgleich zum
  entsprechenden Ausschnitt von `process`, auch mit *Denoise*: das Rauschmaß ist das des ganzen Bildes (Abschnitt Rauschmaß).
- **Ebenen bleiben erhalten**: Die Zerlegung (sechs Ebenen des Bereichs) wird nur neu gebaut, wenn sich Waveletscheme,
  Filter, Initial Layer, Step Increment oder Sharpen ändern oder der Bereich den gespeicherten verlässt. Ein Regler oder Denoise
  ändern nur die Summe; Ebenen, die nichts ändern, entfallen dabei ganz. Sharpen ist ein Feld, kein Regler: es baut die Zerlegung neu, sobald sich der wirksame Wert ändert (nach dem Klemmen auf die Grenze des Filters; zwei Werte über der Grenze haben denselben Kern und behalten Zerlegung und Rauschmaß).
- **RGBA mit `rayon`**: `rgba_region` wandelt zeilenweise parallel um und schneidet dabei den Bereich aus.
- **Übertragung**: per `invoke` mit Binärantwort (`tauri::ipc::Response`, kein JSON, kein Base64). Die Antwort hat 16 Byte Kopf
  (x, y, Breite, Höhe als u32 LE), dann RGBA. Ein Bild ohne Farbe (Mono-Aufnahme oder *Color* aus) schickt nur ein Byte je Pixel
  (`WaveletPreview::wire`); die Oberfläche erkennt das an der Länge und schreibt Rot, Grün und Blau gleich und Alpha 255, das Ergebnis
  ist pixelgleich (Tests `the_wire_form_of_…` in `crates/session/src/wavelet.rs`, `previewWire.test.ts`). Das spart bei 512 px 786 KB von 1 MB. Eigenes URI-Schema oder
  `Channel` sind **nicht umgesetzt**: beide laufen in Tauri über denselben Weg wie `invoke`, ein Gewinn ist nicht zu erwarten.
- **Zeichnen**: `ImageViewer` setzt bei einer Vorschau nur das geänderte Rechteck per `putImageData` auf die Canvas und
  setzt Größe und Inhalt der Canvas nicht mehr zurück (vorher: `canvas.width = …` und das ganze Bild bei jeder Vorschau, also bei
  1024×680 rund 2,8 MB statt 1 MB und jedes Mal ein neuer Zeichenpuffer). `logic/dirty.ts` sammelt die Rechtecke, bis der Viewer zeichnet
  (zwei Vorschauen in einem Tick), und fällt auf das ganze Bild zurück, wenn ein anderes Bild, eine andere Größe oder eine andere
  Canvas im Spiel ist.
- **Zusammenfassen**: unverändert, es läuft immer nur eine Anfrage; Änderungen währenddessen werden zu einer weiteren mit den
  neuesten Werten (`refreshPreview`). Veraltete Antworten werden trotzdem gezeichnet, sonst bliebe das Bild beim schnellen Ziehen stehen.
- **Messung im Fenster** (PLANETS-15): `PLANETS_PREVIEW_BENCH=<Aufnahme> PLANETS_PREVIEW_BENCH_OUT=<datei.json> <App>` startet die App,
  öffnet die Aufnahme (Bild 1 dient als Summenbild), rechnet Do All, bewegt den ersten Regler 100-mal nacheinander und 2 s ohne Warten
  auf das Bild, für drei Fälle (Bereich 512, ganzes Bild, *Color* aus), dann 3 s „Ziehen“ alle 8 ms, schreibt die Zeiten
  (`invoke`, Schreiben, Zeichnen, Bilder/s) und beendet sich (`app/src/previewBench.ts`). Gleiches Vorgehen unter Windows und Linux.
  Start der Release-App je Plattform (`<Aufnahme>` ist der Pfad einer Aufnahme, etwa `JUPITER.AVI`; die Umgebungsvariablen erbt
  der Prozess, deshalb die Binärdatei direkt starten und nicht über Finder, Startmenü oder Doppelklick):

  ```
  # macOS (Binärdatei im Bündel; ein lokaler Bau liegt unter target/release/bundle/macos/)
  PLANETS_PREVIEW_BENCH="<Aufnahme>" PLANETS_PREVIEW_BENCH_OUT="$PWD/bench-mac.json" \
    "/Applications/Siderea Planets.app/Contents/MacOS/planets-app"

  # Windows, PowerShell (die entpackte portable Exe; im Quellbaum target\release\planets-app.exe)
  $env:PLANETS_PREVIEW_BENCH = "C:\pfad\JUPITER.AVI"; $env:PLANETS_PREVIEW_BENCH_OUT = "$PWD\bench-windows.json"
  & ".\Siderea Planets.exe"

  # Windows, Git Bash (gleiche Datei)
  PLANETS_PREVIEW_BENCH="C:/pfad/JUPITER.AVI" PLANETS_PREVIEW_BENCH_OUT="$PWD/bench-windows.json" "./Siderea Planets.exe"

  # Linux (AppImage; ohne FUSE mit --appimage-extract-and-run)
  chmod +x Siderea-Planets_*_Linux-x64.AppImage
  PLANETS_PREVIEW_BENCH="$HOME/JUPITER.AVI" PLANETS_PREVIEW_BENCH_OUT="$PWD/bench-linux.json" ./Siderea-Planets_*_Linux-x64.AppImage
  ```

  Die App beendet sich nach dem Lauf selbst; die Datei aus `PLANETS_PREVIEW_BENCH_OUT` enthält den Bericht. Ohne diese Variable
  schreibt sie keine Datei und beendet sich trotzdem.
- **Messung in der Session** (Rust-Seite eines Reglerschritts, `WaveletPreview::wire` eingerechnet, in Farbe und ohne):
  `cargo test -p planets-session --release --test preview_timing -- --ignored --nocapture` (`crates/session/tests/preview_timing.rs`,
  braucht `re-local/testdata/astropix/JUPITER.AVI`, sonst übersprungen; Median gegen 50 ms).
- **Messung im Kern**: `crates/core/tests/wavelet_preview_timing.rs` (ignoriert, nur im Release-Build sinnvoll) misst einen
  Reglerschritt im 512-px-Bereich bei 1024×680 und 2048×2048 gegen 50 ms (20 Bilder/s). **Gemessen am 2026-11-11** (Release-Build, Tonkennlinie eingerechnet):
  1024×680: erste Vorschau 31,1 ms, Reglerschritt 4,8 ms (Median aus 15); 2048×2048: 27,5 ms und 3,7 ms. Auf dem Mac (M4 Pro)
  braucht ein Schritt in der Session 0,75 ms (Median, p95 0,9 ms, `crates/session/tests/preview_timing.rs`).
- **Gemessen am 2026-11-27, Mac (M4 Pro), Release-Build, WKWebView**, JUPITER.AVI (1024×680, Bild 1 als Summenbild) nach Do All,
  Median aus 100 Schritten (Zeitgeber der Webview auf 1 ms gerundet):

  | Fall | `invoke` | bereit (geschrieben und gezeichnet) | bis zum Bild (nächster Frame) | Vorschauen/s ohne Warten, vorher → nachher |
  |---|---|---|---|---|
  | Bereich 512, Farbe | 2 ms (p95 2–3) | 2 ms (p95 3) | 17 ms (ein Frame bei 60 Hz) | 545 → 590 |
  | ganzes Bild, Farbe | 2–3 ms | 3 ms (p95 4–5) | 17 ms | 367 → 390 |
  | Bereich 512, ohne Farbe | 1–2 ms | 2 ms | 17 ms | 636 → 694 |

  Beim Ziehen (Ereignis alle 8 ms, 3 s) kommen 247 von 253 Reglerereignissen als eigene Vorschau an, 60 Bilder/s, vorher wie nachher.
  Der Mac war schon vor den Änderungen weit unter den 50 ms; die Änderungen bringen dort rund 6–9 % mehr Durchsatz und keinen
  Unterschied in der Latenz. Die 38/49/79 ms der Windows-Messung (Anfrage bis Schreiben) liegen damit nicht im Kern (dort 4,8 ms,
  hier 0,75 ms) und nicht in `invoke` von WKWebView (2 ms). **Vermutung** (nicht gemessen): sie stecken in WebView2, in der
  Übertragung von rund 1 MB über `http://ipc.localhost` und im Zeichnen der vorigen Vorschau auf die GPU-Canvas, das die
  Hauptsache blockiert, während die nächste Antwort ankommt. Dagegen wirken die beiden Änderungen (Rechteck statt ganzes Bild und
  keine neue Canvas-Fläche; bei Mono-Aufnahmen ein Viertel der Bytes). Eine Zahl dafür liefert erst der Messlauf unter Windows;
  unter WebKitGTK gilt dasselbe in kleinerem Maß.

**Do All** (`wavelet::do_all`) rechnet das ganze Bild im Strom (drei Puffer, nicht sieben), dann Kennlinie und Farbbehandlung
(`output::finish`), und liefert ein auf 0…1 begrenztes Bild. Die Vorschau ruft dieselbe `finish`-Funktion auf ihrem Ausschnitt
auf, die Pixel sind gleich (Test `preview_equals_do_all_in_every_colour_mode`). Außerhalb der Processing Area zeigt das Bild
im Fenster weiter das Summenbild ohne Kennlinie, bis *Do All* gelaufen ist; am Rand der Area ist deshalb ein leichter
Helligkeitssprung zu sehen.

## Anbindung im Wavelet-Reiter (`app/src/wavelet.ts`, `app/src/logic/wavelet.ts`)

- Jede Änderung der Werte (Regler, Denoise, Sharpen, Häkchen, Scheme, Filter, Initial, Step), der Processing Area oder des
  Summenbilds fordert `wavelet_preview` für die Processing Area an (`processingArea` aus `logic/viewport.ts`, gleiche
  Rundung wie `Region::centered`). Es läuft immer nur eine Anfrage, weitere Änderungen werden zu einer zusammengefasst.
  Gerechnet wird nur im Schritt Wavelets (`previewWanted`), nicht im Schritt Save, und nicht, solange ein Do All für diese
  Werte und dieses Summenbild vorliegt: Sonst würde das Betreten von Save oder Wavelets das Ergebnis von Do All durch
  Summenbild plus Vorschau-Ausschnitt ersetzen und „Do All finished“ in der Statusleiste überschreiben
  (ein Prüflauf der App: Wechsel nach Save zeigte einen Vorschauwert von 79 ms statt „Do All finished“).
- Die Antwort wird in einen Puffer geschrieben, der eine Kopie des Summenbilds ist; `session.processedImage` teilt sich
  diesen Puffer, eine Vorschau kostet also nur den Bereich. Außerhalb der Processing Area bleibt das Summenbild.
- Die Statusleiste zeigt nach jeder Vorschau den Text des Schlüssels `wavelets.status.previewTime`: „Preview calculated in n ms“
  (deutsch „Vorschau in n ms berechnet“). Gemessen wird von der Anfrage (vor `invoke`) bis die Pixel im Bild stehen
  (`writePreview` und das neue `ImageData`); das Zeichnen des Viewers kommt danach und ist **nicht** enthalten (das misst
  der Messlauf als `draw`). Das ist die Messung der Übertragung, die
  `docs/gui-toolkit.md` verlangt; Messwerte stehen oben (Mac) beziehungsweise kommen aus dem Messlauf unter Windows.
- **Process** und **Do All** laufen über `runJob`. Do All ersetzt `session.processedImage` durch das ganze Bild.
- **Load Scheme / Save Scheme**: Dateidialog (Plugin `dialog`, Filter `.rwv`) in `pickSchemePath`.
- **Realign with Processed** ist nicht angebunden (gesperrt, „Not available yet“).
- Ohne gestapeltes Bild im Backend (`WaveletState::set_source` wurde nicht aufgerufen) meldet die Statusleiste
  „no image to sharpen“. Der Reiter ist ohne Stack ohnehin gesperrt.
- Automatic, Hold und Linked sind Entwurfsentscheidungen der Bedienung.

## Tauri-Befehle (`app/src-tauri/src/wavelet_commands.rs`)

Die Befehle sind dünne Hüllen über `planets_session::Session` (`crates/session/src/wavelet.rs`, dort Zustand und Rechnung).

Einstellungen gehen als JSON mit den Feldern von `WaveletSettings` (camelCase): `scheme` (`"dyadic"`/`"linear"`),
`filter` (`"default"`/`"gaussian"`), `initial`, `step`, `layers[6]` mit `enabled`, `gain`, `denoise`, `sharpen`.

| Befehl | Zweck |
|---|---|
| `wavelet_default_settings()` | Werte für *Reset Wavelets* |
| `wavelet_set_source_frame(index)` | Ersatz: Frame der Aufnahme als Bild des Reiters; im Ablauf setzt *Stack* die Quelle (`WaveletState::set_source`) |
| `wavelet_preview(settings \| null, area, mode)` | Vorschau mit Kennlinie und Farbbehandlung wie *Do All*; `mode` ist `"colour"`, `"lrgb"` oder `"gray"`. Antwort binär: x, y, Breite, Höhe (4 × u32 LE, der auf das Bild zugeschnittene Bereich), dann RGBA oder, bei einem Bild ohne Farbe, ein Byte je Pixel. `null` = unbearbeitet (*Before*) |
| `wavelet_do_all(settings, mode)` | ganzes Bild mit Kennlinie und Farbbehandlung; Antwort binär wie `read_frame` (Breite, Höhe als u32 LE, RGBA). Das Ergebnis bleibt in `WaveletState::processed()` für *Save image* |
| `save_wavelet_scheme(path, settings)` / `load_wavelet_scheme(path)` | `.rwv` schreiben und lesen |

## RGB Balance, Auto (eigener Entwurf)

**Auto** der Karte RGB Balance (`estimate_rgb_balance` in `crates/core/src/color.rs`, `Session::auto_rgb_balance`, Befehl `auto_rgb_balance`) bestimmt
die Gains, die Rot und Blau im Mittel auf den Pegel von Grün bringen. Es ändert das Bild nicht; die Karte trägt die Werte in ihre Felder ein.

1. **Gemessenes Bild**: die Quelle nach Deringing/Denoise/Maske, RGB Align und Color Mixing, aber **vor** der Balance (`Adjustments::before_balance`).
   Die Werte, die schon in der Karte stehen, ändern die Antwort daher nicht; Auto ist wiederholbar.
2. **Heller Teil**: Der Himmel eines Planetenbilds ist fast schwarz und sagt nichts über den Farbstich. Gemessen werden nur Pixel, deren
   Luminanz (0,299 R + 0,587 G + 0,114 B) mindestens 25 % des hellen Endes beträgt. Das helle Ende ist die Luminanz, unter der alle bis auf
   0,1 % der Pixel liegen (1024 Stufen), damit einzelne Hotpixel nicht bestimmen, was hell ist. Beide Anteile sind Entwurfsentscheidungen.
3. **Gains**: Mittelwert je Kanal über diese Pixel, `gain_rot = Mittel_grün / Mittel_rot`, entsprechend Blau, Grün = 1. Grün ist die
   Bezugsfarbe wie bei RGB Align. Die Gains werden auf 0 bis 2 (die 0 … 200 % der Regler) begrenzt.
4. **Neutral** bleibt die Balance bei Bildern mit weniger als drei Kanälen, ohne helle Pixel oder wenn ein Kanal im hellen Teil kein Licht hat.

Das Verfahren ist ein Grauabgleich auf dem Planeten (Graue-Welt-Annahme, nur über das Objekt): ein Planet mit echter Eigenfarbe (Jupiter) wird dadurch
auch grauer. Das ist gewollt als Ausgangspunkt, den man von Hand zurücknimmt; es gibt keine Annahme über die „richtige“ Planetenfarbe. Geprüft wird an
synthetischen Bildern (Scheibe mit bekanntem Farbstich, gefärbter Himmel, Grenzen, Wiederholbarkeit) und am Farbstack von Referenzfall R1
(`crates/io/tests/color_reference.rs`): nach dem Abgleich liegen die Kanalmittel über dem Planeten innerhalb von 2 %.

## Denoise/Deringing und Masking (eigener Entwurf)

Die Karten **Denoise/Deringing** und **Masking** des Adjustments-Panels sind ein eigener Entwurf, einfach gehalten und im Rechenkern
(`crates/core/src/refine.rs`) umgesetzt. Sie arbeiten auf zwei Bildern: dem **geschärften Bild** *S* (Ergebnis von Do All, in der Vorschau das
Summenbild mit der geschärften Processing Area) und dem **ungeschärften Summenbild** *R*, aus dem es entstanden ist (`ExportState::stack`).
Alle Schritte laufen vor RGB Align, Balance, Histogram, Gamma und Contrast/Brightness, sowohl für die Anzeige (`Session::apply_colors`, Histogramm)
als auch beim Speichern (`save` in `crates/session/src/export.rs`, nur für das Wavelet-Bild). Reihenfolge: **Deringing, Denoise, Maske**.
Stärke 0 (und Maske aus) gibt *S* **bitgleich** zurück; fehlt *R* oder hat es eine andere Größe, laufen Deringing und Maske nicht (ein Graustufen-*R* wird
für ein RGB-*S* auf drei Kanäle gebracht).

### Deringing

Der dunkle Ring am Planetenrand entsteht, weil das Schärfen neben einer starken Kante unter den Himmelswert fällt. Das Verfahren hebt
genau diese Unterschreitung an, und nur dort, wo eine starke Kante in der Nähe liegt:

1. Je Kanal und Pixel aus *R* das Minimum `lo` und das Maximum `hi` im Quadratfenster mit Radius `r` (1 bis 10 px, Standard 4), getrennt in zwei
   Durchläufen (waagerecht, senkrecht), am Bildrand abgeschnitten.
2. Kantengewicht `t = smoothstep((hi − lo − 0,10) / (0,30 − 0,10))`: unter 0,10 Kontrast keine Wirkung (Wolkenbänder und Krater haben 0,05 bis
   0,15), ab 0,30 volle Wirkung (ein Planetenrand hat 0,3 und mehr). Die Schwellen sind **geschätzt**, nicht gegen eine Referenz geprüft.
3. `S' = S + Stärke · t · max(0, lo − S)`. *S'* ist nie kleiner als *S*, und wo *S* ≥ `lo` ist, ändert sich nichts. Bei Stärke 100 % und
   vollem Kantengewicht liegt *S'* nie unter dem lokalen Minimum des ungeschärften Bildes *R* im Radius `r`.

Nur Unterschreitungen werden behandelt, nicht das helle Überschwingen im Planeten. Grenze des Verfahrens: ein Ring, der breiter als `r` ist,
bleibt in der Mitte stehen; dann hilft ein größerer Radius.

### Denoise

Kantenerhaltendes Entrauschen durch **Wavelet-Schrumpfung** über drei Größen (`refine::denoise`). Entwurfsentscheidung statt eines festen
bilateralen Filters (so bis 1.4.0: 5 × 5-Fenster, feste Helligkeitsgrenze σr 0,01 bis 0,15): ein bilateraler Filter kennt das Rauschen des Bildes nicht,
sein Fenster erreicht keine Rauschflecken von mehreren Pixeln, und bei starkem Rauschen bestimmt der verrauschte Mittelpixel die Gewichte (Huang/Fuh;
Prasa/Nicolls). Gemessen an Jupiter und Saturn (Abschnitt Gemessene Werte unten) lag das Rauschen nach dem alten Filter bei 91/82/65 % (Jupiter) und 99/98/96 % (Saturn)
bei 20/40/80 %; Kontrast und Wolkenbänder litten dabei nicht, die Einschätzung „Bänder werden wie Rauschen gemittelt“ stimmte also **nicht**, die Schwäche
und die feste Grenze stimmten.

1. Je Kanal wird das Bild mit dem B3-Spline (`1 4 6 4 1 / 16`, Tap-Abstand 1, 2 und 4) in drei Detailstufen und einen Rest zerlegt (wie die Ebenen,
   aber unabhängig von den Wavelet-Einstellungen). Stufe 3 reicht bis zu Flecken von etwa 8 Pixeln.
2. Das Rauschmaß σ der feinsten Stufe wird auf dem Objekt gemessen, genau wie bei *Denoise* der Ebenen (`wavelet::Probe`, Abschnitt Rauschmaß, aus dem Bild,
   das gerade entrauscht wird); σ der beiden gröberen Stufen folgt daraus mit den Verhältnissen für weißes Rauschen: `0,2254` und `0,0964`
   (gemessen an dieser Zerlegung; Starck und Murtagh geben dieselben Verhältnisse für den zweidimensionalen B3-Spline an).
3. Schwelle einer Stufe `t = 3 · s · σ_Stufe` (Stärke *s* von 0 bis 1). Ein Detailwert `d` wird zu `d · (1 − (t / d)²)` für `|d| > t`, sonst 0 (nicht-negative
   Garrote: stetig wie die weiche Schwelle, aber starke Details wie Planetenrand und schwache Bänder verlieren fast nichts; die weiche Schwelle nahm den Teststreifen bei 40 %
   7 statt 1 % Kontrast).
4. Ergebnis = Rest + geschrumpfte Details. Stärke 0 gibt das Bild bitgleich zurück (kein Durchlauf).

Das Maß der feinsten Stufe wird aus ihrem Median gewonnen und verfehlt bei **korreliertem** Rauschen (Flecken durch verstärkte Ebenen 2 und 3) den
Anteil, der in den gröberen Stufen steckt: solche Flecken gehen weniger weit zurück als weißes Rauschen (Test: von Fleckenrauschen bleiben bei 40 % 66 bis 70 % übrig, gemessen an zwanzig Mustern aus gleichverteiltem Rauschen, und 68 bis 74 %, wenn das Rauschen vor dem
Glätten normalverteilt ist; der alte Filter ließ am Muster des Tests 83 %; normalverteiltes weißes Rauschen: 46 %). Die Schranke 0,7 im Test
`denoise_reaches_noise_that_is_several_pixels_wide` gilt für sein festes Muster, nicht für jedes. Die Hilfe empfiehlt als Startwert 40 %.

Eigenschaften (Tests): Stärke 0 bitgleich; ein ebenes Bild bleibt eben; das Rauschen eines ebenen Feldes nimmt mit der Stärke ab; eine Kante mit
Kontrast 0,75 bleibt; Streifen mit Kontrast 0,05 und Rauschen 0,02 (16 Pixel breit): bei 40 % bleibt höchstens die Hälfte des Rauschens und mindestens 90 % des
Kontrasts (`denoise_removes_half_the_noise_of_a_weak_pattern_and_keeps_its_contrast`); dasselbe Verhältnis für schwaches und starkes Rauschen
(`denoise_acts_the_same_on_weak_and_strong_noise`); Flecken von einigen Pixeln gehen zurück (`denoise_reaches_noise_that_is_several_pixels_wide`); das Rauschmaß kommt
von der Scheibe, nicht vom rauschfreien Himmel (`denoise_measures_the_noise_on_the_planet_not_on_the_sky`). Das Testrauschen ist normalverteilt wie das
einer Aufnahme (Ausnahme: der Flecken-Test beginnt mit gleichverteiltem Rauschen, das nach dem zweifachen Glätten nahezu normalverteilt ist), damit das Rauschmaß auf Bildern ohne Objekt am ganzen Bild misst und nicht an einem nach Helligkeit abgeschnittenen Teil
(`the_noisy_test_images_without_an_object_are_measured_on_the_whole_image`, mit dem Fleckenbild; die Streifen mit dem schwächsten Rauschen gelten als Objekt und werden
als ganze Streifen gemessen).

### Maske

Beschränkt das Schärfen auf einen Bereich, meist die Scheibe:

1. Binärmaske aus der **Helligkeit von *R*** (Luminanz): 1 bei `L ≥ Schwelle / 255`, sonst 0 (Schwelle 0 bis 255, Standard 20).
2. Weiche Kante: Gauß-Unschärfe mit σ = `Feather / 2` Pixel (Feather 0 bis 50, 0 = harte Kante), abgeschnitten bei 3σ, Rand wiederholt. Ein überall
   gleiches Maskenbild bleibt exakt 0 oder 1 (Werte nahe 0 und 1 werden gesetzt).
3. **Invert** dreht die Maske um (`1 − m`).
4. Mischung: `S' = R + m · (S − R)`, bei `m = 0` genau *R*, bei `m = 1` genau *S*. Weil die Maske **zuletzt** wirkt, bleibt auch das
   Entrauschen und Entringen auf den maskierten Bereich beschränkt.

**Show mask** (nur Ansicht): `mask_overlay` legt die Maske blau (0,1 / 0,6 / 1,0; Deckkraft 0,55 bei Maske 1) über das Bild, Sitzungsmethode
`Session::refine_mask_overlay`. Das Bild unter der Einfärbung ist das Ausgangsbild der Karten, ohne die anderen Karten.

### Einbindung

- Werte: `RefineSettings` (Kern, serde mit `default`) im Feld `refine` von `ColorSettings` (Sitzung, `#[serde(default)]`: fehlt das Feld,
  bleibt das Bild unverändert).
- Projektdatei: eigener, optionaler Abschnitt `refine` neben `align`, `stack`, `wavelet` und `colour` (`denoise`, `deringing`, `radius`,
  `maskOn`, `threshold`, `feather`, `invert`; Show mask wird nicht gespeichert). Ein Projekt ohne den Abschnitt lässt die Werte der Karten,
  wie sie sind.
- Zurücksetzen: **Reset** in der Karte und `resetTone` (Restore) setzen auf „aus“; der Standard kommt aus dem Kern
  (`refine_default_settings`).

## RGB Align (eigener Entwurf)

Die Luft bricht das Licht wie ein schwaches Prisma: tief am Himmel liegen das rote und das blaue Bild eines Planeten gegeneinander verschoben
(atmosphärische Dispersion), am Rand zeigt sich ein roter und ein blauer Saum. Die Karte **RGB Align** verschiebt die Kanäle gegeneinander
zurück. Umgesetzt in `crates/core/src/color.rs` (`shift_channels` von Hand und gespeichert, `estimate_rgb_shifts` für **Auto**), Sitzung
`Session::estimate_rgb_align`, Befehl `estimate_rgb_align`.

**Entwurfsentscheidungen**

- **Verschiebung je Kanal in Pixeln, mit Dezimalstellen** (`RgbShifts`, ±20 px, Schritt 0,1 px in der Karte). Positives X verschiebt nach rechts,
  positives Y nach unten. Die Bildgröße bleibt gleich, Pixel von außerhalb wiederholen den Randpixel.
- **Abtastung bikubisch (Catmull-Rom), begrenzt auf den Wertebereich der 4 × 4 Nachbarn.** Eine bilineare Abtastung wäre einfacher, glättet aber bei
  einer halben Pixelverschiebung ein Muster mit 5 px Periode auf 81 % des Kontrasts und nimmt dem später geschärften Kanal Detail; Catmull-Rom hält
  mehr als 95 %. Die Begrenzung auf Minimum und Maximum der Nachbarn verhindert einen Ring neben dem hellen Planetenrand. Eine ganze
  Pixelverschiebung ist bitgleich eine Kopie. Eine Verschiebung im Fourier-Raum (Phasenrampe) wäre für bandbegrenzte Bilder exakt, wiederholt aber
  den Rand zyklisch und lässt neben dem Planeten Wellen laufen; deshalb nicht gewählt.
- **Auto: Kantenkorrelation gegen Grün.** Grün ist der Bezug, weil es bei den meisten Farbkameras der schärfste Kanal ist; Rot und Blau werden einzeln
  auf Grün gelegt. Verglichen werden nicht die Helligkeiten, sondern die **Gradientenbeträge** der Kanäle: Kanten haben alle Kanäle gemeinsam, auch wenn
  der Planet in Blau viel dunkler ist als in Rot. Für jede ganzzahlige Verschiebung bis **Max shift** (1 bis 20 px, Standard 5) wird die normierte
  Korrelation (Pearson) über den Überlapp berechnet (mindestens ein Viertel der Fläche, sonst wird die Verschiebung nicht gewertet); der Gipfel wird
  je Achse mit einer Parabel durch die drei Nachbarwerte auf Bruchteile eines Pixels genau gemacht. Findet sich keine Korrelation (flaches Bild), ist das Ergebnis 0.
- Das Ergebnis füllt die Felder der Karte; es wird **nichts** verborgen angewendet. Von Hand lässt es sich danach weiter ändern.
- **Reihenfolge:** als erster Schritt der Farb- und Tonwerte, vor Color Mixing und RGB Balance (`color::adjust`), sowohl in der Anzeige als auch beim
  Speichern. Graustufenbilder bleiben unverändert, die Schaltfläche ist dafür gesperrt.
- **Projektdatei:** die Werte stehen im Abschnitt `wavelet` unter `tone.shifts` (`red`, `green`, `blue`, je `x` und `y`) und `tone.maxShift`. Beim Laden werden sie auf die
  Grenzen der Karte gekürzt.

## Schemadateien

Wavelet-Schemata liegen im **`.rwv`-Format** (INI-Datei, `docs/formats.md`). Es gilt: Groß-/Kleinschreibung egal, fehlende Schlüssel
behalten ihren Standardwert, unbekannte werden ignoriert, Werte werden auf die Grenzen oben gekürzt, ein Fehler nennt die Zeile.
Geschrieben wird mit CRLF, byteidentisch zu einer Schemadatei im Format von `docs/formats.md` (Test `writes_the_reference_scheme_file`). Für *Available schemes* fehlen nur
Ordner und Dateidialog; Lesen und Schreiben stehen (`scheme::from_rwv`, `scheme::to_rwv`).
Die Datei speichert Gain mit einer Nachkommastelle und Sharpen und Denoise mit zwei (ganze Zahlen ×10 bzw. ×100); beim Schreiben wird darauf gerundet.

## Regressionsprüfung und PSNR-Schwelle

Die Tests in `crates/io/tests/wavelet_reference.rs` vergleichen das Ergebnis von *Do All* mit gespeicherten Ergebnissen **dieses Programms**
für Referenzfall R1 (Jupiter-Testaufnahme). Sie liegen in `re-local/reference-own/` (`jupiter-stack.tif` als Eingabe,
`jupiter-wavelet-default.tif`, `jupiter-wavelet-l1-10.tif` und `jupiter-wavelet-l2-6.tif` als Ergebnisse, `jupiter-l1-10.rwv` als Schema) und sind mit
`scripts/gen-reference.sh` erzeugt (Vorgehen und Zeitpunkt: `docs/stacking.md`, „Regressionsprüfung“). `re-local/` ist nicht in Git; fehlt
`re-local/reference-own`, werden die Tests übersprungen (`PLANETS_RE_LOCAL` zeigt auf ein anderes `re-local/`, etwa aus einem
Worktree). Gerechnet wird mit dem 16-Bit-Spitzenwert 65535; Eingabe ist das gespeicherte Summenbild, damit das Stacking nicht mitzählt.

Die Tests fangen **Änderungen am Verhalten** ab, sie sagen nichts darüber, ob das Verhalten richtig ist; der Vergleich mit einem fremden
Programm ist kein Teil der Prüfung mehr.

| Test | Was er prüft | Schwelle |
|---|---|---|
| `default_settings_match_the_stored_reference` | Standardwerte (mit Kennlinie) gegen das gespeicherte Ergebnis | **≥ 60 dB** |
| `layer_one_at_ten_matches_the_stored_reference` | Ebene 1 = 10.0 gegen das gespeicherte Ergebnis; das gespeicherte Schema muss als dieselben Werte gelesen werden; das gespeicherte Ergebnis muss mehr als die Schwelle vom ungeschärften Summenbild entfernt sein (sonst prüfte der Test die Schärfung nicht) | **≥ 60 dB** |
| `layers_two_to_six_raised_matches_the_stored_reference` | Ebenen 2 bis 6 = 5.0 / 10.0 / 8.0 / 6.0 / 4.0 mit dem Filter Gaussian (Standard) gegen das gespeicherte Ergebnis; ebenfalls mehr als die Schwelle vom ungeschärften Summenbild entfernt (45,34 dB) | **≥ 60 dB** |

Warum 60 dB: Bei gleichem Code und gleicher Eingabe ist das Ergebnis bitgleich (unendlich dB; gemessen im Debug- und im Release-Bau am Mac).
Zwischen Plattformen können Gleitkomma-Rundungen (FMA, Bibliotheksmathematik, Summenreihenfolge) einzelne Proben um wenige Einheiten von
65535 verschieben, das liegt weit über 90 dB. Jede am Bild sichtbare Änderung der Algorithmen kostet viel mehr: ein Prozent Helligkeit sind
54 dB, ein Graustufenwert von 255 über das ganze Bild 48 dB. 60 dB liegt dazwischen. Ebene 1 = 10.0 liegt beim ungeschärften Summenbild
bei 53,98 dB, also unter der Schwelle: Eine Schärfung, die nicht wirkt, fiele durch. Die Gewinne der Ebenen 2 bis 6 sind so gewählt, dass der Test den Anfang dieser Ebenen beim Filter Gaussian (vom B3-geglätteten Bild) erfasst: Würden sie wie bei Ebene 1
vom Bild selbst beginnen, erreichte der Fall 52,78 dB und fiele durch, während die Ebene-1-Tests unverändert bei unendlich dB blieben. (Mit nur Ebene 3 = 10.0 wären es 60,63 dB gewesen,
der Fehler wäre durchgegangen.)

Die Kennlinie (`output_curve`) wurde an einem Ergebnis eines anderen Programms angepasst (Tabelle im Unit-Test in `output.rs`). Die
Regressionstests schützen sie nur noch gegen Änderungen, nicht gegen das fremde Ergebnis.

Für Dyadic, den Filter Default, Denoise, Sharpen ungleich 0.100, Initial Layer und Step Increment ungleich 1 und 0
sowie abgeschaltete Häkchen gibt es kein gespeichertes Ergebnis; dort prüfen nur Unit-Tests die Eigenschaften (Bitgleichheit bei neutralen
Reglern, Vorschau gleich *Do All*, Breite des Kerns durch Sharpen, Rauschanteil der Ebenen, Rauschmaß auf dem Objekt).

Die Referenzen mussten für die Änderungen an Sharpen, den Ebenen 2 bis 6 und Denoise (PLANETS-37 bis 39) **nicht** neu erzeugt werden (`jupiter-wavelet-l2-6.tif` kam neu dazu, die übrigen Dateien blieben beim Erzeugen byteidentisch): sie nutzen Ebene 1 bei
Sharpen 0.100 ohne Denoise, und der Kern dieser Ebene ist bitgleich geblieben (Test `the_start_width_gives_the_kernels_of_before`). Bitgleich zu vorher gilt nur für
Ebene 1 bei Sharpen 0.100 (beide Filter, Kern `0.05 · 0.90 · 0.05` bzw. B3-Spline): die Ebenen 2 bis 6 beginnen beim Gaussian-Filter anders (siehe oben) und sehen auch
bei 0.100 anders aus als vorher.

### Gemessene Werte

Gemessen mit `crates/io/tests/denoise_measure.rs` (`--ignored`, Release), am Jupiter-Stack (`re-local/reference-own/jupiter-stack.tif`, Planet 21,7 % des Bildes) und am
Saturn vom 2022-09-22 (Planet 0,7 %). „Rest“ = Anteil von Ebene 1 auf dem Inneren des Planeten (8 Pixel vom Rand entfernt) nach *Denoise* der Ebene 1:

| Denoise der Ebene 1 | Jupiter vorher | Jupiter nachher | Saturn vorher | Saturn nachher |
|---|---|---|---|---|
| 0,25 | 86 % | 73 % | 95 % | 72 % |
| 1,0 | 51 % | 23 % | 81 % | 22 % |
| 3,0 | 9 % | 0 % | 54 % | 0 % |

Der Saturn-Stack, auf dem die Saturn-Spalten dieser Tabelle gemessen wurden, ist nicht festgehalten und lässt sich nicht mehr bestimmen. Mit dem frischen Stack
(`re-local/planets-39/saturn-2022-09-22-stack.tif`: Standardeinstellungen, aus `Saturn__000002__22-26-31__data.avi`; Planet ebenfalls 0,7 % des Bildes) ergibt dieselbe
Messung für „Saturn nachher“ **69 % / 16 % / 0 %** (Denoise 0,25 / 1,0 / 3,0) statt 72 / 22 / 0 %; die Werte der Spalte „Saturn vorher“ sind mit dem alten Filter gemessen und nicht
wiederholbar. Die Rauschwerte der Karte (99 / 97 / 95 %) kommen mit dem frischen Stack genauso heraus wie vorher, die Tabelle zur gleichmäßigen Fläche stammt von ihm.

Karte *Denoise* (Prozent) nach typischer Schärfung (Ebene 1 = 6, Ebene 2 = 3, Ebene 3 = 2; Rauschen = Leistung der Größen von 0,8 bis 2 Pixel auf dem Planeten, Bandkontrast = Größen von 3 bis 15 Pixel,
beide bezogen auf den Wert bei 0 %):

| Denoise | Jupiter, Rauschen alt → neu | Jupiter, Bandkontrast neu | Saturn, Rauschen alt → neu | Saturn, Bandkontrast neu |
|---|---|---|---|---|
| 20 % | 91 → 89 % | 100 % | 99 → 99 % | 100 % |
| 40 % | 82 → 73 % | 99 % | 98 → 97 % | 99 % |
| 80 % | 65 → 53 % | 99 % | 96 → 95 % | 99 % |

Der Planet im Saturn-Bild ist kaum verrauscht: dort bleibt die Karte, jetzt am gemessenen Rauschen ausgerichtet, schwach, weil es wenig zu entfernen gibt.

Dieselbe Messung für das Rauschen **in einem gleichmäßigen Bereich der Scheibe**: das 24 × 24 Pixel große Quadrat im Inneren des Planeten, in dem sich die geglättete Helligkeit
(Gauß 3 px) am wenigsten ändert (`even_noise` der Messung), gleiche Größen von 0,8 bis 2 Pixel, bezogen auf 0 %. „Inneres“ ist das Rauschen über das ganze Innere des Planeten wie oben.

| Denoise | Jupiter, gleichmäßige Fläche | Jupiter, Inneres | Saturn (frischer Stack), gleichmäßige Fläche | Saturn (frischer Stack), Inneres |
|---|---|---|---|---|
| 20 % | 89 % | 89 % | 98 % | 99 % |
| 40 % | 72 % | 73 % | 95 % | 97 % |
| 80 % | 49 % | 53 % | 94 % | 95 % |

| Messung | Wert | Test |
|---|---|---|
| Anteil der Leistung bei Perioden von 2–4 px je Ebene 1–6, weißes Rauschen, Standard (Linear) | 52 / 21 / 6 / 3 / 5 / 6 % | `the_finest_noise_stays_in_layer_one_with_the_default_settings` (Ebene 2 ≤ 30 %, ab 3 ≤ 10 %) |
| Zeit eines Reglerschritts mit und ohne Denoise (Release, 512 px) | 1,7 bis 4,3 ms (Budget 50 ms) | `wavelet_preview_timing` |
| *Do All*, sechs Ebenen, 2048 × 2048 | 54 ms vorher, 63 ms nachher (ein weiterer Glättungsschritt für den B3-Anker) | `wavelet_preview_timing`, `do_all_time_of_the_whole_image` |
