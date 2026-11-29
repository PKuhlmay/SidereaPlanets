# Qualitätsmaß der Frames: Untersuchung an längeren Aufnahmen (PLANETS-23)

Das Qualitätsmaß ordnet die Frames für *Best Frames* (Limit) und bestimmt damit, welche Frames in den Stack kommen
(`Reference::rate_points` in `crates/core/src/align.rs`). Es war nur an einer kurzen Aufnahme geprüft (R1, 10 Frames).
Diese Seite hält fest, wie es an einer langen Aufnahme abschneidet, welche anderen Maße geprüft wurden und was daraus folgt.

**Ergebnis in einem Satz:** Das Maß bleibt ein mittlerer Gradient in den Alignpoint-Boxen, wird aber vorher mit einem
Gauß von σ = 0,5 Pixel geglättet; das ordnet verrauschte Aufnahmen besser und verliert an sauberen nichts.

## Aufnahmen

| Aufnahme | Frames | Größe | Quelle | Verwendung |
|---|---|---|---|---|
| `SaturnVideo.avi` | **3051** | 800 × 600, RGB 8 Bit | eigene Aufnahme außerhalb des Repos (externe Platte) | die einzige lange Aufnahme; unscharf, dunkel, deutlich verrauscht |
| `JUPITER.AVI` (R1) | 10 | 1024 × 680 | `re-local/testdata/astropix/` | kurz; Grundlage der bisherigen Prüfung |
| `CLAVIUS.AVI` (Mond) | 10 | 1024 × 680 | ebenda | kurz |
| `SUNSPOTS.AVI` (Sonne) | 10 | 640 × 480 | ebenda | kurz |

In `re-local/` liegen **keine langen Aufnahmen**. `jupiter-300-frames.avi` im Testplan besteht aus den 10 Frames von
`JUPITER.AVI`, dreißigmal wiederholt (Frame *k* und *k* + 10 sind bitgleich), `jupiter-rgb8.ser` und `clavius-mono16.ser` sind
dieselben 10 Frames in anderem Format. Saturn war die einzige echte lange Aufnahme; eine lange Jupiter- oder Mondaufnahme fehlt.
Die Saturn-Aufnahme ist schlecht fokussiert (die Scheibe ist über viele Pixel verwaschen), das ist ein anderer Fall als scharfe
Jupiter-Frames: gerade deshalb prüft sie, ob das Maß Schärfe von Rauschen trennt.

## Methode

Alle Läufe mit den Standardwerten der App: Alignpoints auf Frame 1 setzen, alle Frames ausrichten, Limit, Stack mit lokaler
Korrektur. Auf Saturn setzen die Standardwerte nur 9 Alignpoints (10 Kandidaten); alle Frames werden an allen Punkten verfolgt.
Der Code der Untersuchung ist `crates/io/tests/quality_study.rs` (`#[ignore]`, von Hand; die lange Aufnahme steht in
`PLANETS_STUDY_LONG`).

**Maßstab je Frame („Orakel“).** Es gibt keine bekannte Wahrheit für echte Frames, deshalb ein vom Kandidaten unabhängiger Maßstab:
jeder Frame wird auf das Bezugsframe gelegt, in einem Frequenzband (Differenz zweier Gauß, σ 1,5 und 5) gemessen, und die
Regressionssteigung seines Bandes auf das Band des Mittels aller Frames ist seine Übertragung. Unkorreliertes Rauschen geht
darin nicht ein (eine einfache Bandenergie würde es belohnen).

**Maßstab je Stack.** Aus den besten *n* Frames jedes Maßes wird ein Stack gebaut. Verglichen werden die Schärfe des Stacks
(Gradient des mit σ 1,5 geglätteten Stacks und RMS des Bandes, jeweils durch die mittlere Helligkeit) und der PSNR gegen den
Stack der besten *n* Frames nach dem Orakel (Spitzenwert 1,0). Beide Maßstäbe liegen im Band mittlerer Frequenzen; sie bevorzugen
geglättete Maße ein wenig, das ist unten bei den Grenzen vermerkt.

**Kontrollierter Versuch.** Ein Frame von Jupiter (Planetenausschnitt 488 × 446), 150 Mal mit bekannter Unschärfe
(Gauß-σ gleichverteilt 0 bis 2 Pixel), Verschiebung bis 2 Pixel und gleichem Rauschen auf jedem Frame (σ 0 bis 0,04 der
Aussteuerung): die wahre Rangfolge der Schärfe ist bekannt.

