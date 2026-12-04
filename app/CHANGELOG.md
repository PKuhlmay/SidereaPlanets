# Changelog — Siderea Planets

## Unreleased

## 1.6.0 — 2026-12-04

### English

- The window has a new look that it shares with the other Siderea apps: warm dark surfaces with an orange accent, semibold buttons and more compact fields; numbers, file names and the status bar stand in a fixed-width font. Group headings in the side panels are bars across the whole panel, dialogs have one width and a larger title, and number fields and sliders look the same on macOS, Windows and Linux. What the controls do is unchanged.
- *Red Light* is a third appearance next to *Dark* and *Light*: red on black, so that your eyes stay adapted to the dark; the image keeps its colors. It is under *Settings ▸ Theme*, on the Mac as a check box in the Settings window.
- A failure is shown in the status bar and in the update dialog in an error color in addition to its text; the button that discards an unsaved result is marked the same way.
- The text of the help is larger.
- The buttons of the update dialog and of the *Frame List* stay inside their box in every language.

### Deutsch

- Das Fenster hat ein neues Aussehen, das es mit den anderen Siderea-Apps teilt: warme dunkle Flächen mit orangem Akzent, halbfette Schaltflächen und kompaktere Felder; Zahlen, Dateinamen und die Statusleiste stehen in einer Schrift mit festen Breiten. Gruppenüberschriften in den Seitenpanels sind Balken über die ganze Breite, Dialoge sind einheitlich breit und haben einen größeren Titel, und Zahlenfelder und Regler sehen auf macOS, Windows und Linux gleich aus. Was die Bedienelemente tun, ist unverändert.
- *Rotlicht* ist ein drittes Erscheinungsbild neben *Dunkel* und *Hell*: Rot auf Schwarz, damit die Augen an die Dunkelheit angepasst bleiben; das Bild behält seine Farben. Es steht unter *Einstellungen ▸ Erscheinungsbild*, auf dem Mac als Häkchen im Einstellungen-Fenster.
- Ein Fehlschlag steht in der Statusleiste und im Update-Dialog zusätzlich zum Text in einer Fehlerfarbe; die Schaltfläche, die ein ungespeichertes Ergebnis verwirft, ist ebenso markiert.
- Der Text der Hilfe ist größer.
- Die Schaltflächen des Update-Dialogs und der *Frame-Liste* bleiben in jeder Sprache in ihrem Kasten.

## 1.5.2 — 2026-12-03

### English

- The frame bar of the steps *Alignpoints*, *Align* and *Best Frames* has a *Play* button next to the arrows that shows the frames one after the other as a film; while it plays it becomes *Pause*. *Duration (s)* sets how long one run over all frames takes and starts at the real length of the recording (AVI: frames divided by frame rate, SER: first to last time stamp, several videos: the lengths added up; still frames: 25 frames per second). A menu next to the slider plays 1×, 2×, 5× or 10× as fast. Play stops at the last frame; slider, arrows, *Go to frame*, another step or another recording stop it, and the Space bar switches Play and Pause while no field or button has the focus. No frame is skipped: if frames cannot be loaded as fast as asked, playing is slower than set.

### Deutsch

- Die Frame-Leiste der Schritte *Alignpoints*, *Align* und *Beste Frames* hat neben den Pfeilen einen *Abspielen*-Button, der die Frames nacheinander wie einen Film zeigt; beim Abspielen wird er zu *Pause*. *Dauer (s)* legt fest, wie lange ein Durchlauf über alle Frames dauert, und beginnt mit der echten Länge der Aufnahme (AVI: Frames geteilt durch Bildrate, SER: erster bis letzter Zeitstempel, mehrere Videos: die zusammengezählten Längen; Einzelbilder: 25 Frames pro Sekunde). Ein Menü neben dem Schieber spielt 1×, 2×, 5× oder 10× so schnell ab. Das Abspielen hält am letzten Frame an; Schieber, Pfeile, *Gehe zu Frame*, ein anderer Schritt oder eine andere Aufnahme halten es an, und die Leertaste schaltet Abspielen und Pause, solange kein Feld und kein Button den Fokus hat. Kein Frame wird übersprungen: Lassen sich die Frames nicht so schnell laden wie verlangt, läuft das Abspielen langsamer als eingestellt.

## 1.5.1 — 2026-12-03

### English

- *Denoise* no longer takes the grain of a dark, noisy sky for the planet when the planet is tiny (below about 0.1 % of the image, for example a small Mars on a large crop). Without a planet that can be told apart, the noise is measured on the whole image.
- The field *Sharpen* now stops where the smoothing kernel stops changing: at 0.5 with the Gaussian filter and at 0.16 with the Default filter. Larger values did nothing before, but still rebuilt the preview. Switching the filter holds the values to the limit of the new one; saved schemes and projects with larger values open cut back to it and look the same.
- *Show Advanced Controls* is kept over a restart and is the same in all windows; before, it was off at every start. Opening the app or a new window does not open the *Advanced* sections again, and ticking the box in one window only sets the box in the others.
- Closing the window that is asking while the app is quitting now cancels the quit.
- The buttons in the toolbar now have an outline, so it is clear which icon and text belong to which button. *New Window* shows its name next to a new icon (a window with a plus); in a narrow window it is the first button to lose its name.

