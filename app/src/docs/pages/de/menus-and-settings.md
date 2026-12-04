---
title: Menüs und Einstellungen
group: Das Fenster bedienen
order: 8
---
# Menüs und Einstellungen

Ein Menü schließt sich mit Escape oder einem Klick daneben. Ein Eintrag mit Pfeil öffnet rechts daneben ein Untermenü.

## Letzte Aufnahmen

Die zuletzt geöffneten Aufnahmen, die neueste zuerst (bis zu zehn). Ein Klick öffnet die Datei erneut. In der Menüleiste des Mac (**Datei ▸ Zuletzt geöffnet**) nennt jeder Eintrag nach dem Dateinamen den Ordner, zum Beispiel *JUPITER.SER — /Users/me/Astro/2026-11-27*, weil ein natives Menü keinen Tooltip zeigen kann; ein langer Ordnerpfad wird in der Mitte gekürzt. Im Menü der Werkzeugleiste steht der Ordner im Tooltip. Gibt es noch keine, steht im Menü *Keine letzten Aufnahmen*. Die Liste bleibt über einen Neustart hinweg erhalten. **Liste leeren** am Ende des Menüs (und unter der Liste im Schritt *Öffnen*) leert sie; die Dateien selbst bleiben, wo sie sind, und die geöffnete Aufnahme bleibt offen. Um nur einen Eintrag zu entfernen, klick auf das **×** an seinem Ende oder klick ihn mit der rechten Maustaste an und wähl **Aus Liste entfernen**; die Datei bleibt, wo sie ist, und es wird nichts geöffnet.

## Einstellungen

Unter Windows und Linux hat die Werkzeugleiste ein Menü **Einstellungen** mit den Einträgen unten (**Ctrl+,** öffnet es). Am Mac gibt es dieses Menü nicht: **Siderea Planets ▸ Einstellungen… (⌘,)** öffnet ein eigenes **Einstellungsfenster** mit **CPUs**, **Preview Area**, **Sprache**, **Rotlicht**, **Erweiterte Optionen zeigen**, **CPU- und Speichernutzung zeigen** und **Automatisch nach Updates suchen**; eine Änderung wirkt sofort und bleibt erhalten wie unten beschrieben. Escape schließt das Fenster.

| Eintrag | Auswahl | Standard |
|---|---|---|
| Preview Area | 2048 × 2048 px · 1024 × 1024 px · 512 × 512 px · 256 × 256 px · 128 × 128 px | 512 × 512 px; die gewählte Größe bleibt über einen Neustart hinweg erhalten |
| Erscheinungsbild | Dunkel · Hell · Rotlicht. Am Mac folgt das Fenster macOS, und *Rotlicht* ist eine Checkbox im Einstellungsfenster | Dunkel; die Wahl bleibt über einen Neustart hinweg erhalten |
| Sprache | English · Deutsch · Français · Italiano · Español, jede unter ihrem eigenen Namen; siehe *Sprache* unten | die Sprache des Computers, wenn die App sie hat, sonst Englisch; deine Wahl bleibt über einen Neustart hinweg erhalten |
| Erweiterte Optionen zeigen | Checkbox: öffnet beim Anhaken in jedem Schritt-Panel den Bereich *Erweitert*. Danach kannst du jeden Bereich einzeln zu- und aufklappen; das Abhaken lässt sie, wie sie sind | aus; die Wahl bleibt über einen Neustart hinweg erhalten |
| CPU- und Speichernutzung zeigen | Checkbox: die CPU-Last der App als Anteil aller Kerne und der belegte Arbeitsspeicher, links in der Statusleiste. Gemessen wird einmal pro Sekunde, solange das Fenster sichtbar ist; abgehakt verschwindet das Feld, und es wird nichts gemessen | an |
| Automatisch nach Updates suchen | Checkbox: beim Start der App nach einer neuen Version suchen, höchstens einmal am Tag, siehe [Updates](updates) | an |
| Nach Updates suchen… | (Windows und Linux; am Mac steht es im Menü *Siderea Planets*) sucht sofort nach einer neuen Version | |

**Rotlicht** ist für die Nacht am Teleskop: das ganze Fenster wird rot auf schwarz, damit die Augen an die Dunkelheit angepasst bleiben. Das Bild selbst behält seine Farben, weil du daran Schärfe und Farbe beurteilst; ein heller Planet leuchtet also weiter. Linien in einem Diagramm, die sich sonst nur durch die Farbe unterscheiden, sind in Rotlicht an der Strichelung zu erkennen.