## Geprüfte Maße

Alle werden je Alignpoint-Box an der Stelle gerechnet, wo der Punkt im Frame gefunden wurde, und über die verfolgten Punkte
gemittelt; Maße erster Ordnung durch die mittlere Helligkeit des Frames geteilt, Maße zweiter Ordnung durch deren Quadrat.

- **bisher:** mittlerer Gradientbetrag (zentrale Differenzen)
- **Laplace-Varianz:** mittleres Quadrat des 4-Nachbarn-Laplace
- **Gradientenergie:** mittleres Quadrat des Gradienten (Tenengrad)
- **lokaler Kontrast:** Standardabweichung in der Box
- **Bandpass:** Betrag von Gauß(σ 1) − Gauß(σ 3)
- **LoG-Varianz:** Laplace des mit σ 1 geglätteten Bildes
- **geglätteter Gradient:** wie bisher, aber auf dem mit σ geglätteten Bild; σ = 0,5 · 0,7 · 1 · 1,4 · 2 · 3
- dazu Gradientenergie des geglätteten Bildes (σ 1) und eine Variante, die den aus dem Frame geschätzten Rauschanteil
  abzieht (schlechter als der geglättete Gradient: sie senkt die Verzerrung, nicht die Streuung, die das Rauschen in das Maß bringt)

## Ergebnisse

### Saturn, 3051 Frames: Rangfolge gegen das Orakel

Spearman-Korrelation der Frame-Rangfolge mit dem Orakel; „Top“ zählt, wie viele der 305 besten Frames des Orakels (10 %) das
Maß unter seinen eigenen 305 besten hat.

| Maß | Spearman | Top (von 305) |
|---|---:|---:|
| **bisher** | 0,770 | 143 |
| Laplace-Varianz | 0,415 | 63 |
| Gradientenergie | 0,733 | 146 |
| lokaler Kontrast | 0,903 | 198 |
| Bandpass σ 1 / 3 | 0,716 | 150 |
| LoG-Varianz | 0,413 | 61 |
| Gradient, geglättet σ 0,5 (**neu**) | 0,840 | 170 |
| Gradient, geglättet σ 0,7 | 0,890 | 191 |
| Gradient, geglättet σ 1 | 0,916 | 206 |
| Gradient, geglättet σ 1,4 | 0,923 | 212 |
| Gradient, geglättet σ 2 | 0,922 | 209 |
| Gradient, geglättet σ 3 | 0,918 | 205 |

### Saturn: Stack der besten 10 % (306 Frames) und 30 % (916 Frames)

Schärfe = Gradient des geglätteten Stacks / Band-RMS; PSNR gegen den Orakel-Stack. Zur Einordnung: der Stack **aller** Frames hat
0,0264 / 0,0263, der der **schlechtesten** nach dem Orakel 0,0246 / 0,0182 (10 %).

| Auswahl | 10 %: Gradient | Band | PSNR dB | 30 %: Gradient | Band | PSNR dB |
|---|---:|---:|---:|---:|---:|---:|
| bisher | 0,0276 | 0,03208 | 64,6 | 0,0272 | 0,03042 | 54,5 |
| Laplace-Varianz | 0,0269 | 0,02887 | 51,2 | 0,0268 | 0,02847 | 54,2 |
| Gradientenergie | 0,0275 | 0,03198 | 65,9 | 0,0272 | 0,03022 | 54,5 |
| Bandpass σ 1 / 3 | 0,0275 | 0,03200 | 51,6 | 0,0272 | 0,03030 | 54,5 |
| geglättet σ 0,5 (**neu**) | 0,0277 | 0,03288 | 64,8 | 0,0273 | 0,03096 | 54,8 |
| geglättet σ 0,7 | 0,0278 | 0,03337 | 65,1 | 0,0274 | 0,03129 | 54,8 |
| geglättet σ 1 | 0,0279 | 0,03369 | 65,4 | 0,0274 | 0,03148 | 54,5 |
| geglättet σ 1,4 | 0,0279 | 0,03380 | 65,1 | 0,0274 | 0,03155 | 54,5 |
| Orakel (Obergrenze) | 0,0279 | 0,03432 | – | 0,0274 | 0,03194 | – |