### Deutsch

- *Entrauschen* hält das Korn eines dunklen, verrauschten Himmels nicht mehr für den Planeten, wenn der Planet winzig ist (unter etwa 0,1 % des Bildes, zum Beispiel ein kleiner Mars auf großem Ausschnitt). Ohne einen erkennbaren Planeten wird das Rauschen am ganzen Bild gemessen.
- Das Feld *Schärfen* hält jetzt dort an, wo sich der Glättungskern nicht mehr ändert: bei 0,5 mit dem Gauß-Filter und bei 0,16 mit dem Standard-Filter. Größere Werte bewirkten bisher nichts, bauten aber die Vorschau trotzdem neu. Beim Wechsel des Filters werden die Werte auf die Grenze des neuen gekürzt; gespeicherte Schemata und Projekte mit größeren Werten öffnen sich darauf gekürzt und sehen gleich aus.
- *Erweiterte Optionen zeigen* bleibt über einen Neustart erhalten und ist in allen Fenstern gleich; vorher war es bei jedem Start aus. Das Starten der App oder ein neues Fenster öffnet die *Erweitert*-Bereiche nicht erneut, und das Anhaken in einem Fenster setzt in den anderen nur das Häkchen.
- Schließt man das Fenster, das während des Beendens gerade fragt, bricht das Beenden jetzt ab.
- Die Schaltflächen der Werkzeugleiste haben jetzt einen Umriss, so ist klar, welches Icon und welcher Text zu welcher Schaltfläche gehören. *Neues Fenster* zeigt seinen Namen neben einem neuen Icon (ein Fenster mit Plus); in einem schmalen Fenster verliert es als erste Schaltfläche den Namen.

## 1.5.0 — 2026-12-03

### English

- *Denoise* in the step *Wavelets* now measures the noise on the planet instead of on the whole image. It acts the same on a large and on a small planet and acts clearly stronger than before. The preview and *Do All* use the same noise value, so they agree. Saved schemes and projects with *Denoise* above 0 look different.
- *Sharpen* now sets the width of the smoothing that cuts a layer out of the image, instead of scaling the slider. Raising it catches more noise in the layer, so pulling the slider down removes it, for example *Sharpen* 0.15 or 0.20 on layer 1. Saved schemes and projects with *Sharpen* other than 0.100 look different.
- Layers 2 to 6 now carry little of the finest pixel noise (layer 3 and up almost none), so raising them adds much less noise. Saved schemes and projects with raised layers 2 to 6 look different. Layer 1 and the start values are unchanged.
- The *Denoise* card now measures the noise on the planet and works at several sizes, so it also removes the grainy patches that raising layers 2 and 3 causes, while edges and faint cloud bands stay. A start value of about 40 % is a good choice. Projects with *Denoise* above 0 look different.

### Deutsch

- *Entrauschen* im Schritt *Wavelets* misst das Rauschen jetzt auf dem Planeten statt auf dem ganzen Bild. Es wirkt auf einem großen und auf einem kleinen Planeten gleich und deutlich stärker als vorher. Vorschau und *Alles anwenden* nutzen denselben Rauschwert und stimmen daher überein. Gespeicherte Schemata und Projekte mit *Entrauschen* über 0 sehen anders aus.
- *Schärfen* legt jetzt die Breite der Glättung fest, die einen Layer aus dem Bild herausschneidet, statt den Schieber zu skalieren. Hebt man es an, bleibt mehr Rauschen im Layer hängen, sodass es sich mit dem Schieber herausnehmen lässt, zum Beispiel *Schärfen* 0,15 oder 0,20 auf Layer 1. Gespeicherte Schemata und Projekte mit *Schärfen* ungleich 0,100 sehen anders aus.
- Die Layer 2 bis 6 tragen nur noch wenig vom feinsten Pixelrauschen (ab Layer 3 fast keines), ein Anheben lässt das Rauschen also kaum noch mitwachsen. Gespeicherte Schemata und Projekte mit angehobenen Layern 2 bis 6 sehen anders aus. Layer 1 und die Startwerte bleiben unverändert.
- Die Karte *Entrauschen* misst jetzt das Rauschen auf dem Planeten und arbeitet in mehreren Größen, entfernt also auch die körnigen Flecken, die das Anheben der Layer 2 und 3 verursacht, während Kanten und schwache Wolkenbänder erhalten bleiben. Ein Startwert von etwa 40 % ist eine gute Wahl. Projekte mit *Entrauschen* über 0 sehen anders aus.

## 1.4.0 — 2026-12-02

### English

- On the Mac, the step *Save* has a new group *Siderea* with *Send to Siderea when saving*. When it is on, every *Save Image* also puts a preview of the picture into the iCloud folder of Siderea, and a FITS file goes along in full, so Siderea Viewer shows it on iPhone and iPad in a project named after the recording and ending in “· Planets”. If sending fails, the file is still saved and the status bar says why.
- SER videos recorded with INDI open; before, they were refused as “not a SER file”.
- The number fields no longer spin while nothing is running.