Darunter, unter *Noch nicht verfügbar*, listet das Menü abgeblendete Einträge, die noch kein Schritt nutzt: Automatische Verarbeitung, Farbe/SW automatisch erkennen, Luminanz-Einstellung, FIT/TIFF strecken, Töne abspielen, Rot- und Blaukanal tauschen, Beim Laden eines Einzelbilds warten, Bei Meldungen maximieren, In Unterordner speichern und Bias abziehen. Die Checkboxen, die Dinge auf dem Bild ein- und ausschalten, stehen nicht in einem Menü der Werkzeugleiste, sondern in **Anzeigen ▾** oben rechts am Bild, siehe [Der Bildbereich](image-area). Die **Preview Area** ist der Teil des Bildes, den die Wavelet-Vorschau berechnet, siehe [Schärfen mit Wavelets](wavelet-sharpening).

## Sprache

Das Fenster, seine Menüs, die Statusmeldungen, die Dialoge und diese Dokumentation gibt es auf **English**, **Deutsch**, **Français**, **Italiano** und **Español**. Beim ersten Start nimmt die App die Sprache des Computers, oder Englisch, wenn sie diese Sprache nicht hat. **Einstellungen ▸ Sprache** ändert sie; jede Sprache steht unter ihrem eigenen Namen, sodass du sie auch dann findest, wenn das Fenster in einer Sprache ist, die du nicht liest. Die Änderung gilt sofort, ohne Neustart, im Hauptfenster, im Einstellungsfenster, in dieser Hilfe und am Mac in der Menüleiste, und bleibt für den nächsten Start erhalten.

- Die Hilfe zeigt die Seiten in der gewählten Sprache. Eine Seite, die noch nicht übersetzt ist, erscheint auf Englisch.
- Englisch ist die Ausgangssprache; Deutsch ist von Hand geschrieben. **Französisch, Italienisch und Spanisch sind maschinelle Übersetzungen** und können Fehler enthalten: Der Dialog Über weist darauf hin, wenn eine davon eingestellt ist. Korrekturen sind willkommen, siehe den Abschnitt *Translations* in CONTRIBUTING.md im Quellcode.
- Fachbegriffe der Astrofotografie behalten ihren englischen Namen, wo du ihnen so in anderen Programmen und in Foren begegnest: Alignpoints, Align, Stack, Wavelets, Frames, Darkframe, Flatfield und Derotation; die Schritte heißen deshalb zum Beispiel *Align* und *Stack*, ihre Buttons aber **Ausrichten** und **Stacken**. Das [Glossar](glossary) nennt beide Formen, die englische und die deutsche.
- Zahlen, Größen und Datumsangaben folgen der Sprache: Deutsch schreibt ein Dezimalkomma (*0,50*), Englisch einen Punkt (*0.50*). In einem Zahlenfeld kannst du Punkt oder Komma tippen.
- Texte, die direkt aus dem Rechenkern kommen, etwa das technische Detail eines Dateifehlers, und die Liste der Drittanbieter-Lizenzen bleiben auf Englisch.

## Werkzeugleiste