Laplace-Varianz, LoG-Varianz und Bandpass wählen auf Saturn fast andere Frames als das Orakel (PSNR 51 dB ≈ wie der Stack aller
Frames): bei so viel Rauschen und so weicher Scheibe steckt in ihnen vor allem Rauschen. Der geglättete Gradient schließt etwa ein Drittel
(σ 0,5) bis drei Viertel (σ ≥ 1) des Abstands zwischen „bisher“ und der Obergrenze.

### Kontrollierter Versuch: Jupiter, bekannte Unschärfe

Spearman-Korrelation des Maßes mit der wahren Schärfe (150 Frames); Spalten: Rauschen σ.

| Maß | 0 | 0,01 | 0,02 | 0,04 |
|---|---:|---:|---:|---:|
| **bisher** | 0,997 | 0,991 | 0,971 | 0,895 |
| Laplace-Varianz | 0,998 | 0,934 | 0,850 | 0,687 |
| Gradientenergie | 0,997 | 0,992 | 0,973 | 0,898 |
| lokaler Kontrast | 0,996 | 0,781 | −0,900 | 0,156 |
| Bandpass σ 1 / 3 | 0,996 | 0,996 | 0,992 | 0,971 |
| geglättet σ 0,5 (**neu**) | 0,997 | 0,993 | 0,981 | 0,933 |
| geglättet σ 0,7 | 0,996 | 0,994 | 0,985 | 0,952 |
| geglättet σ 1 | 0,996 | 0,994 | 0,984 | 0,964 |
| geglättet σ 2 | 0,994 | 0,956 | −0,885 | 0,491 |

Ohne Rauschen sind alle Maße gleich gut. Mit Rauschen verliert das bisherige Maß Rangtreue, der geglättete Gradient weniger;
Laplace-Varianz am meisten. Der lokale Kontrast und starkes Glätten (σ ≥ 1,4) verlieren das Signal: nach dem Glätten ändert eine
Unschärfe unter 2 Pixel kaum noch etwas, und das Rauschen bestimmt die Rangfolge.

### Kurze Aufnahmen (10 Frames)

Zehn Frames tragen keine Statistik (der Standardfehler der Spearman-Korrelation liegt bei etwa 0,3); sie zeigen nur, ob ein Maß
auf sauberen Daten etwas verliert. Spearman-Korrelation gegen das Orakel:

| Maß | Jupiter | Mond | Sonne |
|---|---:|---:|---:|
| bisher | 0,600 | 0,988 | 0,939 |
| Laplace-Varianz | −0,176 | 0,927 | 0,479 |
| Gradientenergie | 0,552 | 0,964 | 0,855 |
| Bandpass σ 1 / 3 | 0,697 | 0,988 | 0,927 |
| geglättet σ 0,5 (**neu**) | 0,721 | 0,988 | 0,952 |
| geglättet σ 0,7 | 0,564 | 0,988 | 0,939 |
| geglättet σ 1 | 0,358 | 0,988 | 0,939 |

Die Stacks der besten 3 bzw. 5 Frames unterscheiden sich je nach Maß um höchstens 1,5 % im Gradienten und bis zu 5 % im Band (Jupiter). Ausnahme: die
Laplace-Varianz wählt auf der Sonne die falschen Frames (Band-RMS 0,0120 statt 0,0219). Auf Jupiter (R1) liegt Frame 1 im Orakel
vorn und Frame 7 hinten; das bisherige Maß und σ 0,5 sehen das ebenso, σ ≥ 1 verliert beide Befunde: der Schärfeunterschied der
R1-Frames liegt bei der feinsten Skala, die ein stärkeres Glätten wegnimmt.

### Mit dem Auge

Auf Saturn sind die Frames am unteren Ende jedes Maßes eindeutig die schlechtesten: die Scheibe ist erkennbar stärker
verwaschen. Zwischen den jeweils sechs besten Frames des bisherigen und des geglätteten Maßes ist mit bloßem Auge kein Unterschied
zu sehen; er steckt im Zahlenwert und im Stack.

## Entscheidung

Das Maß wird zum **mittleren Gradientbetrag auf dem mit σ = 0,5 Pixel geglätteten Bild** (`SMOOTH_SIGMA` in `align.rs`). Alles
andere im Maß bleibt: Box um den gefundenen Punkt, Mittel über die Punkte, Teilung durch die mittlere Helligkeit des Frames.