### Deutsch

- Auf dem Mac hat der Schritt *Save* eine neue Gruppe *Siderea* mit *Beim Speichern an Siderea senden*. Ist sie an, legt jedes *Save Image* zusätzlich eine Vorschau des Bildes in den iCloud-Ordner von Siderea, eine FITS-Datei geht vollständig mit, sodass Siderea Viewer das Bild auf iPhone und iPad in einem Projekt zeigt, das nach der Aufnahme benannt ist und auf „· Planets“ endet. Schlägt das Senden fehl, wird die Datei trotzdem gespeichert, und die Statusleiste nennt den Grund.
- Mit INDI aufgenommene SER-Videos lassen sich öffnen; vorher wurden sie als „not a SER file“ abgelehnt.
- Die Zahlenfelder drehen sich nicht mehr, wenn nichts rechnet.

## 1.3.0 — 2026-12-02

### English

- *File › New Project* (Cmd+N, Ctrl+N on Windows and Linux) and a button in the toolbar clear the window for a fresh project. Settings, schemes and the recent list stay; an unsaved stack or sharpened image is asked about first (*Discard and Start New*).
- *File › New Window* (Cmd+Shift+N, Ctrl+Shift+N on Windows and Linux) and a button in the toolbar open another window with its own recording and results. Calculations in one window leave the others alone, all windows share the CPUs chosen in the settings, and the menu bar follows the window in front. A recording opened from the Finder or Explorer goes into the front window if it is empty, otherwise into a new one. Quitting asks in every window that holds unsaved results.
- Single entries can be taken out of *Recent Recordings*: with the × next to an entry or with *Remove from list* in its context menu. The file stays where it is; *Clear Recent* still empties the whole list.
- While a calculation runs, the action buttons of the step panel look locked, and the one that is running shows a spinner.
- The step panel on the left is wider, so the wavelet layers, the scheme buttons and *Do All* fit without being cut off.
- The toolbar fits the smallest window in every language: when space runs short, less used buttons show only their icon; the tooltip still says what they do.

### Deutsch

- *Datei › Neues Projekt* (Cmd+N, unter Windows und Linux Strg+N) und ein Knopf in der Werkzeugleiste leeren das Fenster für ein neues Projekt. Einstellungen, Schemata und die Liste der letzten Aufnahmen bleiben; nach einem ungespeicherten Stack oder geschärften Bild wird vorher gefragt (*Verwerfen und neu beginnen*).
- *Datei › Neues Fenster* (Cmd+Shift+N, unter Windows und Linux Strg+Shift+N) und ein Knopf in der Werkzeugleiste öffnen ein weiteres Fenster mit eigener Aufnahme und eigenen Ergebnissen. Berechnungen in einem Fenster lassen die anderen in Ruhe, alle Fenster teilen sich die in den Einstellungen gewählten CPUs, und die Menüleiste folgt dem vorderen Fenster. Eine Aufnahme aus dem Finder oder Explorer öffnet sich im vorderen Fenster, wenn es leer ist, sonst in einem neuen. Beim Beenden fragt jedes Fenster mit ungespeicherten Ergebnissen nach.
- Einzelne Einträge lassen sich aus *Letzte Aufnahmen* entfernen: mit dem × neben dem Eintrag oder mit *Aus Liste entfernen* im Kontextmenü. Die Datei bleibt, wo sie ist; *Liste leeren* leert weiterhin die ganze Liste.
- Während einer Berechnung sehen die Aktionsknöpfe im Schrittpanel gesperrt aus, und der laufende zeigt einen Ladekreis.
- Das Schrittpanel links ist breiter, sodass Wavelet-Layer, Schema-Knöpfe und *Alles anwenden* nicht mehr abgeschnitten werden.
- Die Werkzeugleiste passt in jeder Sprache ins kleinste Fenster: Wird der Platz knapp, zeigen seltener gebrauchte Knöpfe nur ihr Icon, der Tooltip sagt weiter, was sie tun.

## 1.2.0 — 2026-12-02

### English

- Several SER or AVI videos can be opened together, for example the captures of one night: they play one after the other as one recording and are stacked together. All of them must have the size and color of the first one; videos and still images cannot be mixed.
- *De-rotate images* counts the pauses between the videos: from the time stamps of SER files, otherwise from the dates of the files.
- The window names such a recording after its first video with the number of further ones (*(+2)*), and the step *Open* lists every video under *Files* with its number of frames.
- While a recording opens, the status bar says *Opening …*; large videos on an external drive take a while.

### Deutsch