**Aufnahme auswählen…** öffnet eine Aufnahme, wie der Button im Schritt *Öffnen*; du kannst auch ein Video oder Bilder auf das Fenster ziehen. **Neues Projekt** neben den Menüs leert das Fenster bis zum Anfang (siehe *Datei* unten); es ist gesperrt, solange eine Berechnung läuft und solange keine Aufnahme offen ist. **Neues Fenster** öffnet ein weiteres Fenster mit einem eigenen Projekt (siehe *Mehrere Fenster*); es ist immer verfügbar. **Projekt öffnen…** und **Projekt speichern…** neben den Menüs öffnen und speichern eine Projektdatei (siehe [Speichern und exportieren](save-and-export)). **Projekt öffnen…** ist gesperrt, solange eine Berechnung läuft; **Projekt speichern…** ist außerdem gesperrt, bis eine Aufnahme offen ist. Das Feld **CPUs** (die genutzten CPU-Kerne; am Mac steht es im Einstellungsfenster statt in der Werkzeugleiste) ist die Zahl der Threads, die alle Berechnungen nutzen: Alignpoints setzen, Ausrichten, Stacken, Ausgerichtetes Video speichern und Gemitteltes Video speichern, die Wavelet-Vorschau und Alles anwenden, die Panels für Farbe und Tonwerte und das Speichern eines Bildes. Es startet mit der Zahl der logischen Kerne deines Computers und reicht von 1 bis zu dieser Zahl; ein kleinerer oder größerer Wert wird auf den nächsten gültigen gesetzt. Von Anfang an werden also alle Kerne genutzt; verringere die Zahl, wenn der Computer für andere Arbeit frei bleiben soll. Eine Änderung gilt ab der nächsten Berechnung, eine laufende endet mit der Zahl, mit der sie begonnen hat. Der Wert wird nicht in der Projektdatei gespeichert, weil die Zahl der Kerne zum Computer gehört. **Über** zeigt die Version von Siderea Planets, ihre Lizenz (GPL-3.0-or-later) und einen Link zum Quellcode; **Lizenzen von Drittanbietern** im selben Dialog listet die Lizenzen der Bestandteile, die das Programm enthält. Escape schließt den Dialog.

In einem schmalen Fenster zeigen einige Knöpfe der Werkzeugleiste nur ihr Icon, damit alles hineinpasst; der Tooltip sagt weiterhin, was der Knopf tut, und ein Screenreader liest weiterhin seinen Namen vor. Zuerst verliert das Feld **CPUs** seine Beschriftung, dann **Über**, **Hilfe**, **Projekt speichern…**, **Projekt öffnen…** und **Neues Projekt**, zuletzt **Abbrechen** und **Pause** gemeinsam. **Über** zeigt dann einen Info-Kreis, **Abbrechen** ein Kreuz und **Pause** ein Pause-Symbol (ein Play-Symbol, solange die Berechnung pausiert). In einem breiteren Fenster kehren die Beschriftungen zurück.

## Mehrere Fenster

**Neues Fenster** (**⇧⌘N**, unter Windows und Linux **Strg+Umschalt+N**; in der Werkzeugleiste neben *Neues Projekt* und am Mac im Menü *Datei*) öffnet ein weiteres Fenster im leeren Startzustand. Jedes Fenster ist ein Projekt für sich: Es hat seine eigene Aufnahme, seine eigenen Alignpoints, Ergebnisse, seinen eigenen Fortschritt, **Abbrechen** und **Pause**. So kannst du eine Aufnahme ausrichten, während du eine andere ansiehst, und eine Berechnung in einem Fenster berührt die anderen nicht. Der Titel eines Fensters nennt die Aufnahme oder das Projekt darin, so lassen sich die Fenster unterscheiden; am Mac listet sie das Menü **Fenster** auf.

Alle Fenster laufen auf demselben Computer. Die Zahl der Threads bei **CPUs** gilt für alle; rechnen zwei Fenster gleichzeitig, teilen sie sich die Kerne und jede Berechnung dauert länger. Die Einstellungen, die Liste der *Letzten Aufnahmen*, die Schemata, das Erscheinungsbild und die Sprache sind in allen Fenstern gleich; eine Änderung in einem Fenster ist sofort in den anderen zu sehen.

Am Mac gelten die Menüleiste und die Tastenkürzel für das Fenster, in dem du zuletzt gearbeitet hast. Eine Datei, die von außen geöffnet wird (Doppelklick im Finder, **Öffnen mit**, ein zweiter Start unter Windows und Linux), öffnet sich in diesem Fenster, wenn es noch keine Aufnahme hat, sonst in einem neuen Fenster.

Ein Fenster zu schließen beendet sein Projekt: Aufnahme und Ergebnisse werden verworfen, der Speicher wird frei, und eine Berechnung, die darin noch läuft, wird gestoppt. Hält das Fenster ein ungespeichertes Ergebnis, wirst du vorher gefragt (siehe [Speichern und exportieren](save-and-export)). **Siderea Planets beenden** (**⌘Q**) fragt in jedem Fenster mit einem solchen Ergebnis, eines nach dem anderen, und holt das Fenster jeweils nach vorn; **Abbrechen** in einem davon stoppt das Beenden, ebenso das Schließen des Fensters, das gerade fragt. Unter Windows und Linux gibt es kein Beenden: Das Schließen des letzten Fensters beendet die App.