- Es ordnet die verrauschte Saturn-Aufnahme besser (Spearman 0,77 → 0,84, 143 → 170 von 305 Treffern) und gibt etwas schärfere Stacks
  (Band +2,5 % bei 10 %, +1,8 % bei 30 %; PSNR gegen den Orakel-Stack +0,2 bis +0,3 dB).
- Im kontrollierten Versuch bleibt es bei sauberen Daten gleich und gewinnt unter Rauschen (0,895 → 0,933 bei σ 0,04).
- Auf den sauberen kurzen Aufnahmen ist es nirgends schlechter als das bisherige Maß (Jupiter 0,60 → 0,72, Mond gleich,
  Sonne 0,94 → 0,95); die Rangfolge von R1 bleibt ähnlich (Spearman 0,94 zur bisherigen).
- **Warum nicht σ = 1 oder mehr**, obwohl es auf Saturn mehr gewinnt (0,92): auf den scharfen Jupiter-Frames verliert es die
  Frames, die sich nur im Feinen unterscheiden (Jupiter 0,36). σ = 0,5 ist die größte Glättung, bei der Jupiter nicht unter das bisherige Maß fällt
  (σ 0,7: 0,56 gegen 0,60, innerhalb der Streuung, aber mit abwärts weisendem Trend).
- Verworfen: Laplace-Varianz, LoG-Varianz (Rauschen), lokaler Kontrast (Rauschen), Gradientenergie (wie bisher), Bandpass σ 1 / 3
  (der beste im kontrollierten Versuch und auf Jupiter, aber auf der weichen Saturn-Scheibe so schwach wie das bisherige Maß).
  Eine Rauschkorrektur durch Abzug des geschätzten Rauschanteils ist schlechter als das Glätten.

## Grenzen und offene Punkte

- **Eine einzige lange Aufnahme**, und eine schlechte. Das Ergebnis für scharfe Jupiter-, Saturn- oder Mondaufnahmen mit
  tausenden Frames ist nicht belegt; die Untersuchung lässt sich mit `PLANETS_STUDY_LONG=<Datei>` wiederholen, sobald es sie gibt.
- Die Maßstäbe der Stacks liegen bei mittleren Frequenzen und bevorzugen geglättete Maße etwas. Der kontrollierte Versuch hat eine
  bekannte Wahrheit, ist aber synthetisch (weißes Rauschen, Gauß-Unschärfe).
- Bandpass σ 1 / 3 war im Versuch am besten; ein Maß, dessen Skala sich nach der Auflösung der Aufnahme richtet (weiche Scheibe:
  größere Skala, scharfe: kleinere), könnte beide Fälle abdecken. Das ist hier nicht untersucht.
- Die frühere Prüfung von R1 gegen eine unabhängig gewonnene Rangfolge (Spearman 0,79) wurde für das neue Maß nicht wiederholt: die
  Vergleichsdaten liegen nicht im Repo.

## Regressionsprüfung

`crates/io/tests/quality_reference.rs` baut den **degradierten Jupiter-Fall** aus `JUPITER.AVI`: der Planetenausschnitt von Frame 1,
40 Mal mit bekannter Unschärfe (σ 0 bis 2), Rauschen σ 0,04 und kleinen Verschiebungen (`common::degraded_case`, fester
Zufallsgenerator). Zwei Prüfungen:

1. Die Frame-Qualität folgt der wahren Schärfe: Spearman > 0,93 (das bisherige Maß erreicht 0,91, das neue 0,95).
2. Stack der besten 30 % (PSNR ≥ 60 dB) und Qualitätsreihenfolge (Spearman > 0,95) gegen die gespeicherten Ergebnisse
   `jupiter-degraded-stack.tif` und `jupiter-degraded-align.json` in `re-local/reference-own/`, die `scripts/gen-reference.sh`
   mit erzeugt. Fehlen sie, überspringt sich die Prüfung.

Dazu Unit-Tests in `align.rs`: Rangtreue unter Rauschen auf einer synthetischen Szene, Rauschen hebt die Qualität kaum, und die
Glättung selbst (Rampe, Rand).

Das neue Maß ändert die Rangfolge von R1, deshalb ist `jupiter-align.json` neu zu erzeugen (Stack und Wavelet-Referenzen
bleiben bitgleich: der Stack von R1 nimmt alle Frames).