- Mehrere SER- oder AVI-Videos lassen sich zusammen öffnen, etwa die Aufnahmen einer Nacht: Sie laufen nacheinander als eine Aufnahme und werden zusammen gestackt. Alle brauchen die Größe und Farbe des ersten; Videos und Einzelbilder lassen sich nicht mischen.
- *Bilder derotieren* zählt die Pausen zwischen den Videos: aus den Zeitstempeln von SER-Dateien, sonst aus dem Datum der Dateien.
- Das Fenster benennt eine solche Aufnahme nach ihrem ersten Video mit der Zahl der weiteren (*(+2)*), und der Schritt *Open* listet unter *Dateien* jedes Video mit seiner Zahl an Frames.
- Während sich eine Aufnahme öffnet, steht *Öffne …* in der Statusleiste; große Videos auf einer externen Platte brauchen eine Weile.

## 1.1.1 — 2026-12-02

### English

- Image area: after the system has taken the graphics context away from the canvas and given it back (for example after the computer wakes from sleep or the graphics card is switched), the image is painted again completely instead of staying blank or partly drawn.
- The English texts of the app and of the Help use American spelling throughout (*center*, *disk*, *canceled*, *color*).
- The project website has real example images (Saturn before and after, three screenshots) and a download for the portable ZIP of Windows.

### Deutsch

- Bildbereich: Hat das System der Zeichenfläche den Grafikkontext entzogen und wieder gegeben (etwa nach dem Aufwachen des Rechners oder beim Umschalten der Grafikkarte), wird das Bild wieder vollständig gezeichnet, statt leer oder nur teilweise zu bleiben.
- Die englischen Texte der App und der Hilfe schreiben durchgehend amerikanisch (*center*, *disk*, *canceled*, *color*).
- Die Projektseite zeigt echte Beispielbilder (Saturn vorher und nachher, drei Screenshots) und bietet die portable ZIP-Datei für Windows zum Download an.

## 1.1.0 — 2026-11-29

### English

- The interface comes in **English, Deutsch, Français, Italiano and Español**: windows, menus (also the menu bar of the Mac), tooltips, status messages, dialogs and the documentation in the Help. At the first start the app takes the language of the computer, English if it does not have it; **Settings ▸ Language** changes it at once, without a restart, and the choice is kept. Numbers follow the language (German has the decimal comma; in a number field you can type a point or a comma). French, Italian and Spanish are machine translations, marked as such in *About*; corrections are welcome on GitHub (see CONTRIBUTING.md, *Translations*). The project website stays English for now.
- RGB Align: a shift by a fraction of a pixel now keeps the fine detail of the channel (smooth interpolation instead of a linear one), in the preview and in the saved file.
- RGB Balance: new *Auto* sets red and blue to the level of green on the planet, ignoring the dark sky.
- Opening a project file now keeps RGB Align, RGB Balance, Histogram, Gamma, Contrast and Brightness within the range of their controls.
- Align: **Scan Frames** (under *Advanced*) lets you draw a rectangle around the planet; only inside it is the drift of the frames looked for, so a moon or a bright star outside cannot pull the alignment off. *Keep points inside the scan frame* (step *Alignpoints*) keeps only the alignpoints inside it. Stack uses the same scan frame.
- Align: **Estimate rotation** follows a slow turn of the picture during the recording and finds alignpoints again that the turn had carried out of reach. The angle of every frame is in the Frame List, the range in the status bar after Align. Stack and *Save Aligned Video* turn the frames back as well.
- Opening another recording, closing the window and quitting now ask first when the stack or the sharpened image has not been saved; Cancel keeps it. On the Mac, **Quit Siderea Planets (⌘Q)** is an entry of the app menu that asks too.
- *Recent Recordings* can be emptied: **Clear Recent** in the toolbar menu and under the list in the step *Open*, **Clear Menu** in the Mac menu *Open Recent*.
- Windows and Linux: a double-click on a project file (`.sidereaplanets`) opens it in Siderea Planets, also at startup and, if the app is already running, in the open window.
- Mac: **Settings… (⌘,)** opens a Settings window of its own with *CPUs*, *Preview Area*, *Show Advanced Controls*, *Show CPU and Memory Usage* and *Check for updates automatically*. The Settings menu and the *CPUs* field are no longer in the toolbar on the Mac; Windows and Linux keep them.
- Mac: a double-click (double-tap) on the image switches between *Fit* and 100 %. The two-finger double-tap of the trackpad is not passed on to the app by macOS.
- Mac: the menu **View** has **Previous Frame (⌥⌘←)**, **Next Frame (⌥⌘→)** and **Show Image** with the check marks of the *Show* menu of the image area for the step you are on.
- Mac: **Pause** and **Resume** have a shortcut, **⌘P** (Windows and Linux: **Ctrl+P**).
- Mac: **File ▸ Open Recent** names the folder after each file name.
- Mac: SER and AVI videos, FITS frames and still frames (BMP, JPEG, TIFF, PNG) can be opened with **Open With** in Finder and by dropping them on the Dock icon, like project files. Siderea Planets becomes the default app for SER files only.
- Mac: the keyboard focus is shown as the soft ring of macOS, number fields have chevron arrows, and sliders have a round white knob. Number fields, the progress bar and the result line of the status bar are announced properly by VoiceOver.
- The pointer over the image area is an arrow where there is no image, and over the cards on the image.
- Open: a **darkframe** and a **flatfield** can be loaded under *Calibration* (one image, or a video or a series that is averaged). Every frame is corrected with them before it is aligned and stacked.
- Alignpoints: under *Advanced*, a **reference image** can be loaded. The alignpoints are set on it and all frames are lined up on it.
- Stack: *Stretch histogram after stacking* now works. It spreads the stack from its darkest to its brightest value over the full range.
- Project files now also remember the files of the darkframe, the flatfield and the reference image.
- Stack: the options that did nothing are gone: *Output size*, *Resampling*, *Drizzling*, and under *Create AVI* the options *Codec*, *Compression quality*, *Frame size*, *Use prefilters* and *Method*. The stack always has the size of the frames and the videos are always uncompressed.
- Align: the frame quality ignores sensor noise better, so on a noisy recording the ranking in *Best Frames* follows the sharpness of the frames more closely. The order of the frames can differ slightly from earlier versions.