## Am Mac

Der Mac hat zusätzlich zur Werkzeugleiste eine Menüleiste; jeder Eintrag tut dasselbe wie der gleiche Button im Fenster und ist abgeblendet, wenn der Button gesperrt ist.

- **Siderea Planets ▸ Über Siderea Planets** öffnet denselben Dialog Über wie die Werkzeugleiste (Version, Lizenz, Quellcode). **Nach Updates suchen…** sucht nach einer neuen Version, siehe [Updates](updates). **Einstellungen… (⌘,)** öffnet das Einstellungsfenster (siehe *Einstellungen* oben). **Siderea Planets beenden (⌘Q)** fragt vorher nach, wenn ein Ergebnis nicht gespeichert ist (siehe [Speichern und exportieren](save-and-export)). Das Erscheinungsbild folgt dem von macOS, hell oder dunkel, auch während die App läuft; deshalb gibt es keinen Eintrag *Erscheinungsbild*; *Rotlicht* im Einstellungsfenster schaltet auf Rotlicht und zurück. Die Werkzeugleiste am Mac hat weder das Menü *Einstellungen* noch das Feld *CPUs*; beides steht im Einstellungsfenster.
- **Datei** enthält **Neues Projekt (⌘N)**, das das Fenster auf den Anfang zurücksetzt: Die Aufnahme, die Alignpoints, der Stack und alle anderen Ergebnisse werden geschlossen, und der Schritt *Öffnen* ist wieder zu sehen. Deine Einstellungen, die Schemata und die *Letzten Aufnahmen* bleiben, wie sie sind. Der Eintrag ist abgeblendet, solange eine Berechnung läuft und solange keine Aufnahme offen ist; ist der Stack oder das geschärfte Bild nicht gespeichert, wirst du vorher gefragt (siehe [Speichern und exportieren](save-and-export)). Außerdem enthält das Menü **Neues Fenster (⇧⌘N)** (siehe *Mehrere Fenster*), **Aufnahme auswählen… (⌘O)**, **Zuletzt geöffnet** (die Liste der *Letzten Aufnahmen*, mit dem Ordner jeder Datei; sie ist abgeblendet, solange eine Berechnung läuft, und **Einträge löschen** an ihrem Ende leert sie), **Projekt öffnen…**, **Bild speichern… (⌘S)** und **Projekt speichern…**. **Bild speichern…** schreibt das gestackte oder geschärfte Bild im zuletzt gewählten Dateityp (anfangs *TIFF (16 bit)*), ohne erneut nach dem Typ zu fragen; es ist abgeblendet, bis es einen Stack gibt.
- **Bearbeiten** enthält Widerrufen, Wiederholen, Ausschneiden, Kopieren, Einsetzen und Alles auswählen für die Zahlen- und Textfelder.
- **Darstellung** enthält **Vergrößern (⌘+)**, **Verkleinern (⌘-)**, **In Fenster einpassen (⌘0)** und **Tatsächliche Größe (⌘1)** für das Bild; **Vorheriger Frame (⌥⌘←)** und **Nächster Frame (⌥⌘→)**, die in den Schritten mit Frame-Leiste wirken; **Bildanzeige**, die Häkchen des Menüs **Anzeigen ▾** oben rechts am Bild (siehe [Der Bildbereich](image-area)) für den aktuellen Schritt, damit du sie ohne Maus umschalten kannst; und den Vollbildmodus. *Bildanzeige* zeigt *Nichts anzuzeigen*, solange keine Aufnahme offen ist oder der Schritt *Öffnen* ist.
- **Ausführen** enthält **Abbrechen (⌘.)**, **Pause (⌘P)** (während der Pause heißt es **Fortsetzen**) und **Gehe zu Schritt** mit den sieben Schritten, benannt wie in der Schrittleiste (*Öffnen*, *Alignpoints*, *Align*, *Beste Frames*, *Stack*, *Wavelets*, *Speichern*; ⌥⌘1 bis ⌥⌘7), die einen Schritt öffnen wie ein Klick in der Schrittleiste.
- **Fenster** enthält Im Dock ablegen und Zoomen, danach die offenen Fenster mit ihren Titeln; ein Klick darauf holt das Fenster nach vorn. **Hilfe ▸ Siderea Planets-Hilfe (⇧⌘H)** öffnet diese Dokumentation.

