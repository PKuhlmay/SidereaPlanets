# Design der Oberfläche

Verbindliche Vorgabe für alles, was in Siderea Planets sichtbar ist. Umgesetzt wird sie im Frontend unter `app/src` (Tauri,
Vue 3, TypeScript), das auf Windows und macOS (und Linux) dasselbe Fenster zeigt; wo sich die Plattformen unterscheiden, steht
es unter [Plattformen](#plattformen). Jede Änderung, die Bedienelemente anfasst, hält sich daran.

Die Arbeitsteilung der Dokumente:

| Frage | Quelle |
|---|---|
| Welche Elemente gibt es, wie heißen sie, welche Standardwerte und Bereiche haben sie? | `docs/ui.md` |
| In welcher Reihenfolge läuft die Bedienung, was ist wann gesperrt? | `docs/workflow.md` |
| Wie sieht es aus, wo sitzt es, wie verhält es sich optisch? | dieses Dokument |

Bei Widersprüchen gewinnt für Begriffe und Werte `docs/ui.md`, für Aussehen und Anordnung dieses Dokument.

## Dateien

| Datei | Inhalt |
|---|---|
| `docs/design/tokens.css` | Kopie der Design-Tokens der Siderea-Suite („Carbon“, `../SidereaDesign`), wird ins Frontend übernommen, nie von Hand geändert (siehe [Tokens](#tokens)) |
| `app/src/app-tokens.css` | Die wenigen Werte, die nur Siderea Planets braucht (siehe [Tokens](#tokens)) |
| `docs/design/icon/` | App-Icon: Icon-Composer-Dokumente `AppIcon.icon` und `AppIconDev.icon`, 1024-px-Master `AppIcon-1024.png`, Quellen in `src/` (siehe [App-Icon](#app-icon)) |

## Grundsätze

1. **Verständliche Namen, geführter Ablauf.** Die Oberfläche führt in sieben Schritten durch die Bedienung (Open, Alignpoints,
   Align, Best Frames, Stack, Wavelets, Save); das linke Panel zeigt nur den offenen Schritt. Die Namen der Elemente folgen den
   Regeln unter [Texte und Schreibweise](#texte-und-schreibweise): Fachbegriffe bleiben im Namen, die Erklärung steht im Tooltip.
   Jedes Element mit Standardwert und Bereich ist in `docs/ui.md` beschrieben.
2. **Das Bild ist die Hauptsache.** Flächen und Akzent kommen aus dem Design der Suite (warmes Anthrazit, ein oranger Akzent); die
   Oberfläche bleibt ruhig, damit sie die Farben des Bildes nicht überstrahlt. Der Bildbereich bleibt in jedem Erscheinungsbild dunkel.
3. **Der nächste Schritt ist sichtbar.** Außerhalb einer Berechnung ist im ganzen Fenster genau eine Schaltfläche
   gefüllt: die Aktion des offenen Schritts unten im linken Panel. Erledigte Schritte tragen einen Haken, noch nicht
   mögliche sind gesperrt.
4. **Dicht, aber ruhig.** Ein Werkzeug mit vielen Reglern: kleine Schrift, kompakte Felder, Trennung durch Linien
   und Abstand statt durch Rahmen und Kästen.
5. **Dunkel ist Standard.** Hell und Rotlicht sind gleichwertig ausgearbeitet und umschaltbar (auf dem Mac folgen Dunkel und Hell dem System).

Die Regeln des Designs selbst stehen in `../SidereaDesign/DESIGN.md` und werden hier nicht wiederholt: eine Akzentfarbe, Zustand nie allein durch
Farbe, zwei Schriftgewichte, Ziffern in Mono, Abstandsskala, Radien, Haarlinien, Schatten nur für Schwebendes, Unschärfe nur unter Platten über dem Bild, Bewegung.

## Tokens

Jede Farbe, Schriftgröße, jedes Gewicht, jeder Abstand, Radius, jede Linienstärke, Deckkraft, Unschärfe, jeder Schatten und jede Dauer
im Frontend (`app/src/**/*.vue`, `app/src/styles.css`, `site/assets/style.css`) ist ein Token (`var(--…)`); im Code steht kein ausgeschriebener Wert.
Dieses Dokument nennt deshalb den Namen des Tokens, nicht seinen Wert.

`docs/design/tokens.css` ist eine eingecheckte Kopie von `dist/carbon.css` aus SidereaDesign, Stand Commit `2ef9352` (steht im Kopf der Datei).
Sie kommt mit `cd app && pnpm sync:design` (Skript `app/scripts/sync-design.mjs`) ins Repo und wird nie von Hand geändert; die Werte ändern sich nur
in SidereaDesign. Welche Tokens es gibt (Flächen, Linien, Text, Akzent, Status, Bildbereich, Schrift, Abstände, Radien, Höhen, Deckkraft, Bewegung)
und welche Regeln für sie gelten, steht in `../SidereaDesign/DESIGN.md` und `../SidereaDesign/tokens/carbon.json`.

Drei Erscheinungsbilder: **Dunkel** (Standard), **Hell** und **Rotlicht**, gewählt über `data-theme="light"` bzw. `"redlight"` am `<html>`-Element, ohne
Attribut gilt Dunkel. Auf dem Mac folgen Dunkel und Hell dem System; Rotlicht ist ein dritter Eintrag im Menü Theme (Windows, Linux) und auf dem Mac das Häkchen
„Red Light“ im Settings-Fenster. Das Bild selbst bleibt im Rotlicht unverändert.

Nur was Siderea Planets allein braucht, steht in `app/src/app-tokens.css`, an dieser einen Stelle:

| Token | Verwendung |
|---|---|
| `--ap-point` `--ap-ring` `--ap-shift` | Marken der Alignpoints auf dem Bild: Punkte nach Set Alignpoints, Ringe nach Best Frames, Verschiebungsstriche. Im Rotlicht auf Rottöne reduziert, die Marken unterscheiden sich dann nur durch ihre Form |
| `--side-right` | Breite des Adjustments-Panels im Schritt Wavelets |
| `--bar` | Höhe von Schrittleiste und Frame-Leiste |
| `--dur-spin` | eine Umdrehung des Lauf-Kreises |

Schrift ist `--font`, Ziffern, Maße, Dateinamen, die Statusleiste und Platten über dem Bild stehen in `--font-mono`. Größen sind nur `--fs`, `--fs-s`, `--fs-xs`,
`--fs-l` und `--fs-xl`, Gewichte nur `--fw` und `--fw-strong` (Schaltflächen, Gruppenköpfe, der angezeigte Schritt und Dialogtitel sind kräftig). Zeilenhöhe `--lh`,
Lesetext `--lh-text`.

## Fensteraufbau

```
┌───────────────────────────────────────────────────────────────────────────────────┐
│ Werkzeugleiste   Select Recording…  Recent Recordings  Settings  Open Project…  Save Project… │ Cancel Pause │ Help About  CPUs │
├───────────────────────────────────────────────────────────────────────────────────┤
│ Schrittleiste  ①Open ─ ②Alignpoints ─ ③Align ─ ④Best Frames ─ ⑤Stack ─ ⑥Wavelets ─ ⑦Save   Datei │
├─────────────┬─────────────────────────────────────────────────┬───────────────────┤
│ Panel links │ Bildbereich   Bildname          Adjust › Show ▾ │ Panel rechts      │
│ Kopf        │   schwebende Karten oben rechts                 │ 248 px            │
│ Felder      │                                                 │ nur Wavelets      │
│ Fuß: Aktion │   Zoom-Leiste unten mittig                      │                   │
├─────────────┴─────────────────────────────────────────────────┴───────────────────┤
│ Frame-Leiste     Status · Go to frame · Regler über alle Frames · Frame n of N    │
├───────────────────────────────────────────────────────────────────────────────────┤
│ Statusleiste     Auslastung │ Fortschritt │ Aktion │ Ergebnis │ Position │ Zeit │ Version │
└───────────────────────────────────────────────────────────────────────────────────┘
```

| Bereich | Höhe | Inhalt und Regeln |
|---|---|---|
| Werkzeugleiste | `--toolbar` | Drei Zonen: links Select Recording…, die Menüs Recent Recordings und Settings (nicht auf dem Mac, dort öffnet ⌘, das Settings-Fenster) und die Projekt-Schaltflächen New Project, New Window (ein weiteres Arbeitsfenster, Tooltip nennt ⇧⌘N bzw. Strg+Umschalt+N), Open Project… und Save Project…, in der Mitte (im Rest zwischen links und rechts zentriert) Cancel und Pause (Tooltips nennen ⌘. und ⌘P bzw. Strg+. und Strg+P), rechts Help, About und CPUs (nicht auf dem Mac, dort im Settings-Fenster; Tooltip „CPU cores to use for all calculations“; die Zahl der Threads aller Berechnungen: Standard alle logischen Kerne, Bereich 1 bis dahin; das Feld klemmt Eingaben darauf). Help öffnet die Doku in der App, Open Project… und Save Project… öffnen und speichern die Projektdatei (`docs/formats.md`). About öffnet den About-Dialog (Version, Lizenz GPL-3.0-or-later, Link zum Quellcode, Ansicht der Lizenzen der Bestandteile; auf dem Mac öffnet ihn auch der Eintrag About Siderea Planets der Menüleiste) |
| Werkzeugleiste, Platz | | Die Werkzeugleiste muss bei der Mindestbreite von 1120 px in allen fünf Sprachen und auf allen Plattformen ohne Abschneiden, Überlappen und waagerechtes Scrollen passen (unter Windows und Linux mit Menü Settings und Feld CPUs ist sie die breiteste; Französisch braucht ohne Maßnahme rund 1510 px). Passt sie nicht, **verlieren Schaltflächen ihre Beschriftung und zeigen nur das Icon**, eine nach der anderen, die unwichtigste zuerst: Label des Felds CPUs, New Window, About, Help, Save Project…, Open Project…, New Project, zuletzt Cancel und Pause gemeinsam (`COLLAPSE_ORDER` in `app/src/logic/toolbarFit.ts`). Select Recording… und die Menüs Recent Recordings und Settings behalten ihren Text. Ein Icon-Knopf ist 42 px breit, hat den Tooltip des Textknopfs und die Beschriftung als `aria-label` (aus `t()`). About, Cancel und Pause haben dafür ein eigenes Icon (Info-Kreis, Kreuz, Pause bzw. Play), das nur im reduzierten Zustand erscheint. Die Entscheidung trifft `Toolbar.vue` selbst: ein `ResizeObserver` auf der Werkzeugleiste (und ein Watch auf Sprache, Pause/Resume und laufende Berechnung) startet immer bei den vollen Beschriftungen, erhöht die Stufe, bis `scrollWidth <= clientWidth` gilt (`fitLevel`), und kehrt so bei breiterem Fenster von selbst zu den Texten zurück. Die Messläufe steuert `createFitRunner` in `app/src/logic/toolbarFit.ts`: startet ein neuer Lauf, bevor der vorige fertig ist (schnelles Ziehen am Fenster, Sprachwechsel), wird der ältere verworfen, und nur der neueste setzt die Stufe. In breiten Fenstern sieht die Leiste daher aus wie zuvor. Übersetzungen werden dafür nicht gekürzt |
| Schrittleiste | `--bar` | Die sieben Schritte als Pillen (siehe [Schrittleiste](#schrittleiste)). Rechts Dateiname, Größe, Frame-Zahl und Codec in `--muted` („1024×680 · 10 frames · DIB“), wird bei Platzmangel mit „…“ gekürzt, die Pillen nie |
| Arbeitsbereich | Rest | Linkes Panel fest 320 px (`--side`) mit dem offenen Schritt (siehe [Schrittpanel](#schrittpanel)), Bildbereich füllt den Rest, rechtes Panel 248 px nur im Schritt Wavelets. Panels scrollen senkrecht, wenn das Fenster zu niedrig ist; der Fuß des linken Panels mit der Aktion bleibt stehen |
| Frame-Leiste | `--bar` | Nur in den Schritten Alignpoints, Align und Best Frames |
| Statusleiste | `--status` | Immer sichtbar |

Startgröße des Fensters auf allen Plattformen 1280×800, Mindestgröße 1120×600. Darunter wird nichts umgebrochen oder ausgeblendet.

Eine eigene Titelleiste gibt es nicht, das Fenster nutzt die des Betriebssystems. Ihr Text nach dem Laden:
`Siderea Planets — ‹Dateiname›`, während einer Berechnung zusätzlich Schritt und Prozent (`Siderea Planets — ‹Dateiname› · Align 40%`),
damit der Fortschritt auch in der Taskleiste lesbar ist; der Dateiname bleibt dabei stehen, damit sich mehrere Fenster unterscheiden
(`windowTitle` in `app/src/logic/workflow.ts`).

## Mehrere Fenster

Jedes Projekt hat ein **Arbeitsfenster** mit eigener Sitzung (PLANETS-33). File ▸ **New Window** (⇧⌘N, Strg+Umschalt+N; in der
Werkzeugleiste auf jeder Plattform neben New Project, immer möglich, auch während einer Berechnung) öffnet ein weiteres Fenster im leeren
Startzustand, 28 px versetzt zu dem, aus dem es geöffnet wurde. Das erste Fenster heißt `main`, die weiteren `work-2`, `work-3` … (nie
wiederverwendet); Help und Settings sind keine Arbeitsfenster (`app/src-tauri/src/windows.rs`).

- **Eine Sitzung je Fenster.** `planets_session::Sessions` (`crates/session/src/registry.rs`) hält die `Session`s nach Fensterlabel; ein Befehl
  findet seine Sitzung über das Label des aufrufenden Fensters (`WindowSession`, ein eigenes `CommandArg`; es steht in jedem Befehl anstelle
  von `State<Session>`). Aufnahme, Alignpoints, Ergebnisse, Fortschritt, Cancel und Pause sind je Fenster getrennt; die Fortschrittsereignisse
  (`align-progress` …) gehen mit `emit_to` nur an das Fenster, das rechnet, und das Fenster hört mit `listenHere` (`app/src/windowEvents.ts`),
  weil ein Zuhörer ohne Ziel jedes Ereignis bekäme.
- **Ein Thread-Pool für alle.** Alle Sitzungen rechnen im selben Pool (`ComputeState` in `Arc`), dessen Größe das Feld CPUs bestimmt: die Zahl
  gilt für alle Fenster, jedes Fenster zeigt sie (`cpus-changed`) und ein neues Fenster startet bei der aktuellen Zahl (`cpus_in_use`).
  Rechnen zwei Fenster gleichzeitig, teilen sie sich die Threads; es gibt keinen Pool je Fenster.
- **Schließen gibt frei.** Schließt ein Fenster (`WindowEvent::Destroyed`), bricht die Registry laufende Berechnungen seiner Sitzung ab und
  wirft sie weg; Aufnahme und Ergebnisse verlassen den Speicher, sobald eine noch laufende Berechnung ihren nächsten Schritt erreicht hat.
- **Menüleiste und Tastenkürzel gelten für das aktive Arbeitsfenster**, das Fenster, das zuletzt den Fokus hatte (`ActiveWindow`).
  Jedes Fenster meldet seinen Stand mit `update_menu`; der Rust-Teil behält den letzten je Fenster und legt den des aktiven auf die Menüleiste
  (gesperrte Einträge, Pause/Resume, Open Recent, Häkchen von Show Image), wenn es den Fokus bekommt oder meldet. Ein Klick auf einen Eintrag
  geht nur an das aktive Fenster (`menu-action`), auch wenn gerade Help oder Settings den Fokus haben. Das Window-Menü der Mac-Menüleiste
  zählt die Fenster mit ihren Titeln von selbst auf (`set_as_windows_menu_for_nsapp`).
- **Rückfrage je Fenster.** `UnsavedResults` hält das Flag je Label; ein Fenster mit ungespeichertem Ergebnis hält sein Schließen zurück und
  fragt (`leave-requested` an dieses Fenster). **Quit** (⌘Q, Mac) fragt in jedem Fenster mit ungespeichertem Ergebnis nacheinander: das
  Fenster, in dem Quit ausgelöst wurde, zuerst; stimmt der Nutzer zu, holt `leave_app` das nächste solche Fenster nach vorn und lässt es
  fragen, danach beendet es die App. *Cancel* in einem Fenster bricht das Beenden ab (`quit_cancelled`); die Fenster, die schon zugestimmt
  hatten, behalten ihre Ergebnisse und fragen beim nächsten Schließen oder Beenden wieder. Dasselbe gilt, wenn das Fenster, das gerade gefragt
  wird, ohne Antwort geschlossen wird (Schließknopf): `UnsavedResults::forget` erkennt es an `quit_asking` und leert die Zustimmungen. Das Beenden
  läuft nicht von selbst mit dem nächsten Fenster weiter, weil der Nutzer dem Verlust nicht zugestimmt hat. Unter Windows und Linux gibt es kein Quit: jedes Fenster
  wird einzeln geschlossen, das letzte beendet die App.
- **Dateien öffnen** (Doppelklick, „Öffnen mit“, zweiter Start): Die Datei geht an das aktive Fenster, wenn es noch keine Aufnahme hat, sonst
  an ein neues Fenster (`deliver_opened_paths`). Mehrere Dateien einer Anforderung gehören zusammen und gehen an dasselbe Fenster. Jedes
  Fenster holt nur seine eigenen Dateien (`take_opened_files`, ein Eintrag je Label).
- **Global bleiben**: Liste *Recent Recordings*, Preview Area, Show Advanced Controls (`app/src/advancedControls.ts`, bleibt auch über einen Neustart
  erhalten), Show CPU and Memory Usage, die Update-Einstellung und (Windows, Linux) das Thema
  liegen in `localStorage`, das alle Fenster teilen; ein anderes Fenster erfährt eine Änderung über das `storage`-Ereignis
  (`app/src/storageSync.ts`). Die Sprache geht wie bisher mit `language-changed` an alle Fenster, die Settings-Änderungen des Mac-Fensters
  gelten in jedem Arbeitsfenster; alle Arbeitsfenster melden dem Settings-Fenster denselben Stand (`settings-request`). Schemes sind Dateien. Der Update-Check beim Start und die Messung der Vorschau gehören dem ersten Fenster.
- Help und Settings öffnen sich über dem Fenster, aus dem sie aufgerufen wurden (`parent`), und schließen mit ihm.

## Plattformen

Das Fenster ist auf allen Plattformen dasselbe; der Mac bekommt zusätzlich, was dort üblich ist (`app/src/logic/platform.ts`):

- **Menüleiste** (nur Mac, `app/src-tauri/src/menu.rs`): Siderea Planets (About, Settings…), File (New Project mit ⌘N, New Window mit ⇧⌘N, Select Recording…, Open Recent mit dem
  Ordner hinter dem Dateinamen, weil ein natives Menü keinen Tooltip hat, Open Project…, Save Image…, Save Project…), Edit, View (Zoom In,
  Zoom Out, Zoom to Fit, Actual Size, Previous Frame und Next Frame mit ⌥⌘← und ⌥⌘→, Show Image, Vollbild), Run (Cancel, Pause mit ⌘P, Go to
  Step), Window, Help. Show Image trägt die Häkchen des Menüs Show am Bild für den Schritt, in dem man ist (`showEntries` in
  `app/src/logic/menu.ts`); die Liste wird neu aufgebaut, wenn sie sich ändert. Jeder Eintrag löst dasselbe aus wie die gleichnamige Schaltfläche im Fenster und ist gesperrt, wenn sie es ist; die
  Befehle (`app/src/logic/commands.ts`) sind die einzige Stelle, an der das Fenster Aktionen vergibt. Unter Windows und Linux gibt es keine Menüleiste,
  die Werkzeugleiste trägt alles (auch New Project, Strg+N, und New Window, Strg+Umschalt+N; sie stehen dort auf jeder Plattform vor Open Project).
- **Einstellungen**: Auf dem Mac öffnet ⌘, (Siderea Planets ▸ Settings…) ein **eigenes Fenster** (`app/src/SettingsApp.vue`, geöffnet von
  `app/src/settingsWindow.ts`) mit CPUs, Preview Area, Show Advanced Controls, Show CPU and Memory Usage und Check for updates automatically;
  das Menü Settings und das Feld CPUs entfallen dort aus der Werkzeugleiste. Das Fenster hält keinen eigenen Stand: es schickt jede Änderung
  als Ereignis an die Arbeitsfenster, die die Einstellungen besitzen, und bekommt von dort den Stand aller Werte zurück (`settingsBridge.ts`,
  `logic/settingsSync.ts`). Unter Windows und Linux bleibt das Menü Settings in der Werkzeugleiste (Strg+, öffnet es), samt Feld CPUs.
- **Dateien öffnen**: Projektdatei, Aufnahmen (SER, AVI, FITS, BMP, JPEG, TIFF, PNG) per Doppelklick, „Öffnen mit“ und Ablegen auf dem
  Dock-Symbol (`bundle.fileAssociations` in `tauri.macos.conf.json`; die Endungen der Aufnahmen stehen in `app/src/logic/recordingFormats.ts`).
  Siderea Planets ist Standard-App nur für die Projektdatei und SER, bei allen anderen Endungen nur „Alternate“, damit es das Programm des
  Nutzers nicht verdrängt.
- **Tastenkürzel**: ⌘ auf dem Mac, Strg sonst (Tooltips nennen das Kürzel der Plattform; Help hat ⇧⌘H bzw. F1, auf einem Buchstaben und einer Funktionstaste, weil ⇧⌘/ auf einer deutschen Tastatur ⇧⌘ß wäre); Liste und Unterschiede (Schritte mit ⌥⌘1 bis
  ⌥⌘7 bzw. Alt+1 bis Alt+7) stehen auf der Anwenderseite *Menus and settings*.
- **Thema**: Auf dem Mac folgt das Fenster dem Erscheinungsbild von macOS (Dunkel oder Hell), auch während es läuft; der Eintrag Theme im Menü Settings entfällt dort,
  Rotlicht schaltet das Häkchen „Red Light“ im Settings-Fenster ein. Sonst wählt man im Menü Theme Dark, Light oder Red Light, die Wahl wird gemerkt.
- **Bildbereich**: Unter Windows und Linux zoomt das Mausrad um den Zeiger. Auf dem Mac verschiebt Scrollen (Trackpad, Mausrad) das Bild; Zoomen
  geht mit gedrückter Option- oder Cmd-Taste plus Scrollen und mit der Zwei-Finger-Geste (Pinch). Ein Doppelklick (Doppeltippen) schaltet
  zwischen Fit und 100 % um, um den Zeiger; das Doppeltippen mit zwei Fingern (Smart Zoom) schickt die Web-View der Mac-App nicht an die Seite.
  Zeiger: offene Hand über dem Bild (geschlossene beim Ziehen), Fadenkreuz beim Aufziehen einer Region oder eines Zuschnitts, Pfeil des
  Rands oder der Ecke am Zuschnitt (`cropCursor` in `app/src/logic/crop.ts`), Pfeil ohne Bild.
- **Sprachausgabe**: Das Zahlenfeld meldet sich als Spinbutton mit Wert und Grenzen, die Statusleiste hat einen Fortschrittsbalken mit Wert und eine
  Meldung als `status`. Fokusring, Zahlenfeld und Regler sehen auf allen Plattformen gleich aus, siehe [Komponenten](#komponenten).
- Doppelklick auf eine Projektdatei im Finder und „Öffnen mit“ öffnen das Projekt, ebenso das Ablegen einer Aufnahme oder Projektdatei auf dem Fenster.
  Unter Windows (NSIS, `tauri.windows.conf.json`) und Linux (.desktop und MIME-Typ `application/x-sidereaplanets-project`, `tauri.linux.conf.json`,
  `app/src-tauri/linux/`) trägt der Installer dieselbe Zuordnung ein; die Datei kommt als Kommandozeilenargument (Pfad oder `file://`-Adresse,
  `app/src-tauri/src/launch.rs`). Läuft die App schon, reicht ein zweiter Start seine Dateien an die laufende App weiter
  (`tauri-plugin-single-instance`, nur Windows und Linux); welches Fenster sie bekommt, steht unter „Mehrere Fenster“.
- **Quit Siderea Planets (⌘Q)** ist ein eigener Eintrag des Menüs Siderea Planets, nicht der des Systems: macOS beendet die App bei
  `terminate:`, ohne sie zu fragen. Der Dock-Eintrag Beenden fragt deshalb nicht.

## Komponenten

### Schaltflächen

| Art | Aussehen | Einsatz |
|---|---|---|
| Standard | `--raised`, Umriss `--line-strong`, Höhe `--h-btn`, Radius `--r`, kräftiges Gewicht | Save Image im erledigten Schritt Stack, Update Preview, Load Scheme… und alle übrigen |
| Gefüllt | `--accent` mit `--on-accent` | die Aktion des offenen Schritts im Fuß des Schrittpanels (Select Recording…, Set Alignpoints, Align, Keep Best Frames, Stack, Do All, Save Image) oder „Continue: ‹Schritt› ›“; Cancel während einer Berechnung |
| Umrandet | durchsichtig, Umriss `--line-strong`, Hover `--raised` | alle Schaltflächen der Werkzeugleiste außer Cancel und Pause: Select Recording…, die Menüs (mit Pfeil nach unten), New Project, New Window, Open Project… und Save Project… (mit Icon), Help (mit Icon), About. Der Umriss zeigt, welches Icon und welcher Text zu welcher Schaltfläche gehören |
| Ohne Rahmen | durchsichtig, Hover `--raised` | Show am Bild |
| Textlink | `--accent-ink`, ohne Fläche | Aktionen in Gruppenköpfen: Keep, Reset |
| Umschalter | gedrückt (`aria-pressed`): auf `--accent-soft`, Text `--accent-ink`, ohne Umriss | Adjustments-Raster, Adjust ›, Before/After |
| Gesperrt | die ganze Schaltfläche gedimmt (`--o-disabled`) | jede Art, auch die gefüllte |
| Läuft | gesperrt, aber voll deckend, Text `--text`, Umriss `--accent`, davor ein drehender Kreis (`--accent`, langsamer bei reduzierter Bewegung) | die Aktion, deren Berechnung gerade läuft (Fuß des Schrittpanels, Update Preview) |

Gedrückt (Maustaste unten) liegt eine Schaltfläche auf `--o-pressed`.

Icons sind Linienbilder auf einem 16er-Raster, Strich `--icon-stroke` mit runden Enden, Farbe `--icon` (Hover: Textfarbe), ohne Füllung. Ausnahme: die
Icons von Cancel und Pause (reduzierter Zustand der Werkzeugleiste) folgen der Textfarbe des Knopfs (`currentColor`), damit sie auch auf dem
gefüllten Cancel lesbar bleiben.
Sie stehen links vom Text. Immer sichtbar sind fünf: New Project, ein Blatt mit Plus; New Window, ein Fenster mit Plus daneben; Help, ein
aufgeschlagenes Buch (Doku, nicht Info); Open Project…, eine Mappe; Save Project…, eine Diskette. Drei weitere erscheinen nur im reduzierten
Zustand der Werkzeugleiste, dann statt des Texts: About, ein Kreis mit i; Cancel, ein Kreuz; Pause, zwei Striche (im Pausenzustand ein
Dreieck für Weiter). Die SVG-Pfade stehen in `app/src/components/Toolbar.vue` (Pfade für Open und Save `M1.5 3.5h4l1.5 1.5h7.5v7.5h-13z` und `M2.5 2.5h8l3 3v8h-11zM5 2.5v3.5h5V2.5M5 13.5v-4h6v4`).

Pro Zeile ist höchstens eine Schaltfläche gefüllt. Gefahr trägt `--danger`, immer zusammen mit dem Text, nie allein als Farbe: Fehlermeldungen in der
Statusleiste und im Update-Dialog, und die bestätigende Schaltfläche des Verwerfen-Dialogs (`.btn.danger`, Text in `--danger`, nie die gefüllte
Hauptaktion). Save Image ist eine Standard-Schaltfläche.

### Schrittleiste

Eine Zeile (Höhe `--bar`, auf `--chrome`) mit den sieben Schritten **Open ·
Alignpoints · Align · Best Frames · Stack · Wavelets · Save**. Jeder Schritt ist eine „Pille“ (der eingeführte Name des Elements; kein Vollradius, sondern ein
Bedienelement mit Radius `--r` und Höhe `--h-btn`, Text `--fs`) mit seiner Nummer in einem runden Kreis (Ziffer `--fs-xs`, kräftig). Zwischen zwei Pillen
steht eine waagerechte Linie in `--line-strong` (nach einem erledigten Schritt `--ok`).

| Zustand der Pille | Aussehen | Verhalten |
|---|---|---|
| angezeigt (der Schritt im Panel) | Fläche `--accent-soft`, Text `--accent-ink`, kräftig, Kreis `--accent` mit Ziffer `--on-accent` | — |
| erledigt | ohne Fläche, Text `--text`, Kreis `--ok` mit Haken statt Ziffer | anklickbar, öffnet den Schritt; Tooltip nennt Schritt und Ergebnis („Alignpoints · 82 points“) |
| möglich, noch nicht erledigt | ohne Fläche, Text `--text`, Kreis mit Umriss `--line-strong` und Ziffer `--muted` | anklickbar |
| noch nicht möglich | Text `--off`, Kreis mit Umriss `--line`, Ziffer `--off` | nicht anklickbar, Tooltip nennt die Aktion des nächsten offenen Schritts („Run Align first“), ohne Aufnahme „Open a recording first“ |

Hover auf einer anklickbaren Pille: Fläche `--raised-h`. Erledigt und angezeigt zugleich: Fläche wie angezeigt, Kreis in
`--ok` mit Haken. Während einer Berechnung ist keine Pille anklickbar; ihr Aussehen bleibt. Die Leiste passt bei der
Mindestbreite von 1120 px ohne Umbruch und ohne Kürzung der Pillen hinein; gekürzt wird nur die Dateiangabe rechts.

Welcher Schritt erledigt, möglich oder gesperrt ist, steht unter [Zustände](#zustände).

### Schrittpanel

Das linke Panel zeigt nur den angezeigten Schritt, von oben nach unten:

1. **Ergebniszeile des vorigen Schritts**, nur wenn der angezeigte Schritt der nächste offene ist: Haken und Text in
   `--ok`, `--fs-s`, z. B. „✓ Alignpoints · 82 points“.
2. **Kopf**: „Step n of 7“ (`--fs-s`, `--muted`), darunter der Name des Schritts (`--fs-l`, kräftig), darunter ein Satz,
   was der Schritt tut (`--fs-s`, `--muted`). Die Sätze stehen unter [Bildschirme](#bildschirme).
3. **Wichtige Einstellungen** des Schritts, gebaut aus den üblichen Komponenten (Zeilen, Zahlenfelder, Regler,
   Häkchen, Segmente), ohne eigene Gruppenüberschrift, wenn es nur eine Gruppe ist.
4. **Advanced**: eine Zeile „▸ Advanced“ (kräftig) mit „n more settings“ rechts in `--muted`; ein Klick klappt die
   übrigen Einstellungen des Schritts auf („▾ Advanced“). Dort stehen sie vollständig, mit ihren Gruppenüberschriften.
   Kein Element aus `docs/ui.md` geht verloren. Aufgeklappt bleibt aufgeklappt, bis man es zuklappt
   (je Schritt im Browser-Speicher der App gemerkt, auch nach einem Neustart; nicht in der Projektdatei).
   Das Häkchen **Settings > Show Advanced Controls** klappt beim Setzen die Advanced-Bereiche aller Schritte auf; danach
   lässt sich jeder Bereich einzeln zu- und wieder aufklappen. Entfernt man das Häkchen, bleiben die Bereiche, wie sie sind.
5. **Fuß** (unten im Panel, scrollt nicht mit, Haarlinie oben, Panelabstand `--s-12`):
   - offener Schritt: die Aktion als gefüllte Schaltfläche in voller Breite; darunter
     „Then: ‹nächster Schritt›“ (`--fs-s`, `--muted`). Weitere Aktionen des Schritts (Update Preview im Schritt Wavelets) stehen
     als Standard-Schaltflächen in derselben Zeile links daneben.
   - erledigter, wieder geöffneter Schritt: oben das Ergebnis in `--ok`, darunter „‹Aktion› Again“ als
     Standard-Schaltfläche in voller Breite, darunter in `--fs-s` `--muted` „Running it again discards the results of the
     later steps.“ (nur, wenn es Schritte danach gibt, die etwas verwerfen würden), zuletzt gefüllt „Continue: ‹nächster offener
     Schritt› ›“.
   - noch nicht möglicher Schritt kommt nicht vor, er lässt sich nicht öffnen.

Während einer Berechnung ist die Aktion im Fuß gesperrt und zeigt, wenn ihre eigene Berechnung läuft, den Zustand *Läuft*; gefüllt ist dann nur Cancel in der Werkzeugleiste. Ein zweiter Klick startet nichts.

Nach jedem erfolgreichen Lauf öffnet sich der nächste Schritt von selbst (nach Select Recording also Alignpoints, nach Do All
Save). Nach Save Image bleibt Save offen und zeigt das Ergebnis; „Continue“ entfällt dort, an seiner Stelle steht
gefüllt „Select Another Recording…“ (öffnet wie Select Recording…).

Die Ergebnistexte:

| Schritt | Ergebnis (Ergebniszeile, Tooltip der Pille) |
|---|---|
| Open | ‹Dateiname› · ‹N› frames |
| Alignpoints | ‹n› points |
| Align | ‹N› frames rated |
| Best Frames | ‹k› of ‹N› frames kept |
| Stack | ‹n› frames · ‹B›×‹H› |
| Wavelets | Sharpening applied |
| Save | ‹Dateiname› |

### Show am Bild

Die Häkchen, die bestimmen, was das Bild und die Karten zeigen, liegen in einem Menü **Show ▾** oben rechts im Bildbereich, 10 px vom
Rand, als Schaltfläche ohne Rahmen auf einer Platte (`--canvas-chrome`, `--canvas-line`) mit Text `--on-canvas`. Je nach Schritt enthält es:

| Schritte | Einträge |
|---|---|
| Alignpoints, Align, Best Frames | Show Full Image, Show Region, Show Alignpoints, Show Align Data, Show Frame List, Show Quality Graph, Show Prefilter |
| Stack | Show Full Image, Show Alignpoints, Show Stack Graph, Show Stack List |
| Wavelets, Save | Show Full Image, Show Alignpoints, Show Preview Area |

Einträge ohne Wirkung (Show Full Image, Show Align Data, Show Prefilter, Show Stack Graph, Show Stack List) stehen gedimmt unter „Not
available yet“ am Ende des Menüs. Im Schritt Open gibt es kein Show. Die schwebenden Karten beginnen unter der Zeile mit Show.

Links oben im Bildbereich steht in derselben Art, aber nicht anklickbar, was das Bild zeigt: „Frame ‹n› of ‹N›“,
„Stack of ‹n› frames“ oder „Sharpened stack“. Im Schritt Wavelets steht links neben Show der Umschalter **Adjust ›**
(gleiche Form, gedrückt wie jeder Umschalter).

Text auf dem Bildbereich steht in `--on-canvas` (Hinweise wie „Select a recording or drop a video or images here“ in `--on-canvas-muted`),
nie in `--muted` oder `--accent-ink`: Der Bildbereich ist in jedem Erscheinungsbild dunkel, diese Töne wären im hellen unlesbar. Ohne geladene Aufnahme fehlen Bildname, Show und Zoom-Leiste; es steht nur der Hinweis.

### Häkchen und Auswahl

Native Checkboxen und Radiobuttons mit `accent-color: var(--accent)`, Beschriftung rechts daneben, Zeilenhöhe
`--h-field`. Gesperrt: Beschriftung in `--off`. Radiogruppen stehen untereinander; ihr Name steht als
Zwischenüberschrift (`--fs-s`, `--muted`) darüber, ohne Rahmen um die Gruppe.

### Zahlenfeld

Feld in `--field` mit Umriss `--line-strong`, Höhe `--h-field`, Standardbreite `--w-num` (Ausnahmen: 84 px bei vierstelligen Werten, 46–56 px in engen
Zeilen), der Wert rechtsbündig in `--font-mono`. Die Pfeiltasten rechts sind zwei Winkel (Chevrons), als Striche gezeichnet, auf jeder Plattform gleich:
keine gefüllten Dreiecke und keine Trennlinie. Fokus: der Ring (`--focus-w` in `--accent`, Abstand `--focus-offset`) geht um das ganze Feld.
Das Feld steht rechts in der Zeile, die Beschriftung links. Gesperrt: `--o-disabled` und Wert in `--off`, auch
außerhalb einer Zeile (Limit Setup) und wenn nur das Panel darum gesperrt ist.

Dezimaltrenner ist der Punkt. Nachkommastellen: Denoise 2, Sharpen 3, der Wert eines Layer-Reglers (als Text rechts neben dem Regler) 1,
Faktoren 1, Gamma 2, Verschiebung in RGB Align 2, Clip in Histogram 1, alles andere ganzzahlig.

### Regler

Spur in `--line-strong`, Griff rund in `--knob` mit Umriss `--line-strong`, auf jeder Plattform gleich. Die Spur wird links vom Griff nicht eingefärbt,
weil mehrere Regler keinen natürlichen Nullpunkt am linken Rand haben (Ebenen: −5.0 … 100.0, Brightness: −512 … 512).
Ein Regler ohne Bereich (Threshold vor Set Alignpoints) steht auf `--o-disabled`.

### Segmente

Ein Feld (`--field`, Umriss `--line-strong`, Radius `--r`, Höhe `--h-btn`) mit den Segmenten darin, ohne Trennlinien. Zwei Einsätze:

- als Auswahl aus zwei Möglichkeiten: Layer spacing (Dyadic (2^n) · Linear), Wavelet filter (Default · Gaussian).
  Gewählt: `--accent-soft` mit Text in `--accent-ink`, kräftig.
- als Gruppe verwandter Aktionen: No Align · Scan Frames; Remember · Restore · Difference.

### Menüs

Öffnen unter ihrer Schaltfläche, Fläche `--raised`, Umriss `--line-strong`, Radius `--r-l`, `--shadow`. Einträge `--h-field` hoch, Hover
`--accent-soft`. Ein Eintrag ist entweder eine Aktion, ein Häkchen, oder zeigt rechts seinen aktuellen Wert mit
„›“ für ein Untermenü. Trennlinien gruppieren. Escape und ein Klick daneben schließen.

**Open Project…** und **Save Project…** sind eigene Schaltflächen ohne Rahmen in der Werkzeugleiste, rechts neben dem Menü Settings
(Projektdatei, `docs/formats.md`). Beide sind während einer Berechnung gesperrt, Save Project… zusätzlich ohne geladene Aufnahme.

**Save Image** gibt es zweimal: gefüllt als Aktion des Schritts Save (das geschärfte Bild, fünf Dateitypen) und als
Standard-Schaltfläche im erledigten Schritt Stack unter dem Ergebnis (das Summenbild, sieben Dateitypen). Beide tragen den Pfeil nach unten und öffnen
beim Anklicken ein Menü mit der Auswahl des Dateityps (rechts steht die Endung). Ein Klick auf einen Eintrag öffnet den
Speichern-Dialog des Betriebssystems für genau diesen Typ. Der Typ steht vor dem Dialog, weil das Dialog-Plugin den gewählten Filter nicht zurückmeldet.
Mit ⌘S bzw. Strg+S speichert die App im zuletzt gewählten Dateityp, ohne die Auswahl zu zeigen.

**Settings** enthält: **Preview Area** (Untermenü, Größe des Quadrats in der Bildmitte, das die Vorschau im Schritt Wavelets rechnet: 2048 · 1024 · 512 ·
256 · 128 px im Quadrat), **Theme** (Dark · Light · Red Light; auf dem Mac entfällt der Eintrag, siehe [Plattformen](#plattformen)), **Show Advanced Controls**,
**Show CPU and Memory Usage**, darunter getrennt unter der Zwischenzeile „Not available yet“ die gedimmten Einträge ohne Wirkung (Automatic Processing,
Autodetect Color/BW, Luminance Setting, Stretch FIT/TIFF, Play Sounds, Swap Red/Blue Channel, Wait When Loading a Single Image, Maximize During Messages, Save
to Subdir, Bias Subtract). Einträge mit „›“ öffnen ihr Untermenü als Flyout rechts neben dem Eintrag (bei Hover oder
Fokus), gleiche Fläche wie das Menü; darin stehen Häkchen oder eine Auswahl.

### Panels und Gruppen

Panels haben keinen eigenen Kopf mit Minimieren/Maximieren. In den Seitenpanels ist die Überschrift einer Gruppe ein Streifen über die ganze Panelbreite
auf `--chrome` (Zeilenhöhe `--h-row`, `--fs-s`, kräftig, `--muted`) mit einer Haarlinie darüber und darunter; im Settings-Fenster bleiben die Gruppenköpfe
schlichter kräftiger Text. Innenabstand des Panels `--s-12`. Aktionen, die zur Gruppe gehören
(Keep und Reset bei Contrast/Brightness), stehen als Textlinks rechts in der Gruppenüberschrift.

Scrollbalken (Panels, Seitenliste der Doku, Text) sind schmal: Griff `--s-6` breit mit `--s-2` Luft auf beiden Seiten, ohne Pfeilknöpfe, Spur durchsichtig, Griff in
`--line-strong` mit Radius `--r`, beim Überfahren `--off`. Der Standardbalken von Windows kommt nirgends vor; er würde
außerdem 17 px der 320 px des Panels kosten und Beschriftungen wie „Min. distance between points (px)“ umbrechen.

### Schwebende Karten

Frame List, Quality Graph und Alignpoints Used for Stacking liegen als Karten
oben rechts über dem Bild, untereinander gestapelt, 236 px breit, mit Titel und Schließen-Kreuz. Sie sind undurchsichtig: `--panel`,
Umriss `--line-strong`, Radius `--r-l`, `--shadow`, ohne Unschärfe und ohne Transparenz. Sichtbar sind sie,
solange das zugehörige Häkchen im Menü Show gesetzt ist; das Kreuz nimmt das Häkchen heraus. Lange Listen scrollen in der Karte.
Die Karten sind nicht verschiebbar.

- Frame List: Check All · Check None · Clear List (gesperrt), darunter die Frames („Frame 10“) mit Häkchen, nach Align nach Qualität sortiert
  mit dem Wert rechts.
- Go to Best Frame: zweite Zeile der Karte unter den drei Schaltflächen, kompakte
  Standardschaltfläche über die volle Kartenbreite, bis Align gelaufen ist gesperrt; Wirkung siehe „4 Best Frames“.
- Quality Graph: Liniendiagramm, Quality in `--accent`, Difference in `--series-2` (im Rotlicht gestrichelt, damit sich die Linien auch ohne Farbe unterscheiden), Legende darunter. Vor Align steht
  ein Hinweis statt leerer Achsen.

### Rückfrage vor dem Verwerfen

`app/src/components/DiscardDialog.vue` (PLANETS-30), gebaut wie der Update-Dialog (Hintergrund `--scrim`, z-Index 110 über den
anderen Dialogen, Karte `--w-dialog` breit). Er erscheint, wenn die Aufnahme gewechselt, das Fenster
geschlossen (Schließen-Knopf, Alt+F4, ⌘W) oder die App beendet wird (Mac: Quit Siderea Planets, ⌘Q) und das Fenster ein Ergebnis hält,
das in keiner Datei steht: der Stack, den *Save Image* nicht geschrieben hat, oder das geschärfte Bild nach Do All (`logic/discard.ts`).

- Kopf „Discard the unsaved result?“ (`--fs-l`, kräftig), darunter in `--muted` ein Satz, der das Ergebnis und die Folge nennt
  („The stack has not been saved. Closing the window discards it. Use Save Image to keep it.“).
- Fuß, rechtsbündig: **Cancel** (Hauptschaltfläche in `--accent`, beim Öffnen fokussiert, Escape und Klick auf den Hintergrund) und ganz rechts die
  Schaltfläche, die verwirft und weitermacht: **Discard and Open**, **Discard and Close** oder **Discard and Quit** (`.btn.danger`: Text in `--danger`, nicht gefüllt).
- Solange er offen ist, erreichen weder Tastenkürzel noch Menüleiste das Fenster dahinter; ein zweites Quit stellt die Frage nicht noch einmal.
- Kein Ergebnis in Gefahr: kein Dialog. Das gilt vor dem Stack, nach dem Speichern des Stacks (solange danach nichts geschärft wurde) und nach
  dem Speichern des geschärften Bildes. Das Fenster meldet dem Rust-Teil, ob es etwas hält (`set_unsaved_results`); der hält das Schließen
  dieses Arbeitsfensters dann zurück (`app/src-tauri/src/leave.rs`) und das Fenster antwortet mit `leave_app`; beim Beenden fragt jedes Fenster
  mit Ergebnis nacheinander, siehe „Mehrere Fenster“.

### Update-Dialog

`app/src/components/UpdateDialog.vue` (PLANETS-13), modal wie der About-Dialog: Hintergrund `--scrim` über dem ganzen Fenster
(z-Index 100), Karte `--w-dialog` breit auf `--panel` mit Umriss `--line-strong`, Radius `--r-l` und `--shadow`, Innenabstand `--s-24` (unten `--s-16`).
Er erscheint, wenn die Suche beim Start oder Check for Updates… eine neuere Version findet. Die breite Ansicht des About-Dialogs (Lizenzen) ist `--measure` breit.

- Kopf: „Siderea Planets ‹Version› is available“ (`--fs-l`, kräftig), darunter „You have version ‹aktuelle›.“ in `--muted`.
- „What’s new“ (Überschrift `--fs-s`, `--muted`) und darunter die Release-Notes als reiner Text in einem Feld (`--field`, Umriss `--line`,
  höchstens 220 px hoch, scrollt, per Tab erreichbar). Sie kommen von der Release-Seite und werden nie als HTML gedeutet. Ohne Notes
  steht dort „This release has no notes.“ in `--muted`.
- Fuß, rechtsbündig: **Skip This Version** (Textschaltfläche, ganz links), **Later** (Standard) und **Install and Restart**
  (Hauptschaltfläche in `--accent`, beim Öffnen fokussiert; ist sie gesperrt, bekommt Later den Fokus). Escape heißt Later; Tab bleibt
  im Dialog. Braucht eine Sprache mehr Platz, bricht die Reihe der Schaltflächen um.
- Zustände: *Gesperrt* während einer Berechnung (Tooltip „A calculation is running. …“) und wenn sich die Installation nicht selbst
  aktualisieren kann (.deb, portable EXE unter Windows, erkannt am fehlenden `uninstall.exe` neben dem Programm): dann steht zusätzlich ein Hinweis im Stil der Hinweiszeile (`--accent-soft`, Streifen links in `--accent`) mit
  der Adresse der Release-Seite. *Installiert gerade*: alle drei Schaltflächen gesperrt, darüber „Downloading… ‹n›%“ mit Balken (`--s-6` hoch)
  in `--accent` auf `--raised`, bei unbekannter Größe „Downloading…“; läuft noch eine Berechnung, „Waiting for the calculation to finish…“
  ohne Balken. *Fehler*: derselbe Hinweis mit dem Text in `--danger` (zusammen mit dem Text, nie allein als Farbe), die Schaltflächen sind wieder frei.
- Reihenfolge der Dialoge: Ist About offen, erscheint der Update-Dialog erst nach dessen Schließen. Solange einer von beiden offen ist,
  erreichen weder Tastenkürzel noch Menüleiste das Fenster dahinter; die Neu-Laden-Tasten bleiben im Release-Build trotzdem abgefangen.
- Der Check hat zwei Einstiege: Check for Updates… in der Menüleiste (Mac, Menü Siderea Planets) bzw. im Menü Settings (Windows, Linux)
  und das Häkchen „Check for updates automatically“ im Menü Settings.

### Bildbereich

Hintergrund `--canvas`, das Bild mittig mit 12 px Rand eingepasst, ein kaum sichtbarer Umriss zeigt die Bildgrenze.
Überlagerungen (Alignpoints in `--ap-point`, `--ap-ring` und `--ap-shift`, Preview Area als gestricheltes Rechteck in `--accent`) liegen deckungsgleich auf dem
Bild und zoomen mit.

Beschriftung oben links, Zoom-Leiste und die Beschriftungen Before und After sind Platten: `--canvas-chrome` mit `--canvas-line`, Radius `--r-l`, `--blur` darunter,
Schrift mono. Die Zoom-Leiste unten mittig: − · aktueller Maßstab in Prozent der
Bildpixel (Klick setzt 100 %) · + · Fit, in den Schritten Wavelets und Save zusätzlich der Umschalter **Before/After**, der das
unbearbeitete Summenbild zeigt. Zoomen und Verschieben mit Maus oder Trackpad (siehe [Plattformen](#plattformen)); Ziehen verschiebt. Das Bild folgt der Größe der Fläche, bis der Nutzer zoomt oder
verschiebt (ein Klick ohne Bewegung zählt nicht); bei jedem Schrittwechsel wird es neu eingepasst, weil sich die Fläche mit
Frame-Leiste und rechtem Panel ändert.

**View Compare** (die Schaltfläche des Adjustments-Panels): teilt das Bild im Schritt Wavelets
an einer senkrechten **Trennlinie** in zwei Hälften: links das Summenbild ohne alles (**Before**), rechts das Bild mit Schärfung und
Karten (**After**, das, was der Bildbereich sonst zeigt). Beide Hälften haben denselben Zoom und dieselbe Lage, es ist ein Bild in zwei
Ausschnitten. Die Linie ist `--s-2` breit in `--on-canvas`, in der Mitte der Griff: ein Bedienelement mit Radius `--r` (keine Kapsel), `--accent`-Rand und zwei Pfeilen in `--accent`. Der Griff und ein `--s-32` breiter Streifen um die Linie sind
ziehbar (Cursor ↔); der Rest des Bildbereichs verschiebt weiter das Bild. Die Linie sitzt bei einem Anteil der Breite des Bildbereichs
(Start 0,5, Grenzen 0,02 … 0,98), bleibt also beim Zoomen und Verschieben stehen; mit Fokus auf dem Griff stellen die Pfeiltasten sie in 5-%-Schritten ein.
Die Beschriftungen **Before** und **After** stehen unten links und unten rechts im Bildbereich (Platte wie die Beschriftung oben
links, 12 px Rand); eine Beschriftung verschwindet, wenn zwischen Linie und Rand weniger als 84 px bleiben. Solange die
Teilung läuft, entfällt die Beschriftung oben links („Sharpened stack“). **Before/After** in der Zoom-Leiste zeigt weiterhin eines der
beiden Bilder ganz: es beendet die Teilung, und die Schaltfläche View Compare beendet *Before*. Die beiden laufen nie zugleich. Nur
im Schritt Wavelets; die Schaltfläche steht wie alle gedrückten Adjustments-Schaltflächen in `wavelet.functions` der Projektdatei, die
Lage der Linie nicht. Eine Seite-an-Seite-Variante (zwei Bildflächen) gibt es nicht.

### Frame-Leiste

Höhe `--bar`, auf `--chrome`. Von links: Statuspunkt mit Text („Loaded“ blass, „Aligned“ kräftig in `--ok`), „Go to frame“ als Zahlenfeld, die Pfeile ← →, daneben der
Play-Button (Dreieck, im Lauf zwei Balken als Pause; Tooltip mit „Space“), „Duration (s)“ als Zahlenfeld mit einer Nachkommastelle, ein Auswahlmenü für die Geschwindigkeit (1×, 2×, 5×, 10×), der Regler über alle
Frames in voller Restbreite, rechts „Frame 5 of 10“.

Play zeigt die Frames nacheinander, jeden `Dauer / Anzahl Frames` lang. Startwert der Dauer ist die echte Länge der Aufnahme (AVI: Frames / fps, SER:
letzter minus erster Zeitstempel, mehrere Videos: Summe der Längen ohne die Pausen dazwischen), ohne Zeitinfo 25 fps; sie wird bei jeder neuen Aufnahme
neu gesetzt und lässt sich im Lauf ändern. Die Geschwindigkeit verkürzt die Zeit je Frame um den Faktor (Dauer / Frames / Faktor), gilt auch im Lauf und bleibt bei einer neuen Aufnahme. Es läuft am gezeigten Frame los und hält am letzten an (Play dort beginnt bei Frame 1), Pause bleibt stehen.
Höchstens eine Anfrage an den Kern zugleich, ein Frame im Voraus (der nächste wird gelesen, während der aktuelle zu sehen ist): ist ein Frame später da als fällig, wird keiner übersprungen, das Abspielen läuft so schnell wie die Frames laden und holt
nicht in einem Schub auf. Regler, Pfeile, Go to frame, ein Schrittwechsel und eine andere Aufnahme halten es an; die Leertaste schaltet Play und Pause, solange
weder ein Eingabefeld noch ein Button den Fokus hat. Der Ablauf liegt in `app/src/playback.ts`, die Zeiten in `app/src/logic/playback.ts`.

### Statusleiste

Höhe `--status`, auf `--chrome`. Sechs Felder, durch Linien getrennt, Schrift mono in `--fs-s` und `--muted`, Meldungen in `--text`, eine Fehlermeldung
(„… failed: …“) in `--danger`, zusammen mit dem Text:

1. Fortschrittsbalken (`--s-6` hoch, `--accent`) mit Prozentzahl, 176 px breit
2. aktuelle Aktion, z. B. „Aligning frame: 4“
3. Ergebnis, z. B. „Alignment finished“
4. Position unter dem Mauszeiger in den Schritten Wavelets und Save, z. B. „X=200 Y=201 Stack=10“: das Pixel des angezeigten Bilds
   (gedreht und gespiegelt, wie es zu sehen ist), leer außerhalb des Bilds und in den anderen Schritten
5. „Time used … · Time left …“
6. Version · Commit · Bauzeit, z. B. `0.1.0 · a4e826b · 2026-11-13 13:38` (Ortszeit auf die Minute, Unbekanntes fällt
   weg), Tooltip „Version of Siderea Planets and the time this build was made.“ Commit und Bauzeit setzt `app/vite.config.ts` beim Bau des Frontends

Reicht die Breite nicht, behält das Ergebnis (Feld 3) seinen Text in voller Länge (höchstens 60 % der Leiste, eine längere Fehlermeldung wird mit „…“
gekürzt); dafür geben die weniger wichtigen Felder nach, jedes mit „…“ gekürzt (die Aktion am stärksten, dann Version und Zeit). Fortschritt und Auslastung behalten
ihre Breite, das Positionsfeld fehlt, solange es leer ist.

Die Texte der Meldungen stehen im Frontend (`app/src`); der Ablauf, zu dem sie gehören, in `docs/workflow.md`.

Ganz links, vor dem Fortschrittsbalken, steht die **Auslastung** der App: „CPU (12)“ mit der Last als Anteil aller
12 Kerne („ 50 %“, ab 90 % `--accent` und kräftig) und „RAM“ mit dem belegten Speicher („1.5 GB“), Werte in `--text`, Beschriftung
`--muted`, ein Strich statt des Werts ohne Messung, Tooltips erklären die Zahl. Bei Platzmangel fällt zuerst der Speicher weg, nie
bricht die Zeile um. Gemessen wird nur bei sichtbarem Fenster; ein Schalter in den Settings (Show CPU and Memory Usage) blendet das Feld aus.

Reihenfolge des Wegfallens: zuerst der Speicher, dann die ganze Auslastung. Die Felder 4 bis 6 (Position, Zeit, Version) fallen
nicht weg und behalten ihre Breite; Aktion und Ergebnis (Felder 2 und 3) werden mit „…“ gekürzt und zeigen den ganzen Text im Tooltip.

## Zustände

Die Sperrlogik steht in `docs/workflow.md`; hier steht, wie sie aussieht.

Pillen der Schrittleiste je Zustand (✓ erledigt, ● nächster offener Schritt, ○ möglich, – gesperrt). Angezeigt ist
nach jedem Lauf der nächste offene Schritt (●); jede Pille mit ✓ oder ○ lässt sich öffnen.

| Zustand | Open | Alignpoints | Align | Best Frames | Stack | Wavelets | Save |
|---|---|---|---|---|---|---|---|
| leer | ● | – | – | – | – | – | – |
| Aufnahme geladen | ✓ | ● | – | – | – | – | – |
| Alignpoints gesetzt | ✓ | ✓ | ● | – | – | – | – |
| ausgerichtet | ✓ | ✓ | ✓ | ● | – | – | – |
| begrenzt | ✓ | ✓ | ✓ | ✓ | ● | – | – |
| gestackt | ✓ | ✓ | ✓ | ✓ | ✓ | ● | ○ |
| geschärft (Do All gelaufen) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ● |
| gespeichert | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

- Save ist schon nach Stack möglich, weil Save Image ein noch nicht angewendetes Do All selbst nachholt.
- Wavelets gilt als erledigt, solange das Ergebnis von Do All zu den aktuellen Wavelet-Werten passt; ändert man danach
  eine Ebene oder eine Einstellung des Schritts, verliert die Pille den Haken und Wavelets ist wieder der nächste
  offene Schritt. Save verliert dabei ebenfalls den Haken.
- Open bleibt immer anklickbar; Select Recording… dort (oder in der Werkzeugleiste) öffnet eine neue Aufnahme und setzt alles auf
  „Aufnahme geladen“.

**Erneutes Ausrichten:** Set Alignpoints und Align bleiben nach ihrem ersten Lauf
bedienbar, auch nach Best Frames, Stack und Wavelets, damit man andere Punkte, eine andere Region oder eine andere
Boxgröße ausprobieren kann, ohne die Aufnahme neu zu öffnen. Ein neuer Lauf verwirft alles, was auf der alten
Ausrichtung aufbaut: Qualität und Frame-Auswahl (alle Frames wieder angehakt), Verschiebungsstriche der Punkte, Stack,
geschärftes Bild und Farbanpassung, in der Oberfläche wie im Rechenkern (`StackState`, `WaveletState`, `ColorState`,
`ExportState`, `AlignState`). Der Zustand fällt auf „Alignpoints gesetzt“ zurück, die Pillen ab Best Frames sind wieder
gesperrt und nach dem Lauf öffnet sich der nächste offene Schritt (nach Set Alignpoints Align, nach Align Best Frames). Im
wieder geöffneten Schritt steht der Hinweis „Running it again discards the results of the later steps.“ unter „‹Aktion› Again“.
Align verwirft beim Start, nicht erst am Ende: Bricht man
ab, bleibt kein altes Ergebnis stehen, und Save Image kann kein Bild des alten Stacks schreiben. Auch ein erneutes
Keep Best Frames nach Stack verwirft den Stack. Regler, Wavelet-Einstellungen und das gemerkte Bild (Remember) bleiben erhalten.

**Während einer Berechnung** (Align, Stack, Update Preview, Do All): die Aktion im Fuß des Schrittpanels ist gesperrt, keine
Pille ist anklickbar, Cancel ist
gefüllt, Pause ist aktiv und heißt nach dem Anhalten „Resume“. Der Balken in der Statusleiste läuft, Feld 2 nennt
den aktuellen Frame, Feld 5 die Zeiten. Außerhalb einer Berechnung sind Cancel und Pause gesperrt und der Balken steht auf
0 % (auch nach einem Abbruch oder Fehler). Das Ergebnis
von Keep Best Frames steht im Ergebnisfeld als „8 frames will be stacked · weakest kept: 72%“ (Qualität des schwächsten behaltenen Frames).

## Bildschirme

Je Schritt: der Satz im Kopf (Englisch wie die Oberfläche), die wichtigen
Einstellungen, was unter Advanced liegt, und die Aktion im Fuß. Die Gruppen und Felder sind in `docs/ui.md` beschrieben;
die Einteilung in wichtig und Advanced ist die Vorgabe dieses Dokuments.

### 1 Open

*„Choose a recording: a SER or AVI video or a series of images. You can also drop it onto the window.“*

- Wichtig: **Recent Recordings**, die zuletzt geöffneten Dateien als Zeilen (Name, darunter der Ordner in `--fs-s` `--muted`), ein
  Klick öffnet die Datei; am Zeilenende ein kleines **×** (`--muted`, Tooltip und Screenreader-Name „Remove from list“, per Tastatur erreichbar) und im
  Kontextmenü (Rechtsklick) **Remove from list** nehmen nur den Eintrag aus der Liste, ohne zu öffnen und ohne die Datei anzufassen (im Menü
  Recent Recordings der Werkzeugleiste ebenso; das Mac-Menü Open Recent folgt der Liste); leer „No recent recordings“ in `--muted`. Darunter **Clear Recent** (kleine Textschaltfläche, nur bei nicht leerer
  Liste), im Menü Recent Recordings der Werkzeugleiste als letzter Eintrag nach einer Trennlinie, im Mac-Menü Open Recent als **Clear Menu**. Nach dem Laden steht darüber die geladene Datei mit
  Codec, Größe und Frame-Zahl. Mit geöffneter Aufnahme folgt darunter die Gruppe **Calibration** (Überschrift wie die anderen
  Gruppen, Tooltip erklärt Darkframe und Flatfield) mit zwei Zeilen **Darkframe** und **Flatfield**: Name kräftig, darunter in `--fs-s`
  die Datei mit Größe („dark.ser · 1024×680“) oder „None“ in `--muted` (zu lang: mit „…“ gekürzt, voller Name im Tooltip), darunter zwei
  kleine Standard-Schaltflächen **Load…** (mit Datei **Replace…**) und **Remove** (ohne Datei gesperrt). Dieselbe Zeile (`CalibrationRow.vue`)
  steht für das Referenzbild im Schritt Alignpoints. Die Schaltflächen sind ohne Aufnahme und während einer Berechnung gesperrt.
- Advanced: entfällt.
- Aktion: **Select Recording…** (der Knopf öffnet Videos und Bildserien). Select Recording… und Recent Recordings in der Werkzeugleiste bleiben und tun dasselbe.
- Bildbereich vor dem Laden: mittig „Select a recording or drop a video or images here“ in `--muted`.

### 2 Alignpoints

*„Places marks on surface details that every frame is lined up on. Move the slider left for more points, right for fewer.“*

- Wichtig: der Threshold-Regler mit „more points“ links, „fewer points“ rechts und „Threshold“ in der Mitte, nach dem Setzen
  „Threshold · 82 points“; Min. distance between points (px); Min. distance from image edge (px);
  **Draw Region** als Umschalter in voller Breite
  (Set Alignpoints braucht die Region; zeichnen lässt sie sich vor und nach Set Alignpoints, bis Align gelaufen ist).
- Advanced: der Rest der Gruppe Point Placement: Brightness measure mit Min. brightness (0–255) und Max. brightness (0–255), je eine Zeile, Number of alignpoints,
  Keep points inside the scan frame (Häkchen, Tooltip beschreibt die Wirkung); darunter die Gruppe **Reference Image** (eine Zeile `CalibrationRow`, siehe Schritt Open).
  Ist ein Referenzbild geladen, zeigt der Bildbereich in diesem Schritt es statt eines Frames (Beschriftung „Reference image · ‹Name›“),
  und die Frame-Leiste entfällt (`docs/stacking.md`, „Referenzbild“).
- Aktion: **Set Alignpoints**. Frame-Leiste sichtbar (nicht mit Referenzbild).

### 3 Align

*„Lines up every frame on the alignpoints and rates how sharp each one is.“*

- Wichtig: Box size per point (px); Max. point shift (px).
- Advanced: der Rest der Gruppe Alignment setup. Von den Segmenten No Align · Scan Frames (Beschriftung „Alignment mode“) ist No Align noch
  ohne Funktion: gesperrt mit Tooltip „Not available yet“, darunter der Hinweis „No Align: not available yet“. **Scan Frames** ist ein Umschalter
  (gedrückt = Scan Frame gezeichnet oder wird gezeichnet; der Hinweis darunter sagt dann „Drag a rectangle in the image“), nur vor Align
  bedienbar, Tooltip beschreibt die Wirkung. Im Bild ist der Scan Frame ein gepunktetes Rechteck in `--series-2` (die Region ein gestricheltes
  in `--accent`). **Estimate rotation** ist ein freies Häkchen mit Tooltip; der Winkel je Frame steht hinter der Qualität in der Frame List.
  Show alignment bleibt gesperrt mit „Not available yet“.
  **Align by center of gravity** ist frei: Häkchen, darunter eingerückt
  (20 px) **Brightness threshold** (0–255, Standard 20), Feld und Beschriftung nur mit dem Häkchen aktiv, sonst auf `--o-disabled` gedimmt und
  Tooltip „Turn on Align by center of gravity to use it.“ Tooltip des Häkchens: „Follows the planet by the center of its brightness,
  however far it jumps between frames. For a whole planet against a dark sky; leave it off for the Moon or the Sun in close-up.“,
  des Felds: „Pixels up to this brightness (0–255) do not count toward the center: the sky and its noise. Raise it if a moon or a
  bright edge pulls the planet off.“
- Aktion: **Align**. Frame-Leiste sichtbar.

### 4 Best Frames

Der Schritt heißt in Pille, Panelkopf und Menü Go to Step **Best Frames**, seine Aktion **Keep Best Frames**
(erledigt „Keep Best Frames Again“, gesperrt „Run Keep Best Frames first“). Statustext während des Laufs: „Keeping N of M frames“.

*„Keeps the sharpest frames and drops the rest. Only the kept frames go into the stack.“*

- Wichtig: die Gruppe Limit Setup vollständig (At least % of the best quality, Best % of frames, Best frames per point, Best number of frames), darunter das **Qualitätsdiagramm**: ein Balken je Frame, nach Qualität
  sortiert, bestes Frame links; Fläche `--field`, Umriss `--line`, volle Panelbreite, 76 px hoch. Behaltene Frames in
  `--accent`, verworfene in `--line-strong`. Die Grenze ist eine gestrichelte Linie in `--text` mit dem Wert rechts
  (`--fs-xs`, `--muted`): bei At least % of the best quality waagerecht auf der Höhe des Werts, bei den übrigen Arten senkrecht nach
  dem letzten behaltenen Frame. Unten „sharpest“ links und „blurriest“ rechts (`--fs-xs`, `--muted`). Bei mehr Frames
  als Pixeln fasst ein Balken mehrere Frames zusammen. Das Diagramm folgt jeder Änderung des Werts sofort und hat eine
  Textalternative („Quality of 10 frames, best first. 8 are kept.“). Ausnahme Best frames per point: Welche Frames je Punkt
  bleiben, rechnet erst der Rechenkern; das Diagramm zeigt in dieser Art die Auswahl des letzten Keep Best Frames (davor alle
  Frames) und folgt dem Wert nicht sofort.
- Go to Best Frame: Standardschaltfläche über die volle Panelbreite unter dem Diagramm, bis Align
  gelaufen ist gesperrt. Sie zeigt den ersten Platz der Rangliste im Bildbereich und in der Frame-Leiste und öffnet den Schritt
  Alignpoints, dort steht oben ein Hinweis (Fläche `--accent-soft`, Streifen links in `--accent`): „Best frame: 295. Run Set Alignpoints
  and Align again to line all frames up on this one.“ (Nummer ab 1). Die Ergebnisse bleiben, bis Set Alignpoints läuft.
- Advanced: entfällt.
- Aktion: **Keep Best Frames**. Frame-Leiste sichtbar.

### 5 Stack

*„Adds the kept frames into one image with far less noise.“*

- Wichtig: Use nearest points; Correct geometry.
- Advanced: die übrigen Stacking-Optionen (Even out frame brightness, Stretch histogram after stacking, De-rotate images, Ignore edge pixels (px));
  die Gruppe Create AVI mit Frame rate (fps), Save Aligned Video… mit Sort by quality und Save Averaged Video… mit Average of n frames.
  **Alles, was hier steht, wirkt** (PLANETS-27): Eine andere Ausgabegröße, Resampling, Drizzling, Codec, Compression quality, andere
  Bildgrößen des Videos, Use prefilters und die Methode Compressed gibt es nicht und werden nicht angeboten (`docs/stacking.md`, „Nicht
  umgesetzt“). **De-rotate images** ist frei (Abschnitt [Derotation](#derotation)).
- Aktion: **Stack**. Im erledigten Schritt steht unter dem Ergebnis **Save Image** als Standard-Schaltfläche für das
  Summenbild.

### 6 Wavelets

*„Sharpens the stack. Raise the first layers for fine detail, then press Do All to apply them to the whole image.“*

- Wichtig: die Häkchen **Color** und **Sharpen brightness only** (gesperrt bei Graustufenaufnahmen, Sharpen brightness only zusätzlich ohne Color); die sechs Ebenen mit **Reset Wavelets** als
  Textlink in der Überschrift. Eine Ebene belegt zwei Zeilen: oben Häkchen mit Ebenennummer, Denoise, Sharpen und die
  Preview-Schaltfläche (Auge-Symbol), darunter der Regler in voller Breite mit seinem Wert als Text rechts daneben (z. B. „10.0“). Über der ersten Ebene stehen die
  Spaltenköpfe Layer · Denoise · Sharpen · Preview. Die Preview-Schaltfläche ist noch ohne Funktion und gesperrt (Tooltip
  „Not available yet“).
- Advanced (Gruppe Wavelet Settings): Run Do All automatically, Keep layer values for a new stack, Layer spacing (Dyadic (2^n) · Linear), First layer size und
  Size step, Wavelet filter (Default · Gaussian), Move all sliders together; Saved Schemes (Liste gesperrt) mit Load Scheme… und Save Scheme…; Realign with Processed und Stack Again. Beide sind gesperrt; Realign
  trägt wie die gesperrten Stack-Optionen Tooltip und den Hinweis „Not available yet“ (darunter).
- Aktion: **Do All**, links daneben **Update Preview** als Standard-Schaltfläche in derselben Zeile.
- Rechtes Panel **Adjustments**: Raster aus drei Spalten und fünf Zeilen, jede Schaltfläche ein Umschalter für ihr Panel. Aktiv sind Histogram, Gamma,
  Color Mixing, Flip and Rotate, RGB Align, RGB Balance, Resize Image, Denoise/Deringing, Masking, View Compare und Crop; View Zoomed, View Stack Size, Wavelet Filter und Show Line Graph sind
  gesperrt. Darunter Contrast/Brightness mit zwei Reglern, je Beschriftung und Zahlenfeld über dem Regler (Keep ist gesperrt) und Remember ·
  Restore · Difference mit der Auswahl „Show:“ Current image · Remembered image. **Adjust ›** oben im Bildbereich links neben Show blendet das rechte
  Panel aus und ein; der Bildbereich nimmt den frei werdenden Platz.

### 7 Save

*„Writes the finished image to a file.“*

- Wichtig: ein Satz in `--fs-s` `--muted`, was gespeichert wird: „Saves the sharpened stack with your color and tone settings.“
  Passt das Ergebnis von Do All nicht zu den aktuellen Werten, darunter: „Your latest changes are applied to the whole image first (Do All).“
- Advanced: entfällt.
- Unter dem Hinweis die Gruppe **Crop** (Text, **Crop…**, **Remove Crop**) und darunter die Gruppe **Size** („The picture is saved at 300 × 400 px.“, bei gedrehtem oder gespiegeltem
  Bild „It is turned 15.0° clockwise.“, dazu ein Hinweis, wo man Flip and Rotate und Resize Image findet); beide Gruppen mit einer Linie getrennt.
- Aktion: **Save Image** mit dem Menü der fünf Dateitypen („TIFF 16-bit (.tif)…“). Im erledigten Schritt steht der Dateiname als Ergebnis.

### Karten hinter den Adjustments-Schaltflächen

Die Schaltflächen des Panels **Adjustments** öffnen Karten, die Form ist die der schwebenden Karten (Frame List, siehe
[Schwebende Karten](#schwebende-karten)): oben rechts über dem Bild, 236 px breit, Titel und Schließen-Kreuz, nicht
verschiebbar. Die Karten sind aus den vorhandenen Komponenten gebaut.

Dieser Abschnitt legt die Karten **Histogram**, **Gamma**, **Color Mixing**, **RGB Align**, **RGB Balance**, **Denoise/Deringing** und **Masking** fest;
die Verfahren dahinter stehen in `docs/wavelets.md`. **View Compare** ist keine Karte, sondern eine Ansicht (siehe [Bildbereich](#bildbereich)).
Contrast/Brightness bleibt das feste Panel unter dem Raster. **Flip and Rotate** und **Resize Image** stehen im Abschnitt
[Drehen und Größe](#drehen-und-größe), **Crop** hat ein eigenes Werkzeug, siehe [Zuschneiden](#zuschneiden). Die übrigen Schaltflächen
(View Zoomed, View Stack Size, Wavelet Filter, Show Line Graph) sind gesperrt („Not available yet“); wer eine davon baut, legt ihre Karte hier fest.

**Gemeinsames Verhalten**

- Jede Adjustments-Schaltfläche ist ein Umschalter: gedrückt zeigt sie ihre Karte, ein zweiter Klick oder das Kreuz in der
  Karte schließt sie und löst die Schaltfläche. Mehrere Karten sind gleichzeitig offen und liegen in der Reihenfolge des
  Öffnens untereinander; reicht die Höhe nicht, scrollt der Kartenstapel.
- Die Karten stellen Werte ein, sie sind keine Schritte. Das Bild im Bildbereich folgt jeder Änderung sofort; die Werte
  gelten auch für das Ergebnis von Do All und für Save Image. Eine geschlossene Karte behält ihre Werte, nur **Reset**
  nimmt sie zurück.
- Die Werte werden immer auf das Ausgangsbild angewendet, nicht aufeinander gestapelt, in dieser Reihenfolge: RGB Align,
  Color Mixing, RGB Balance, Histogram, Gamma, Contrast/Brightness. **Before** zeigt das Ausgangsbild ohne sie.
- **Reset** steht als Textlink in der Titelzeile, links vom Kreuz, und setzt die Werte der Karte auf den neutralen
  Zustand: das Bild bleibt unverändert. Weitere Aktionen (Auto) stehen ebenfalls als Textlinks dort.
- Bei einem Graustufenbild sind RGB Align und RGB Balance gesperrt (Color Mixing nicht: dort sind die drei Eingangskanäle gleich, jede
  Ausgabe bekommt ihre eigene Summe, das Bild lässt sich also einfärben); der Tooltip sagt „Needs a color image“.
- Zahlenfeld und Regler einer Zeile sind gekoppelt: das eine setzt das andere. Werte außerhalb des Bereichs werden auf
  den Bereich gesetzt.

| Karte | Aufbau von oben nach unten | Standard · Bereich |
|---|---|---|
| Histogram | Graph, 212 × 84 px, Fläche `--field`, Umriss `--line`. Luminanz als gefüllte Fläche in `--line-strong`, darüber Red, Green und Blue als dünne Linien in `--ch-r` `--ch-g` `--ch-b` (Bilddaten, keine Oberflächenfarben). Waagerecht 0 … 255, senkrecht logarithmisch, weil das Bild meist fast schwarz ist. Unter der Achse zwei Dreiecke für Black und White, ziehbar. Darunter Segmente **Input · Result**, dann die Felder **Black point** und **White point**, darunter **Auto** mit dem Feld **Clip (%)** | Black 0 · 0 … 254, White 255 · 1 … 255, Black bleibt unter White; Clip 0.1 · 0 … 49; Segment Input |
| Gamma | Regler mit „darker“ links und „brighter“ rechts (`--fs-s`, `--muted`) über der Spur, darunter das Feld **Gamma** rechts in der Zeile | 1.00 · 0.10 … 5.00; Regler in Schritten von 0.01 |
| RGB Align | Spaltenköpfe **X (px)** und **Y (px)** (`--fs-s`, `--muted`), drei Zeilen **Red**, **Green**, **Blue** mit je zwei Feldern, darunter die Zeile **Max shift (px)** mit Feld, Hinweis „Auto moves Red and Blue onto Green“ (`--fs-s`, `--muted`) | Verschiebung 0.00 px · −20.00 … 20.00, Pfeiltasten ±0.1; positives X nach rechts, positives Y nach unten; Max shift 5 · 1 … 20 |
| Color Mixing | Zeile **Preset** (Beschriftung links, Menü-Schaltfläche **Choose** rechts: Neutral · Swap Red and Blue · Luminance Gray · Red to All Channels). Darunter drei Gruppen **Red output**, **Green output**, **Blue output** (Gruppenkopf `--fs-s`, `--muted`), jede mit drei Zeilen **Red**, **Green**, **Blue** (Eingangskanal): Beschriftung links (40 px), Regler, Feld (36 px) mit „%“ dahinter, wie bei RGB Balance. Zuletzt das Häkchen **Preserve brightness**. In der Titelzeile **Reset** (gesperrt, solange die Matrix neutral ist) | Diagonale 100 %, sonst 0 % · je −200 … 200; Preserve brightness aus |
| RGB Balance | Drei Zeilen **Red**, **Green**, **Blue**: Beschriftung links, Regler, Feld rechts (56 px) mit „%“ dahinter. Die Regler bleiben in der Akzentfarbe, die Kanäle erkennt man an der Beschriftung. In der Titelzeile **Auto** und **Reset** (beide bei Graustufen gesperrt) | 100 % · 0 … 200 |
| Denoise/Deringing | Drei Zeilen aus Beschriftung links, Feld rechts (40 px) und Regler darunter: **Denoise (%)**, **Deringing (%)**, **Radius (px)**; darunter ein Hinweis (`--fs-s`, `--muted`) | Denoise 0 · 0 … 100, Deringing 0 · 0 … 100, Radius 4 · 1 … 10; Reset setzt alles auf 0 und 4 |
| Masking | Häkchen **Use mask**, zwei Zeilen wie oben: **Threshold**, **Feather (px)**, darunter in einer Zeile die Häkchen **Invert** und **Show mask** | aus · Threshold 20 · 0 … 255, Feather 4 · 0 … 50; Invert aus, Show mask aus |

- **Histogram**: *Input* zeigt das Bild vor dem Stretch, das ist das Bild, auf dem Black und White sitzen; *Result* zeigt
  das Ergebnis nach allen Schritten. **Auto** setzt Black und White so, dass vom dunkelsten und vom hellsten Ende je Clip %
  der Pixel abgeschnitten werden (gemessen an der Luminanz). Black und White wirken gleich auf alle Kanäle, die Farbe
  bleibt also erhalten.
- **RGB Balance**: **Auto** trägt Gains ein, die Rot und Blau im Mittel auf den Pegel von Grün bringen (Grün bleibt 100 %), gemessen nur
  über den hellen Teil des Bildes (Verfahren und Begründung in `docs/wavelets.md`, Abschnitt „RGB Balance, Auto“). Gemessen wird das Bild vor der
  Balance (nach Deringing/Denoise/Maske, RGB Align und Color Mixing), die Werte der Karte ändern das Ergebnis also nicht; die Felder bekommen ganze Prozent.
  Danach lässt sich von Hand nachstellen. Die Werte stehen in `wavelet.tone.red/green/blue` der Projektdatei; beim Öffnen werden
  Balance, Histogram, Gamma, Contrast und Brightness auf die Bereiche ihrer Regler zurückgesetzt.
- **Gamma**: über 1.00 wird das Bild in den Mitteltönen heller, darunter dunkler; Schwarz und Weiß bleiben.
- **Color Mixing**: jede Ausgabe ist die Summe der drei Eingangskanäle mal ihrem Prozentwert (3 × 3 Matrix, Zeile = Ausgabe).
  Negative Summen werden 0, Summen über Weiß abgeschnitten. **Preserve brightness** skaliert jedes Pixel nach dem Mischen so, dass
  es die Luminanz (0,299 R + 0,587 G + 0,114 B) vor dem Mischen behält; ein Pixel, das zu Schwarz wird, wird grau in dieser Luminanz.
  Die Neutral-Matrix lässt das Bild bitgenau unverändert. Der Kern rechnet es zwischen RGB Align und RGB Balance
  (`crates/core/src/color.rs`, `mix_channels`); die Projektdatei hat dafür `tone.mix` (`matrix`: neun Prozentwerte zeilenweise,
  `preserveBrightness`), optional.
- **RGB Align**: **Auto** sucht in den Kanälen Red und Blue die Verschiebung, mit der ihre Kanten auf die von Green fallen
  (Green ist die Bezugsfarbe), und trägt sie in die Felder ein. Danach lässt sich von Hand nachstellen. Die Verschiebung
  hat Nachkommastellen, das Bild behält seine Größe, am Rand wird der letzte Pixel wiederholt.
- **Denoise/Deringing** und **Masking**: wirken auf das geschärfte Bild und das ungeschärfte Summenbild, von dem
  es kommt, und stehen in der Reihenfolge **vor** allen anderen Karten: Deringing, Denoise, Maske. 0 und „Use mask“ aus lassen das Bild
  unverändert. **Show mask** ersetzt im Bildbereich das Bild durch das Bild mit blau eingefärbter Maske (der Teil, der geschärft wird); es ist nur
  eine Ansicht, wird nicht gespeichert und nicht in Do All oder Save Image gerechnet. *Before* zeigt weiter das Summenbild. Schließt man die Karte
  Masking, ist auch die Maskenansicht weg. Die Werte stehen im Abschnitt `refine` der Projektdatei.
- **Contrast/Brightness** (festes Panel): 100 und 0 lassen das Bild unverändert. Contrast dreht die Tonwerte um Mittelgrau;
  der volle Brightness-Bereich −512 … 512 entspricht dem ganzen Tonumfang. Das Feld Contrast zeigt die Reglerposition
  geteilt durch 2,5 (250 → 100); dieses Verhältnis ist eine Entwurfsentscheidung.
- **Remember / Restore / Difference** (festes Panel): *Remember* merkt sich das Bild, das gerade im Bildbereich steht (mit
  allen Karten und Contrast/Brightness), als *Remembered image*. *Current image* und *Remembered image* in der Auswahl „Show:“ wechseln
  die Anzeige zwischen beiden; *Remembered image* ist gesperrt, bis etwas gemerkt wurde. *Restore* macht das gemerkte Bild
  zum bearbeiteten Bild und setzt alle Karten und Contrast/Brightness zurück, weil sie im Bild schon stecken.
  *Difference* zeigt den Betrag des Unterschieds beider Bilder, vierfach verstärkt, und folgt dem aktuellen Bild;
  die Schaltfläche steht dabei gedrückt. *Restore* und *Difference* sind ohne gemerktes Bild gesperrt, *Difference* auch bei
  verschiedener Bildgröße (Meldung in der Statusleiste).
- Eine Adjustments-Schaltfläche ohne Karte ist gesperrt (gedimmt, nicht klickbar, Tooltip „Not available yet“).

**Color und Sharpen brightness only** sitzen im Schritt Wavelets über den Ebenen. *Color* verarbeitet in Farbe, ohne
das Häkchen als Graustufen. *Sharpen brightness only* ist nur mit *Color* wählbar und schärft nur die Luminanz: Die Wavelets
rechnen auf der Luminanz, Farbton und Sättigung kommen aus dem Summenbild. Beide sind bei Graustufenbildern gesperrt. Beide
Werte (`settings.colour`, `settings.lrgb`) wirken auf die Live-Vorschau und auf Do All (`colourMode` in `app/src/logic/wavelet.ts`,
Rechnung `wavelet::ColourMode` mit `color::with_luminance`, siehe `docs/wavelets.md`). Ohne *Color* ist das Ergebnis Graustufen.

Die Einträge des Menüs Settings stehen unter [Menüs](#menüs) bei den Komponenten. Recent Recordings zeigt die zuletzt geöffneten Dateien
als Einträge, leer den Text „No recent recordings“ in `--muted`.

### Doku

Help in der Werkzeugleiste öffnet die Doku in einem eigenen Fenster (1000 × 720 px, mindestens 640 × 400), zentriert auf
dem Bildschirm und vor dem Arbeitsfenster, aus dem es geöffnet wurde,
nicht in der App selbst. Ein zweiter Klick holt das offene Fenster nach vorn; Escape oder Schließen beendet es. Die
Arbeitsansicht bleibt unberührt und benutzbar. Das Help-Fenster zeigt nur die Doku, ohne Werkzeugleiste, Schrittleiste
und Statusleiste; die Schaltfläche Help bleibt im Arbeitsfenster ungedrückt wie jede Schaltfläche ohne Zustand.

Zwei Spalten: links die Seitenliste (Breite wie das linke Panel, `--side`, `--panel`, Linie rechts), rechts der Text auf
`--bg`, `--measure` breit und waagerecht zentriert, `--s-32` Abstand oben. In einem schmaleren Fenster schrumpft die Spalte samt
Seitenrand (bis `--s-16`) mit; es gibt keinen waagerechten Balken, auch nicht bei 640 px Fensterbreite.

| Teil | Regel |
|---|---|
| Suchfeld | oben in der Seitenliste, wie ein Textfeld (`--field`, Umriss `--line-strong`, Radius `--r`, Höhe `--h-field`) |
| Gruppenüberschrift | `--fs-s`, `--muted`; darunter die Seiten als Zeilen, Höhe `--h-row`, Radius `--r` |
| Aktive Seite | `--accent-soft`, Text `--accent-ink`, kräftig |
| Brotkrumen | `--fs-s`, `--muted`, über der Überschrift |
| Überschrift 1 | `--fs-xl`, kräftig; darunter ein Einleitungsabsatz in `--fs-text` und `--muted` |
| Überschrift 2 | `--fs-l`, kräftig |
| Fließtext | Absätze, Listeneinträge und Tabellenzellen in `--fs-text` (das Token für Lesetext), Zeilenhöhe `--lh-text`, `--text`; Inline-Code in `--font-mono` mit `--fs` |
| Tabelle | Fläche `--panel`, Umriss `--line`, Radius `--r-l`; Kopfzeile `--raised`, Höhe `--h-row`, `--fs-s`, `--muted`; Zeilen durch `--line` getrennt. Noch nicht Vorhandenes in `--off` |
| Hinweis | `--accent-soft`, Streifen links (`--s-2`) in `--accent`, Radius `--r` |
| Schritte | Nummer in einem runden Kreis (`--raised`, Ziffer `--fs-xs`, `--muted`), daneben der Text |
| Blättern | unten links „‹ Vorherige“, rechts „Nächste ›“, beides `--accent-ink` |

Doku-Texte sind Anwenderdoku und auf Englisch wie die Oberfläche; sie nennen, was schon geht, und markieren Fehlendes
als „Not available yet“. Quelle der Seiten ist Markdown im Repo (`app/src/docs/pages/`).

## Zuschneiden

Das Werkzeug **Crop** legt fest, welchen Ausschnitt **Save Image** schreibt (nur Schritte Wavelets und Save, nur das geschärfte Bild).

- **Aufruf:** Schaltfläche **Crop** im Panel Adjustments (Schalter wie die anderen, an solange das Werkzeug offen ist) und **Crop…** im
  Schritt Save, in der Gruppe **Crop** über Save Image (Text „The whole picture is saved.“ / „Only 800 × 600 px is saved.“, dazu der
  Link **Remove Crop**). Beides öffnet dasselbe Werkzeug.
- **Rechteck über dem Bild** (`app/src/components/CropOverlay.vue`, Bildpunkte wie die anderen Marken, Linien in Bildschirmpixeln): Außenseite abgedunkelt
  (`--canvas` 55 %, nach Done 40 %), Rand 1 px `--on-canvas` über 3 px `--canvas` (60 %), Drittel-Raster (0,5 px `--on-canvas` 55 % über 2 px `--canvas` 35 %), kleines
  **Fadenkreuz in der Mitte** (Arme 10 px, höchstens ein Viertel der kürzeren Seite, Rand-Stil), acht quadratische Griffe (8 px, `--on-canvas`, Rand
  `--canvas` 70 %) und die Größe „Breite × Höhe“ auf einer Platte (`--fs-xs`, mono, `--canvas` 60 %, Radius 3, Abstand 10 px von der linken oberen Ecke).
  Die Bildfläche ist in jedem Erscheinungsbild dunkel, `--canvas` und `--on-canvas` bleiben darauf lesbar. Nach **Done** zeigt das Bild nur Außenseite, Rand und
  Größe.
- **Karte „Crop“** (wie die Karten der Adjustments, oben rechts, immer die oberste): Titel, Link **Reset**, Kreuz (= Cancel), Segmentleiste
  **Free · 1:1 · 3:2 · 4:3**, Zeile *Size* mit „W × H px“, ein Hinweis („Drag on the image to draw the part to keep.“ / „Drag the rectangle
  to move it and its handles to resize it. Save Image writes only what is inside.“) und die Knöpfe **Cancel** und **Done** (gefüllt).
- **Bedienung:** Ziehen im Rechteck verschiebt, Ziehen an Kante oder Ecke (Reichweite 7 px, höchstens ein Drittel der kürzeren Seite)
  ändert die Größe, Ziehen außerhalb zeichnet ein neues. Ein festes Format bleibt beim Ziehen erhalten und liegt oder steht, wie das
  Rechteck gerade ist (kein Umschalter); ein anderes Format formt das Rechteck um (gleiche Mitte und Fläche). Mindestgröße 8 × 8 px, nie
  außerhalb des Bildes. Zeiger: Fadenkreuz über dem Bild, Hand im Rechteck, Pfeile an Kanten und Ecken. Zoomen und Scrollen gehen weiter,
  Verschieben des Bildes ist während des Werkzeugs aus.
- **View Compare:** beim Öffnen des Werkzeugs geht die geteilte Ansicht aus (Schaltfläche kommt hoch), solange es offen ist, ist View Compare
  gesperrt (Statuszeile „View Compare: finish or cancel the crop first“); danach schaltet man es wieder ein.
- **Anfang:** das Werkzeug öffnet auf dem angewendeten Rechteck, sonst auf der Mitte (80 % jeder Seite, in der Form des Formats).
  **Reset** setzt das ganze Bild und Format Free; ein Rechteck, das das ganze Bild deckt, ist kein Zuschnitt, dann zeigt das Bild keins und
  der nächste Zug zeichnet ein neues.

## Drehen und Größe

Die Karten **Flip and Rotate** und **Resize Image** (Panel Adjustments) sind Geometrie-Schritte am Ende von Save Image. Sie sind Karten wie die der
Farben (oben rechts, 236 px, Reset als Textlink, Kreuz), gelten nur für das geschärfte Bild (Schritte Wavelets und Save), nie für das Stack-Bild des
Schritts Stack, und wie die Farbwerte nicht für die Quelle der Karten: *Remember*, *Restore* und *Difference* arbeiten auf dem Bild vor dem Drehen.

**Reihenfolge, festgelegt:** Refine (Denoise/Deringing, Masking) → Farb- und Tonwerte → **Flip and Rotate** → **Crop** → **Resize Image**
(`crates/core/src/geometry.rs`, `crates/session/src/export.rs`). Das Bild im Bildbereich zeigt das gedrehte Bild (Schritte Wavelets und Save, auch die
linke Hälfte von View Compare und Before). Das Zuschneiden arbeitet auf genau diesem Bild: sein Rechteck liegt in den Pixeln des gedrehten Bildes,
also ist es das, was man sieht. Resize Image kommt zuletzt und skaliert, was nach dem Zuschnitt übrig ist; der Bildbereich zeigt es nicht (er bliebe
beim Zoomen auf „Fit“ ohnehin gleich groß), die Karte und die Gruppe Size im Schritt Save nennen die Größe der Datei. Wer erst zuschneidet und dann dreht,
bekäme ein Rechteck, das auf einem Bild liegt, das der Nutzer nicht sieht. Ändert man Spiegelung, Winkel oder Crop to fit, **nachdem** das Zuschneiden
mit Done bestätigt war, wird das Rechteck entfernt (Statuszeile „Crop removed: the picture was flipped or turned“); solange das Werkzeug offen ist,
sind die Bedienelemente der Karte gesperrt („Finish or cancel the crop first“). Die Interpolation ändert keine Größe und lässt den Zuschnitt stehen.
Die Marken des Stacks (Alignpoints, Preview-Bereich) liegen in den Pixeln des Stacks und werden auf einem gedrehten Bild nicht gezeichnet.

**Flip and Rotate** (von oben nach unten): Beschriftung *Flip* mit der Segmentleiste **Horizontal · Vertical** (Schalter, an solange gespiegelt),
Beschriftung *Rotate* mit **Left 90° · Right 90° · 180°**, Zeile **Angle (°)** mit Dezimalfeld (1 Stelle, Schritt 0,1) über einem Regler, Zeile
**Interpolation** mit den Segmenten **Bilinear · Bicubic**, das Häkchen **Crop to fit**, die Zeile *Picture* mit „W × H px“ (Größe nach dem Drehen).
Standard: nichts gespiegelt, 0°, Bicubic, Crop to fit aus · Winkel −180 … 180 in Zehnteln, positiv = im Uhrzeigersinn.

- Die Rechnung im Kern spiegelt zuerst im Rahmen des Bildes und dreht dann im Uhrzeigersinn. Die Schaltflächen wirken aber auf das Bild auf dem
  Bildschirm: ein Spiegeln kehrt das Vorzeichen des Winkels um (`flipHorizontally` in `app/src/logic/geometry.ts`), sonst würde ein gedrehtes Bild an der falschen
  Achse gespiegelt. **Left 90°**, **Right 90°** und **180°** addieren −90, 90 und 180 zum Winkel (Bereich −180 … 180, 180 bleibt 180).
- Vielfache von 90° (und Spiegeln) versetzen nur Pixel, nichts wird gerechnet; 0° und kein Spiegeln lassen das Bild bitgenau stehen. Jeder andere
  Winkel zerlegt sich in ganze Vierteldrehungen und einen Rest von höchstens 45°, der mit Bilinear oder Bicubic (Catmull-Rom) gerechnet wird.
- Der Raum eines frei gedrehten Bildes wächst auf das umschließende Rechteck (Hintergrund schwarz); seine Seiten behalten die Parität der Quelle, damit
  die Mitte des Bildes auf der Mitte eines Pixels bleibt. **Crop to fit** nimmt statt dessen das größte Rechteck in der Form des (viertelgedrehten)
  Bildes, das ganz im gedrehten Bild liegt.
- Das gedrehte Bild für den Bildbereich kommt aus dem Kern (`Session::orient_preview`, 8-Bit-RGBA); gerechnet wird in voller Größe, ein verkleinertes
  Vorschaubild gäbe dem Zuschneiden falsche Koordinaten. Eine Anfrage läuft zugleich, der neueste Wert gewinnt; das vorige gedrehte Bild bleibt stehen,
  bis das neue da ist.

**Resize Image** (von oben nach unten): Segmente **Percent · Pixels**, bei Percent die Zeile **Size (%)** mit Feld (44 px) über einem Regler, bei Pixels
die Zeilen **Width (px)** und **Height (px)** mit Feld (52 px) und das Häkchen **Lock aspect ratio**, die Zeile **Method** (Menü: Lanczos3 · Bicubic · Bilinear ·
Nearest Neighbor), die Zeile *Result* mit „W × H px“ und ein Hinweis, dass skaliert wird, wenn gespeichert wird.
Standard: Percent, 100% (keine Änderung), Lock an, Lanczos3 · Prozent 10 … 400, Seiten 1 … 16384 Pixel.

- Mit Lock bestimmt die zuletzt getippte Seite die andere (der Kern bekommt nur diese Seite und rechnet die andere nach der Form, gerundet, mindestens 1);
  ohne Lock sind beide Seiten fest, das Ausschalten hält die Größen fest, die die Felder gerade zeigen. Die Felder zeigen immer die Größe, die herauskommt.
- Die Ausgangsgröße ist der Zuschnitt (der, den man gerade zieht, sonst der angewendete) oder das ganze gedrehte Bild. Ein Wert, der die Größe nicht
  ändert (100%, oder Pixel gleich der Größe), wird nicht an den Kern gegeben.
- Skaliert wird getrennt in beide Richtungen; beim Verkleinern wird der Kern der Methode um den Faktor gestreckt, damit kein Pixel ausgelassen wird.
  Bicubic und Lanczos3 können überschwingen, das Ergebnis wird auf 0 … 1 geklemmt; ein konstantes Bild bleibt konstant, gleiche Größe lässt das Bild bitgenau.

**Dauer:** die Werte beider Karten sind Einstellungen wie die Farbwerte: sie bleiben bei einem neuen Stack und einer anderen Aufnahme (anders als der
Zuschnitt, der auf einem bestimmten Bild liegt) und stehen als Abschnitt `geometry` in der Projektdatei.

## Derotation

**De-rotate images** (Advanced im Schritt Stack) dreht jeden Frame vor dem Stacken auf die Mitte der
Aufnahme zurück (`docs/stacking.md`, „Derotation“). Tooltip des Häkchens: „Turns every frame back to the middle of the
recording by the rotation of the planet, so that details at the edge of the disk stay sharp. Needs the date and time of the recording.“ Eingeschaltet
erscheinen darunter, **18 px eingerückt**, in dieser Reihenfolge (Abstand `--s-6`):

1. Beschriftung **Planet** (`--fs-s`, `--muted`) und die Segmentleiste **Jupiter · Saturn · Mars** (Segmente wie Limit Setup; das gewählte `--accent-soft`).
   Beim Öffnen einer Aufnahme steht der Planet vor, den der Dateiname nennt („jup“, „sat“, „mar“, jede Schreibweise); das Häkchen schaltet der Vorschlag nie ein.
2. **Start time** (Beschriftung links, rechts ein Eingabefeld für Datum und Uhrzeit im Feldstil, in der Zeitzone dieses Rechners, Minuten genau) **nur wenn die
   Datei keine Zeit je Frame hat** (SER mit Zeitstempeln: das Feld entfällt, darunter steht „The file has a time for every frame.“). Darunter (`--fs-s`, `--muted`)
   dieselbe Zeit in UTC („2026-11-12 08:38 UTC“), bei einem Vorschlag aus dem Dateidatum dazu „ · taken from the file date, check it“; ohne Zeit steht dort
   „Enter the time of the first frame“. Intern ist es der UTC-Zeitpunkt (Sekunden seit 1970).
3. **Camera angle (°)**: Dezimalfeld mit Pfeilen, −360 … 360, eine Nachkommastelle, Standard 0 (Norden oben, Osten links); positiv gegen den Uhrzeigersinn
   auf dem Bildschirm. Tooltip nennt das.
4. Häkchen **Mirrored image** (Spiegelbild, Osten rechts bei Norden oben, etwa bei einem einzelnen Spiegel im Strahlengang). Nötig, weil ein Spiegelbild
   sonst in die falsche Richtung gedreht würde.
5. Zeile **„Span 3 min 12 s · rotation 5.8°“** (`--fs-s`, `--text`): Zeit vom ersten bis zum letzten der behaltenen Frames (`45 s`, `3 min 12 s`, `1 h 05 min`) und
   wie weit sich der Planet in ihr dreht. Dreht er sich um **weniger als 1°**, steht darunter (`--muted`) **„Too short to matter“**. Fehlt etwas (keine
   Startzeit, kein Planet im Bezugsframe, keine Bildrate), steht stattdessen der Satz des Kerns in `--accent-ink`.

Die Zahlen kommen aus dem Kern (`Session::derotation_info`), sobald Best Frames gelaufen ist und das Häkchen an ist; sie werden nach jeder Änderung der
Einstellungen (Planet, Camera angle, Mirrored image, Start time) und der Frame-Auswahl neu gebildet, 120 ms verzögert, damit Tippen nicht je Taste misst.

**Overlay** im Schritt Stack (vor und nach dem Stacken), solange das Häkchen an ist: die gemessene Scheibe als Ellipse in `--accent` (1,5 px), für Saturn
zusätzlich die Außenkante des Rings gestrichelt (1 px, 70 % Deckkraft), und ein kurzer Strich mit **N** über dem Nordpol des Planeten. Es liegt in Bildpixeln und
zoomt mit. Die Scheibe ist im Bezugsframe gemessen; sobald die Zahlen da sind, zeigt der Schritt Stack deshalb dieses Frame, nicht das zuletzt betrachtete.

**Projektdatei:** optionaler Abschnitt `derotation` (`enabled`, `planet`, `cameraAngle`, `mirrored`, `startTimeUtc` in Sekunden seit 1970 UTC); fehlt er oder ein
Schlüssel, bleiben die Werte. Der Abschnitt `stack` trägt die Werte der Derotation nicht.

## Texte und Schreibweise

Die Oberfläche soll für Einsteiger verständlich sein. Die Namen und Standardwerte je Element stehen in `docs/ui.md`, die Tooltips und gesperrten
Elemente im Frontend (`app/src`). Dieses Dokument nennt die Regeln:

- **Schreibweise nach HIG.** *Title Case* für Schaltflächen, Menüeinträge und Gruppen- oder Kartenüberschriften („Set Alignpoints“,
  „Save Project…“, „Alignpoints Used for Stacking“); *Sentence case* für Feldbeschriftungen, Häkchen, Radios, Hinweise und Tooltips
  („Min. distance between points (px)“, „Use nearest points“).
- **„…“ nur an Aktionen, die einen Dialog öffnen** (Select Recording…, Open Project…, Save Image-Dateityp „TIFF 16-bit (.tif)…“,
  Load Scheme…). Das Zeichnen einer Region (Draw Region) ist kein Dialog und trägt kein „…“.
- **Einheiten am Feld:** „(px)“, „(%)“, „(fps)“ in der Beschriftung oder dahinter; Maße mit „×“ („1024×680“, bei Feldern mit
  Leerzeichen „512 × 512 px“), Prozent ohne Leerzeichen („72%“, nicht „72 %“).
- **Statustexte:** Großbuchstabe am Anfang, kein Punkt am Ende, ein kurzer Satz („Alignment finished“); Fehler als „‹Schritt› failed:
  ‹Grund›“.
- **Ohne Wirkung = gesperrt:** ein Schalter, ein Feld oder ein Knopf, der nichts tut, ist gedimmt (`--o-disabled`, wie alle gesperrten Elemente),
  nicht klickbar, sein Tooltip beginnt mit „Not available yet“; bei Optionen im Panel steht der Text zusätzlich rechts in der Zeile.
  Ein Knopf darf nicht klickbar sein, nur um „not available yet“ in der Statusleiste zu melden.
- **Eigene Namen, eigene Begriffe:** Texte, die Nutzer sehen (Oberfläche, Tooltips, Dateidialoge, Statusmeldungen, Datei- und
  Projektköpfe, Hilfeseiten, About), beschreiben Siderea Planets in dessen eigenen Begriffen und erwähnen kein anderes Programm.
  Tooltips tragen keinen Zusatz mit einem fremden Begriff.
- **US-Englisch** überall (Color, Center, gray) — das ist die Quellsprache der Oberfläche; andere Sprachen siehe [Sprachen](#sprachen).
- **Tooltips auf Fachbegriffen:** Schritte, Aktionsknöpfe und Felder mit Fachwort (Alignpoints, Threshold, Best Frames, Wavelets, Layer,
  Denoise, Do All, Correct geometry, …) erklären sich in einem Satz; Etabliertes bleibt im Namen, die Erklärung kommt in den Tooltip.
  Die Texte stehen im Frontend (`app/src/components`).
- **Hilfeseiten** (`app/src/docs/pages/`) nutzen dieselben Namen und haben die Seite *Glossary* für die Fachwörter.

## Sprachen

Die Oberfläche gibt es auf Englisch (Quelle), Deutsch, Französisch, Italienisch und Spanisch (PLANETS-28). Kein sichtbarer Text steht im Code:

- **Sprachdateien:** `app/src/locales/<sprache>/<bereich>.json`, ein flaches Objekt je Bereich (`stack.json`, `toolbar.json`, …), jeder Schlüssel
  beginnt mit dem Dateinamen (`stack.derotate.planet`). Englisch ist die Quelle und gibt `MessageKey` den Typ (`locales/en.ts`); ein Schlüssel,
  den es nicht gibt, bricht den Build. Platzhalter heißen `{name}`; eine Mehrzahl ist ein Objekt `{ "one": …, "other": … }` mit dem
  Parameter `count` (Kategorien nach `Intl.PluralRules`).
- **Zugriff:** `t(key, params)` aus `app/src/i18n/index.ts` (eigener, kleiner Layer, kein vue-i18n: getippte Schlüssel, kein Message-Compiler,
  gleiche Nutzung in `.vue` und `.ts`). `t()` liest das reaktive `language`, die Oberfläche folgt einem Wechsel ohne Neustart. Nie auf Modulebene
  aufrufen, nur zur Laufzeit. Fehlt ein Eintrag in einer Sprache, gilt der englische; fehlt er überall, steht der Schlüssel da.
- **Sprachwahl:** erster Start = erste unterstützte Sprache von `navigator.languages`, sonst Englisch. Die Wahl (Einstellungen > Language, Toolbar-Menü
  bei Windows und Linux, Einstellungsfenster am Mac) steht in `localStorage` (`sp-language`), jede Sprache heißt in der Oberfläche in ihrem
  eigenen Namen (English, Deutsch, Français, Italiano, Español). Die Fenster (Arbeits-, Hilfe-, Einstellungsfenster) sind eigene Webviews; das Fenster,
  in dem gewählt wird, sendet das Ereignis `language-changed` (`i18n/native.ts`), die anderen übernehmen die Sprache und setzen ihren Fenstertitel neu.
- **Rust:** der Hauptprozess liest dieselben JSON-Dateien zur Bauzeit (`include_str!` in `app/src-tauri/src/lang.rs`: `menu.json`, `shell.json`
  und die Schrittnamen `steps.label.<id>` aus `steps.json`), es gibt keine zweite Tabelle. Das Arbeitsfenster meldet die Sprache mit dem Befehl
  `set_language`; die Menüleiste (Mac) wird neu aufgebaut, auch die vordefinierten Einträge (Ablage, Bearbeiten, Dienste, …) bekommen ihren Text
  aus der Datei, und die Titel der Dateidialoge folgen. Die Sprache liegt zusätzlich in der Datei `language` im Konfigurationsordner der App, damit
  die Menüleiste beim nächsten Start sofort in der richtigen Sprache steht. Texte aus dem Rechenkern (Fehlerdetails von Dateien) bleiben Englisch
  und stehen hinter einer übersetzten Einleitung.
- **Zahlen, Größen, Datum:** über `Intl` (`app/src/i18n/format.ts`: `decimalText`, `looseDecimalText`, `wholeText`, `dateText`); Deutsch hat das
  Dezimalkomma. Zahlenfelder zeigen es so und nehmen beim Tippen Punkt und Komma. SVG-Pfade, CSS-Werte und Dateiformate bleiben bei `toFixed`.
- **Fachbegriffe:** Alignpoints, Stack, Wavelets, Align, Frame, Darkframe, Flatfield und die Namen der Regler bleiben in allen Sprachen
  erkennbar englisch; allgemeine Wörter (Open, Save, Cancel, Settings, …) werden übersetzt. Das Glossar nennt beide Formen.
- **Hilfeseiten:** `app/src/docs/pages/<sprache>/<seite>.md`. Englisch bestimmt, welche Seiten es gibt; fehlt eine Seite in einer Sprache,
  zeigt die Hilfe die englische. In den Seiten stehen die Namen der Bedienelemente so, wie die Sprachdatei sie schreibt.
  Die Projektseite (`site/`) bleibt vorerst englisch (Entscheidung PLANETS-28), sie rendert `pages/en/`.
- **Maschinenübersetzt:** Französisch, Italienisch und Spanisch (`i18n/translation.ts`); der About-Dialog sagt es in diesen Sprachen,
  Korrekturen laufen über GitHub (CONTRIBUTING.md, Abschnitt „Translations“). Deutsch schreibt und prüft der Maintainer.
- **Platz:** die Beschriftungen in schmalen Elementen (Schrittpanel 320 px, Werkzeugleiste, Schrittleiste, Statusleiste) müssen in Deutsch
  und Französisch noch passen; dort steht die kürzere Fassung, lange Erklärungen gehören in den Tooltip.
- **Tests:** `app/src/i18n/locales.test.ts` prüft, dass alle Sprachen dieselben Dateien, Schlüssel, Platzhalter und Mehrzahl-Formen haben
  und keinen gesperrten Namen enthalten; `app/src/docs/languages.test.ts` prüft die Hilfeseiten in allen Sprachen; in Rust prüft
  `lang.rs`, dass die Tabellen der Menüleiste vollständig sind.

## App-Icon

Das Icon gehört zur Familie mit Siderea (gleicher Hintergrund, gleiche drei gestapelten Rahmen mit Orange-Kontur) und zeigt
das Thema des Programms: ein Planet im vorderen Rahmen, **links unscharf, rechts scharf mit Bändern**, dazwischen eine dünne helle
Trennlinie, dahinter ein oranger Schein. Alle Plattformen tragen dasselbe Bild.

| Ebene (`docs/design/icon/AppIcon.icon/Assets`) | Inhalt |
|---|---|
| `frame-back.svg`, `frame-middle.svg` | hinterer und mittlerer Rahmen |
| `frame-front.svg` | vorderer Rahmen mit vier blassen Sternen |
| `planet-glow.svg` | oranger Schein hinter dem Planeten |
| `planet-blur.png` | der unscharfe Planet. Icon Composer ignoriert SVG-Filter, deshalb wird die Unschärfe aus `src/planet-blur.svg` in ein PNG gerechnet |
| `planet-sharp.svg` | rechte Planetenhälfte mit Bändern und die Trennlinie |

Alle SVG-Ebenen liegen auf dem 824-Einheiten-Raster des Mac-Icons (`transform="scale(1.242718) translate(-100 -100)"`).
`AppIconDev.icon` ist dieselbe Ebenenfolge mit einem orangen **DEV-Abzeichen**; die Tauri-App benutzt es nicht, es bleibt als Vorlage.

**Neu erzeugen** nach einer Änderung an den Ebenen: `scripts/make-icons.sh`. Es rechnet das PNG der Unschärfe, gleicht
`AppIconDev.icon` an, setzt `AppIcon-1024.png` zusammen (Quadrat mit abgerundeten Ecken, 40 px Rand) und schreibt über
`pnpm tauri icon` den Windows-Satz nach `app/src-tauri/icons/`. Die Größen 16, 24 und 32 px der `icon.ico` (und `32x32.png`)
kommen aus der vereinfachten `src/AppIcon-small.svg`: nur der vordere Rahmen, dicker Rand, größerer Planet, kräftigere Trennlinie.

## Projektseite

Die Projektseite (`site/`, gebaut mit `node site/build.ts`, veröffentlicht über GitHub Pages) ist eine Webseite und kein App-Fenster. Sie nutzt
dieselben Tokens wie die App: `site/assets/style.css` bindet `docs/design/tokens.css` ein (beim Bauen kopiert) und setzt nur Maße für das
Lesen im Browser dazu; der Rhythmus der Abschnitte kommt aus ihrem eigenen `--section`. Farben, Radien und Schrift kommen aus den Tokens, keine festen Werte.
Marken und Beschriftungen haben keinen Vollradius mehr: die Tags „Before“ und „After“ sind Platten mit `--r-l`, das Abzeichen „Recommended for your system“ hat `--r`.
Runde Marken als Kreis (`50%`: Griff des Vorher/Nachher-Reglers, Nummern der Schritte) bleiben, Code steht in `--font-mono`, der Fokusring wie in der App
(`--focus-w` in `--accent`, Abstand `--focus-offset`).

- **Schrift:** Fließtext 18 px, nichts unter 16 px (auch Hinweise, Beschriftungen, Navigation und Schaltflächen nicht). Dunkel, Hell und Rotlicht
  wie die App, mit Umschalter in der Kopfzeile.
- **Texte:** englisch, US-Schreibweise („disk“, „center“, „notarized“). Schaltflächen schreiben nur das erste Wort groß („Download the installer“).
- **Aufbau:** Startseite (Held mit Download, Vorher/Nachher-Regler, die sieben Schritte, Funktionen, Screenshots, Downloads) und die Doku
  (Seitenliste links, Text rechts, Blättern unten) mit denselben Teilen wie die Doku in der App (Tabelle oben, „Doku“): Gruppenüberschrift
  `--muted` ohne Großschreibung, aktive Seite `--accent-soft` mit `--accent-ink`, Hinweis mit `--r`, Blättern als „‹ Previous“ und „Next ›“ in
  `--accent-ink`. Der Index der Doku zeigt jede Gruppe als Karte.
- **Vorher/Nachher-Regler:** zwei Bilder übereinander, das Nachher-Bild ist nur rechts vom Griff zu sehen; Beschriftungen „Before“ und „After“; bedienbar mit Maus, Touch und Tastatur. Ohne JavaScript stehen beide Bilder untereinander.
- **Download-Karten:** eine Karte je System (macOS, Windows, Linux). Die Karte des erkannten Systems trägt die Marke „Recommended for your
  system“ und einen Rahmen in `--accent`. Die Hauptschaltfläche ist gefüllt (`--accent`, Text `--on-accent`, kräftig): „Download the .dmg“,
  „Download the installer“, „Download the AppImage“. Weitere Pakete derselben Karte sind Zweitschaltflächen (`--raised`, nicht gefüllt): die
  portable ZIP unter Windows („Download the portable ZIP“, mit Hinweis auf die WebView2-Laufzeit) und das .deb unter Linux. Die Links kommen aus
  dem neuesten Release, ohne Treffer führen die Schaltflächen auf die Release-Seite.
- **Bilder:** nur eigene Aufnahmen und eigene Bildschirmfotos der App, keine fremden Bilder (siehe „Eigene Implementierung“ in `CLAUDE.md`). Die Bildschirmfotos
  der Seite zeigen noch die Oberfläche vor der Umstellung auf Carbon und müssen neu aufgenommen werden.

## Noch nicht festgelegt

Für diese Teile gibt es noch keine Vorgabe. Wer sie braucht, baut sie aus den vorhandenen Komponenten und ergänzt
dieses Dokument im selben Commit.

- Zustand vor dem Laden: Schritt Open ist offen, Select Recording… im Fuß des Panels
  gefüllt, alle anderen Pillen gesperrt, keine Frame-Leiste. Der Bildbereich zeigt mittig „Select a recording or drop a video or images here“ in `--on-canvas-muted`.
- Fehlermeldungen: Text mit Präfix „Error:“ im Ergebnisfeld der Statusleiste (Feld 3), in
  `--danger`, immer zusammen mit dem Text; kein Dialog.
- Vier der Adjustments-Schaltflächen (View Zoomed, View Stack Size, Wavelet Filter, Show Line Graph; gesperrt). Vorgabe für die Form: schwebende Karten wie Frame List.
- Stack Graph, Stack List, Align Data und Prefilter (im Menü Show gesperrt). Vorgabe für die Form: schwebende Karten.
- Dateidialoge sind die des Betriebssystems und brauchen kein Design.

## Zustände in der App ansehen (Dev-Build)

Im Dev-Build (`pnpm tauri dev` oder `pnpm exec vite`) springt `app/src/preview.ts` mit URL-Parametern in einen Zustand, mit erzeugten Daten statt einer Aufnahme: `step`, `view`, `theme=light`, `busy`, `show`
(framelist, graph, procarea, alignpoints, nosections), `layers`, `functions`, `update` (notes, nonotes, deb, error: der Update-Dialog mit erfundenen Release-Notes, auch ohne Schritt). Im Release-Build fehlt das Modul.