### Deutsch

- Die Oberfläche gibt es auf **Englisch, Deutsch, Französisch, Italienisch und Spanisch**: Fenster, Menüs (auch die Menüleiste am Mac), Tooltips, Statusmeldungen, Dialoge und die Dokumentation in der Hilfe. Beim ersten Start nimmt die App die Sprache des Computers, sonst Englisch; **Settings ▸ Language** wechselt sofort ohne Neustart, die Wahl bleibt erhalten. Zahlen folgen der Sprache (Deutsch hat das Dezimalkomma; in einem Zahlenfeld darf man Punkt oder Komma tippen). Französisch, Italienisch und Spanisch sind maschinell übersetzt und im *About*-Dialog so gekennzeichnet; Korrekturen sind auf GitHub willkommen (siehe CONTRIBUTING.md, *Translations*). Die Projektseite bleibt vorerst Englisch.
- RGB Align: eine Verschiebung um Bruchteile eines Pixels erhält jetzt das feine Detail des Kanals (glatte statt linearer Interpolation), in der Vorschau und in der gespeicherten Datei.
- RGB Balance: neu *Auto* stellt Rot und Blau auf den Pegel von Grün auf dem Planeten ein, der dunkle Himmel zählt nicht mit.
- Beim Öffnen einer Projektdatei bleiben RGB Align, RGB Balance, Histogram, Gamma, Contrast und Brightness im Bereich ihrer Regler.
- Align: **Scan Frames** (unter *Advanced*) zeichnet ein Rechteck um den Planeten; nur darin wird der Versatz der Frames gesucht, ein Mond oder ein heller Stern außerhalb zieht die Ausrichtung nicht mehr weg. *Keep points inside the scan frame* (Schritt *Alignpoints*) behält nur die Alignpoints darin. Stack nutzt denselben Scan Frame.
- Align: **Estimate rotation** folgt einer langsamen Drehung des Bildes während der Aufnahme und findet Alignpoints wieder, die die Drehung aus der Reichweite getragen hatte. Der Winkel jedes Frames steht in der Frame List, der Bereich in der Statusleiste nach Align. Stack und *Save Aligned Video* drehen die Frames ebenfalls zurück.
- Eine andere Aufnahme öffnen, das Fenster schließen und Beenden fragen jetzt vorher nach, wenn der Stack oder das geschärfte Bild nicht gespeichert ist; Cancel behält es. Auf dem Mac ist **Quit Siderea Planets (⌘Q)** ein Eintrag des App-Menüs, der ebenfalls fragt.
- *Recent Recordings* lässt sich leeren: **Clear Recent** im Menü der Werkzeugleiste und unter der Liste im Schritt *Open*, **Clear Menu** im Mac-Menü *Open Recent*.
- Windows und Linux: ein Doppelklick auf eine Projektdatei (`.sidereaplanets`) öffnet sie in Siderea Planets, auch beim Start und, wenn die App schon läuft, im offenen Fenster.
- Mac: **Settings… (⌘,)** öffnet ein eigenes Einstellungsfenster mit *CPUs*, *Preview Area*, *Show Advanced Controls*, *Show CPU and Memory Usage* und *Check for updates automatically*. Das Menü Settings und das Feld *CPUs* sind auf dem Mac nicht mehr in der Werkzeugleiste; Windows und Linux behalten sie.
- Mac: ein Doppelklick (Doppeltippen) auf das Bild schaltet zwischen *Fit* und 100 % um. Das Doppeltippen mit zwei Fingern auf dem Trackpad gibt macOS nicht an die App weiter.
- Mac: das Menü **View** hat **Previous Frame (⌥⌘←)**, **Next Frame (⌥⌘→)** und **Show Image** mit den Häkchen des Menüs *Show* am Bild für den Schritt, in dem man ist.
- Mac: **Pause** und **Resume** haben ein Kürzel, **⌘P** (Windows und Linux: **Strg+P**).
- Mac: **File ▸ Open Recent** nennt hinter jedem Dateinamen den Ordner.
- Mac: SER- und AVI-Videos, FITS-Frames und Einzelbilder (BMP, JPEG, TIFF, PNG) lassen sich wie Projektdateien mit **Öffnen mit** im Finder und per Ablegen auf dem Dock-Symbol öffnen. Standard-App wird Siderea Planets nur für SER-Dateien.
- Mac: der Tastaturfokus zeigt den weichen Ring von macOS, Zahlenfelder haben Winkelpfeile, und Regler einen runden weißen Griff. VoiceOver meldet Zahlenfelder, den Fortschrittsbalken und die Ergebniszeile der Statusleiste richtig.
- Der Zeiger über dem Bildbereich ist ein Pfeil, wo kein Bild ist, und über den Karten auf dem Bild.
- Open: unter *Calibration* lassen sich ein **Darkframe** und ein **Flatfield** laden (ein Bild, oder ein Video oder eine Serie, die gemittelt wird). Jedes Frame wird damit korrigiert, bevor es ausgerichtet und gestackt wird.
- Alignpoints: unter *Advanced* lässt sich ein **Referenzbild** laden. Die Alignpoints werden auf ihm gesetzt, und alle Frames werden an ihm ausgerichtet.
- Stack: *Stretch histogram after stacking* funktioniert jetzt. Es dehnt das Summenbild von seinem dunkelsten bis zum hellsten Wert über den ganzen Bereich.
- Projektdateien merken sich jetzt auch die Dateien von Darkframe, Flatfield und Referenzbild.
- Stack: die Optionen ohne Wirkung sind entfernt: *Output size*, *Resampling*, *Drizzling* und unter *Create AVI* die Optionen *Codec*, *Compression quality*, *Frame size*, *Use prefilters* und *Method*. Der Stack hat immer die Größe der Frames, und die Videos sind immer unkomprimiert.
- Align: die Frame-Qualität lässt sich weniger vom Sensorrauschen täuschen; bei einer verrauschten Aufnahme folgt die Rangfolge in *Best Frames* der Schärfe der Frames genauer. Die Reihenfolge der Frames kann sich gegenüber früheren Versionen leicht ändern.