Ein Doppelklick auf eine Projektdatei (`.sidereaplanets`) im Finder oder **Öffnen mit ▸ Siderea Planets** öffnet das Projekt. **Öffnen mit** und das Ablegen auf dem Dock-Symbol (oder auf der App im Finder) funktionieren auch für Aufnahmen: SER- und AVI-Videos, FITS-Bilder und Einzelbilder (BMP, JPEG, TIFF, PNG). Mehrere Bilddateien, die zusammen abgelegt werden, öffnen sich als eine Serie. Siderea Planets ist nur für SER-Dateien die Standard-App; für die anderen Typen wird es unter **Öffnen mit** angeboten und ersetzt nicht das Programm, das du gewählt hast. Unter Windows und Linux bewirkt ein Doppelklick auf eine Projektdatei im Dateimanager dasselbe, sobald die App mit ihrem Installer oder Paket installiert ist; läuft Siderea Planets schon, öffnet sich das Projekt in dem Fenster, in dem du zuletzt gearbeitet hast, wenn es leer ist, sonst in einem neuen Fenster. Auch eine Aufnahme oder Projektdatei, die du auf das Fenster ziehst, wird geöffnet.

## Tastenkürzel

Die Kürzel nutzen am Mac **⌘ (Cmd)** und unter Windows und Linux **Ctrl**. Die Kürzel für die Schritte unterscheiden sich, weil Alt mit einer Ziffer nur unter Windows frei ist.

| Was | Mac | Windows und Linux |
|---|---|---|
| Neues Projekt | ⌘N | Ctrl+N |
| Neues Fenster | ⇧⌘N | Ctrl+Umschalt+N |
| Aufnahme auswählen… | ⌘O | Ctrl+O |
| Bild speichern… (im zuletzt gewählten Dateityp) | ⌘S | Ctrl+S |
| Menü Einstellungen | ⌘, | Ctrl+, |
| Berechnung abbrechen | ⌘. | Ctrl+. |
| Berechnung anhalten oder fortsetzen | ⌘P | Ctrl+P |
| Schritt 1 bis 7 öffnen | ⌥⌘1 bis ⌥⌘7 | Alt+1 bis Alt+7 |
| Vorheriger und nächster Frame | ← → oder ⌥⌘← und ⌥⌘→ oder ⌘[ und ⌘] | ← → oder Ctrl+[ und Ctrl+] |
| Diese Hilfe öffnen | ⇧⌘H | F1 |
| Vergrößern, verkleinern | ⌘+ und ⌘- | Ctrl+Plus und Ctrl+Minus |
| Bild einpassen, mit 100% zeigen | ⌘0 und ⌘1 | Ctrl+0 und Ctrl+1 |

Ein Kürzel, das gerade nicht passt, tut nichts: Während einer Berechnung wirkt nur Abbrechen, und in einem Text- oder Zahlenfeld bewegen die Pfeiltasten den Cursor. Die Klammertasten werden über ihre Lage auf der Tastatur erkannt, deshalb funktionieren sie auch mit einer deutschen Tastatur (die Tasten rechts vom Buchstaben P). Dort ist die zweite die Plus-Taste, die vergrößert; nimm für den nächsten Frame deshalb →; ⌘ü geht weiterhin zurück. Das Menü nennt **⌥⌘←** und **⌥⌘→** für Vorheriger und Nächster Frame, weil ⌘[ auf einer deutschen Tastatur ⌥⌘5 wäre, das Kürzel von Schritt 5; die Pfeiltasten liegen auf jeder Tastatur an derselben Stelle. Die Hilfe liegt auf einem Buchstaben und auf F1, damit es auf einer US- und einer deutschen Tastatur dieselbe Taste ist (das übliche ⇧⌘/ wäre dort ⇧⌘ß).

## Zahlenfelder

Klick in ein Feld und tippe, oder nutze die kleinen Pfeile oder die Pfeiltasten nach oben und unten. Das Dezimaltrennzeichen kannst du als Punkt oder Komma tippen; das Feld zeigt es so, wie deine Sprache es schreibt (ein Komma auf Deutsch, Französisch, Italienisch und Spanisch). Entrauschen zeigt zwei Nachkommastellen, Schärfen drei.
