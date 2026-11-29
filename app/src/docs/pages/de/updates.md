---
title: Updates
group: Das Fenster bedienen
order: 8.5
---
# Updates

Siderea Planets kann nach einer neuen Version suchen und sie für dich installieren. Neue Versionen erscheinen als Releases auf GitHub; dort findet die App sie.

## Nach einer neuen Version suchen

- **Beim Start.** Beim Start sucht die App nach einer neuen Version, höchstens einmal am Tag. Abschalten kannst du das unter **Einstellungen ▸ Automatisch nach Updates suchen**. Ist der Computer offline, meldet sich diese Prüfung nicht; sie versucht es beim nächsten Start an einem anderen Tag wieder.
- **Von Hand.** **Nach Updates suchen…** sucht sofort, wann immer du willst. Am Mac steht es im Menü **Siderea Planets**, unter Windows und Linux im Menü **Einstellungen** der Werkzeugleiste. Das Ergebnis erscheint in der Statusleiste: *Siderea Planets ist auf dem neuesten Stand* oder ein Hinweis, dass die Suche nicht geklappt hat (zum Beispiel, weil du offline bist). Solange eine Berechnung läuft, ist es gesperrt.

## Der Dialog

Gibt es eine neue Version, zeigt ein Dialog ihre Nummer und was neu ist (die Versionshinweise). Du hast drei Möglichkeiten:

- **Installieren und neu starten** lädt das Update herunter, installiert es und startet Siderea Planets neu. Solange eine Berechnung läuft (Ausrichten, Stacken, Wavelets …), ist der Button gesperrt; sein Tooltip sagt das. Warte, bis die Berechnung fertig ist, oder brich sie ab. Ungesicherte Arbeit wird nicht für dich gespeichert: Nimm vorher **Projekt speichern…**, wenn du die Sitzung behalten willst.
- **Später** schließt den Dialog. Die automatische Suche bietet dieselbe Version am nächsten Tag wieder an.
- **Diese Version überspringen** schließt den Dialog, und die automatische Suche erwähnt diese Version nicht mehr. Eine neuere Version wird weiterhin angeboten. **Nach Updates suchen…** zeigt immer die neueste Version, ob übersprungen oder nicht.

Vor der Installation wird das Update gegen eine Signatur geprüft; ein Download, der unterwegs verändert wurde, wird abgelehnt.

## Was jede Installation kann

| Installation | Aktualisiert sich selbst |
|---|---|
| macOS-App | ja |
| Windows-Installer | ja |
| Portable Windows-Version (das ZIP) | nein |
| Linux-AppImage | ja |
| Linux-Paket `.deb` | nein |

Das `.deb`-Paket gehört deiner Paketverwaltung, und die portable Windows-Version ist eine einzelne EXE, die nie installiert wurde. Deshalb kann Siderea Planets keine der beiden ersetzen. Der Dialog weist dich trotzdem auf die neue Version hin, mit der Adresse der Release-Seite: Lade das neue `.deb` herunter und installiere es wie gewohnt, oder entpacke das neue ZIP über das alte. Willst du eine App, die sich selbst aktualisiert, nimm den Windows-Installer oder unter Linux das AppImage.