## 1.0.1 — 2026-11-29

### English

- Mac: **Run ▸ Go to Step** names the fourth step *Best Frames*, as the step bar does. **Open Recent** is dimmed while a calculation runs.
- Wavelets: the fields *Denoise* and *Sharpen* of a layer take 0 to 100; a value outside is cut back.
- Wavelets: for a grayscale recording the Adjustments buttons *RGB Align* and *RGB Balance* are grayed out.
- At the smallest window size the status bar stays visible and the *CPUs* field is no longer cut off.
- *Settings ▸ Preview Area* is kept between runs.
- Save: after the first save *Save Image* stays available in the step panel.
- The status bar after *Save Averaged Video* and *Save Aligned Video* says *1 frame* instead of *1 frames*, and likewise in the other places that count frames.
- De-rotate images: when the start time is missing, the message says to enter it under *De-rotate images*, in the field *Start time*; the field asks for date and time in full.

### Deutsch

- Mac: **Run ▸ Go to Step** nennt den vierten Schritt *Best Frames*, wie die Schrittleiste. **Open Recent** ist während einer Berechnung ausgegraut.
- Wavelets: die Felder *Denoise* und *Sharpen* einer Ebene nehmen 0 bis 100 an; ein Wert außerhalb wird zurückgeschnitten.
- Wavelets: bei einer Graustufen-Aufnahme sind die Adjustments-Knöpfe *RGB Align* und *RGB Balance* ausgegraut.
- Bei der kleinsten Fenstergröße bleibt die Statusleiste sichtbar, und das Feld *CPUs* wird nicht mehr abgeschnitten.
- *Settings ▸ Preview Area* bleibt zwischen zwei Starts erhalten.
- Save: nach dem ersten Speichern bleibt *Save Image* im Schrittpanel verfügbar.
- Die Statusleiste nach *Save Averaged Video* und *Save Aligned Video* meldet *1 frame* statt *1 frames*, ebenso an den anderen Stellen, die Frames zählen.
- De-rotate images: fehlt die Startzeit, sagt die Meldung, dass sie unter *De-rotate images* im Feld *Start time* einzutragen ist; das Feld verlangt Datum und Uhrzeit vollständig.

## 1.0.0 — 2026-11-28

### English

- Siderea Planets 1.0 is one app for macOS, Windows and Linux. On the Mac it replaces the earlier Mac version 0.1.0; on Linux this is the first version (AppImage and .deb).
- The Mac app is one universal download for Apple silicon and Intel Macs, signed and notarised by Apple. The Windows installer is about 5 MB; where the Microsoft Edge WebView2 runtime is missing, it downloads it during the installation (this needs an internet connection). The Windows installer is not code-signed yet, so Windows SmartScreen may warn on the first start.
- The app has a new internal identifier (de.kuhlmay.siderea.planets). Once after this update the list of recent recordings, the theme and the panels you had opened start over; your recordings, project files and results are not affected.
- Mac: the app has a menu bar (File, Edit, View, Run, Window, Help) and uses Cmd instead of Ctrl for its shortcuts: Cmd+O select a recording, Cmd+S save the image, Cmd+. cancel, Cmd+, settings, Option+Cmd+1 to 7 open a step. The window follows the light or dark appearance of macOS, a double-click on a project file in Finder opens it, and a pinch on the trackpad zooms the image.
- Windows and Linux: Ctrl+O, Ctrl+S, Ctrl+. and Ctrl+, do the same; Ctrl+plus, Ctrl+minus, Ctrl+0 and Ctrl+1 zoom the image; Alt+1 to Alt+7 still open the steps.
- Siderea Planets is now free software under the GPL-3.0-or-later license. About shows the version, the license and a link to the source code; Third-party licenses lists the licenses of all components the program contains.
- Project files now end in .sidereaplanets. To open a project saved with an earlier build, rename its file to this ending.
- In the installed app a right-click no longer opens the web view's browser menu (Reload, Inspect) and the keys that reload the page are switched off: F5, Ctrl+R and Ctrl+Shift+R, on the Mac Cmd+R and Cmd+Shift+R. Text fields keep their menu for Copy and Paste.
- Updates: the app looks for a new version at the start, at most once a day (Settings > Check for updates automatically), and on request with Check for Updates… (Mac: menu Siderea Planets; Windows and Linux: Settings menu). A dialog shows what is new; Install and Restart, Later or Skip This Version. The install waits while a calculation runs. The Linux .deb package does not update itself, the AppImage does.
- Wavelets: the live preview does less work while a slider moves, which should help most on Windows. It now redraws only the preview area instead of the whole image, and for a recording without colour (or with Color off) it sends a quarter of the data.
- Help opens with F1 (Mac: ⇧⌘H). On the Mac ⌘+ and ⌘− zoom the image, also on a German keyboard.
- Windows: the portable version (the ZIP) does not update itself; the update dialog points to the release page instead, like for the Linux .deb package.

### Deutsch

- Siderea Planets 1.0 ist eine App für macOS, Windows und Linux. Am Mac ersetzt sie die frühere Mac-Version 0.1.0; unter Linux ist es die erste Version (AppImage und .deb).
- Die Mac-App ist ein universeller Download für Macs mit Apple-Chip und mit Intel, von Apple signiert und notarisiert. Der Windows-Installer ist etwa 5 MB groß; fehlt die Microsoft-Edge-WebView2-Laufzeit, lädt er sie beim Installieren herunter (dafür braucht es eine Internetverbindung). Der Windows-Installer ist noch nicht signiert, deshalb kann Windows SmartScreen beim ersten Start warnen.
- Die App hat eine neue interne Kennung (de.kuhlmay.siderea.planets). Einmalig nach diesem Update beginnen die Liste der zuletzt geöffneten Aufnahmen, das Thema und die geöffneten Panels von vorn; Aufnahmen, Projektdateien und Ergebnisse sind nicht betroffen.
- Mac: Die App hat eine Menüleiste (Ablage, Bearbeiten, Darstellung, Run, Fenster, Hilfe) und nutzt Cmd statt Ctrl: Cmd+O Aufnahme wählen, Cmd+S Bild speichern, Cmd+. abbrechen, Cmd+, Einstellungen, Option+Cmd+1 bis 7 öffnen einen Schritt. Das Fenster folgt dem hellen oder dunklen Erscheinungsbild von macOS, ein Doppelklick auf eine Projektdatei im Finder öffnet sie, und ein Pinch auf dem Trackpad zoomt das Bild.
- Windows und Linux: Strg+O, Strg+S, Strg+. und Strg+, tun dasselbe; Strg+Plus, Strg+Minus, Strg+0 und Strg+1 zoomen das Bild; Alt+1 bis Alt+7 öffnen weiter die Schritte.
- Siderea Planets ist jetzt freie Software unter der Lizenz GPL-3.0-or-later. About zeigt die Version, die Lizenz und einen Link zum Quellcode; Third-party licenses führt die Lizenzen aller enthaltenen Komponenten auf.
- Projektdateien enden jetzt auf .sidereaplanets. Ein mit einem früheren Stand gespeichertes Projekt öffnet sich, nachdem die Datei auf diese Endung umbenannt wurde.
- In der installierten App öffnet ein Rechtsklick nicht mehr das Browsermenü der Webansicht (Neu laden, Untersuchen), und die Tasten, die die Seite neu laden, sind abgeschaltet: F5, Strg+R und Strg+Umschalt+R, am Mac Cmd+R und Cmd+Umschalt+R. Textfelder behalten ihr Menü für Kopieren und Einfügen.
- Updates: Die App sucht beim Start nach einer neuen Version, höchstens einmal am Tag (Settings > Check for updates automatically), und auf Wunsch mit Check for Updates… (Mac: Menü Siderea Planets; Windows und Linux: Menü Settings). Ein Dialog zeigt, was neu ist; Install and Restart, Later oder Skip This Version. Während einer Berechnung ist das Installieren gesperrt. Das Linux-Paket .deb aktualisiert sich nicht selbst, das AppImage schon.
- Wavelets: Die Live-Vorschau läuft beim Ziehen eines Reglers flüssiger, vor allem unter Windows. Sie zeichnet nur noch den Vorschaubereich statt des ganzen Bildes neu, und bei einer Aufnahme ohne Farbe (oder mit Color aus) schickt sie ein Viertel der Daten.
- Help öffnet sich mit F1 (Mac: ⇧⌘H). Am Mac zoomen ⌘+ und ⌘− das Bild, auch auf einer deutschen Tastatur.
- Windows: Die portable Version (die ZIP-Datei) aktualisiert sich nicht selbst; der Update-Dialog verweist stattdessen auf die Release-Seite, wie beim Linux-Paket .deb.

## 0.1.0 — 2026-11-13

### English

- First version: stacking and sharpening of planetary and lunar recordings in seven steps — Open, Alignpoints, Align, Best Frames, Stack, Wavelets and Save.
- Opens SER and AVI videos and series of TIFF, PNG, BMP, JPEG and FITS images; drop a recording onto the window or pick it under Recent Recordings. The step Open lists format, codec, size, bit depth, frames, color and frame rate.
- Set Alignpoints places the marks automatically; Draw Region limits them to a part of the image. Align can follow the planet by its centre of gravity (Align by center of gravity), however far it jumps between frames.
- Best Frames keeps the sharpest frames by quality, share or count, shows the quality of all frames and takes you to the sharpest one with Go to Best Frame.
- Stack with Correct geometry, Even out frame brightness and De-rotate images for Jupiter, Saturn and Mars; Save Aligned Video… and Save Averaged Video… write AVI videos.
- Wavelets with six layers, a live preview and Do All; Load Scheme… and Save Scheme… read and write wavelet scheme files (.rwv).
- Adjustments: Histogram, Gamma, Color Mixing, RGB Align, RGB Balance, Denoise/Deringing, Masking, View Compare (before and after at a divider), Crop (Free, 1:1, 3:2, 4:3), Flip and Rotate and Resize Image; Remember, Restore and Difference compare two versions.
- Save Image writes TIFF, PNG, JPEG, BMP and FITS; Open Project… and Save Project… keep a session.
- Clear names and a tooltip on every control; controls that do not work yet are dimmed and say "Not available yet".
- Keyboard: left and right arrow keys page through the frames, Alt+1 to Alt+7 open the steps.
- The status bar shows the CPU load and the memory of the app (Settings > Show CPU and Memory Usage) and the version.
- Help with a page for every step and a glossary; dark and light theme; CPU cores to use in the toolbar.
- Installer for the current user or for all users; it installs the Microsoft Edge WebView2 runtime where it is missing.

### Deutsch

- Erste Version: Stacken und Schärfen von Planeten- und Mondaufnahmen in sieben Schritten — Open, Alignpoints, Align, Best Frames, Stack, Wavelets und Save.
- Öffnet SER- und AVI-Videos sowie Bildserien aus TIFF, PNG, BMP, JPEG und FITS; eine Aufnahme aufs Fenster ziehen oder unter Recent Recordings wählen. Der Schritt Open zeigt Format, Codec, Größe, Bittiefe, Frames, Farbe und Bildrate.
- Set Alignpoints setzt die Marken selbst; Draw Region beschränkt sie auf einen Teil des Bildes. Align kann dem Planeten über seinen Helligkeitsschwerpunkt folgen (Align by center of gravity), wie weit er auch springt.
- Best Frames behält die schärfsten Frames nach Qualität, Anteil oder Anzahl, zeigt die Qualität aller Frames und springt mit Go to Best Frame zum schärfsten.
- Stack mit Correct geometry, Even out frame brightness und De-rotate images für Jupiter, Saturn und Mars; Save Aligned Video… und Save Averaged Video… schreiben AVI-Videos.
- Wavelets mit sechs Ebenen, Live-Vorschau und Do All; Load Scheme… und Save Scheme… lesen und schreiben Wavelet-Schemata (.rwv).
- Adjustments: Histogram, Gamma, Color Mixing, RGB Align, RGB Balance, Denoise/Deringing, Masking, View Compare (vorher und nachher an einer Trennlinie), Crop (Free, 1:1, 3:2, 4:3), Flip and Rotate und Resize Image; Remember, Restore und Difference vergleichen zwei Stände.
- Save Image schreibt TIFF, PNG, JPEG, BMP und FITS; Open Project… und Save Project… sichern eine Sitzung.
- Klare Namen und ein Tooltip an jedem Bedienelement; was noch nicht funktioniert, ist gedimmt und sagt „Not available yet“.
- Tastatur: Pfeil links und rechts blättern durch die Frames, Alt+1 bis Alt+7 öffnen die Schritte.
- Die Statusleiste zeigt CPU-Last und Speicher der App (Settings > Show CPU and Memory Usage) und die Version.
- Hilfe mit einer Seite je Schritt und einem Glossar; dunkles und helles Design; CPU cores to use in der Werkzeugleiste.
- Installer für den eigenen Benutzer oder für alle; er installiert die Microsoft-Edge-WebView2-Laufzeit, wo sie fehlt.
