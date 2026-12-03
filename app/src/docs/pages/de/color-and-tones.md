---
title: Farbe und Tonwerte
group: Bearbeitung
order: 41
---
# Farbe und Tonwerte

Nach dem Stacken bietet der Schritt Wavelets eine Reihe von Werkzeugen, mit denen du Farbe und Helligkeit des Ergebnisses korrigierst. Sie liegen rechts im Bereich **Anpassungen** (ein- und ausblenden mit **Anpassen ›** oben im Bildbereich): Jeder Button öffnet eine kleine Karte über dem Bild, und das Bild folgt jeder Änderung sofort. Ist dir ein Begriff neu? Schau ins [Glossar](glossary).

| Werkzeug | Was es bewirkt |
|---|---|
| RGB Align | Verschiebt den roten, grünen und blauen Kanal gegeneinander |
| Farbmischung | Setzt jeden Farbkanal aus einer Mischung von Rot, Grün und Blau zusammen |
| RGB Balance | Macht einen Kanal stärker oder schwächer, auch automatisch |
| Histogram | Setzt Schwarzpunkt und Weißpunkt und streckt so den Helligkeitsumfang des Bildes |
| Gamma | Hellt die Mitteltöne auf oder dunkelt sie ab |
| Kontrast/Helligkeit | Spreizt die Tonwerte und verschiebt sie nach oben oder unten |
| Entrauschen/Deringing | Glättet Rauschen und mildert den dunklen Ring neben hellen Kanten |
| Maskierung | Beschränkt die Schärfung auf den Planeten, damit der Himmel so bleibt wie im Stack |
| Merken, Zurückholen, Differenz | Ein Bild aufheben und mit dem vergleichen, an dem du gerade arbeitest |
| Vergleichsansicht | Zeigt Stack und Ergebnis nebeneinander in einem Bild, mit einer Trennlinie zum Ziehen |
| Spiegeln und Drehen | Spiegelt das Bild, dreht es um 90° oder um einen beliebigen Winkel |
| Bildgröße ändern | Macht das gespeicherte Bild größer oder kleiner, um einen Prozentsatz oder auf eine Größe in Pixeln |

**Zuschneiden** öffnet ein eigenes Werkzeug, siehe [Zuschneiden vor dem Speichern](save-and-export). Die vier übrigen Buttons unter **Anpassungen** (Vergrößert anzeigen, Stackgröße anzeigen, Wavelet-Filter und Liniendiagramm anzeigen) sind abgeblendet und lassen sich nicht drücken: **Noch nicht verfügbar**.

## So funktionieren die Karten

- Ein Button unter **Anpassungen** bleibt gedrückt, solange seine Karte offen ist. Drück ihn erneut oder klick auf das Kreuz in der Karte, um sie zu schließen.
- Beim Schließen behält eine Karte ihre Werte. **Zurücksetzen** in der Karte stellt die Werte so zurück, dass das Bild unverändert bleibt.
- Alle Werte werden in dieser Reihenfolge auf das gestackte (oder geschärfte) Bild angewendet: Deringing, Entrauschen, Maskierung, RGB Align, Farbmischung, RGB Balance, Histogram, Gamma, Kontrast/Helligkeit. **Vorher** zeigt das Bild ohne all das. Spiegeln und Drehen, Zuschneiden und Bildgröße ändern folgen danach, in dieser Reihenfolge, und nur, wenn eine Datei geschrieben wird (Spiegeln und Drehen siehst du auch im Bild auf dem Schirm).
- Die Werte ändern, was das Fenster zeigt, und **Bild speichern** im Schritt Speichern schreibt das Bild mit ihnen. **Alles anwenden** selbst bezieht sie nicht ein: Das geschärfte Bild bleibt, wie es ist, und die Karten wirken obendrauf.
- RGB Align und RGB Balance brauchen ein Farbbild. Bei einer Graustufenaufnahme sind sie ausgegraut. Farbmischung funktioniert auch bei Graustufenbildern, siehe unten.
- Die Karten wirken auf das gestackte Bild oder, sobald es eines gibt, auf das geschärfte. **Vorschau aktualisieren** oder **Alles anwenden** bringt ein neues geschärftes Bild ins Fenster; die Karten wirken dann auf dieses Bild.

## Entrauschen/Deringing

Das Schärfen mit Wavelets holt Details heraus, verstärkt aber auch das Rauschen und kann im Himmel neben dem hellen Planetenrand einen dunklen Ring hinterlassen. Diese Karte räumt beides auf. Sie braucht einen Stack, weil sie das geschärfte Bild mit dem Stack vergleicht, aus dem es entstanden ist.

- **Entrauschen (%)** entfernt Rauschen und lässt dabei Kanten und schwache Strukturen wie Wolkenbänder stehen. Die Stärke wird am tatsächlichen Rauschen deines Bildes auf dem Planeten gemessen, sodass dieselbe Prozentzahl bei starkem und schwachem Rauschen und auf großen wie kleinen Planeten vergleichbar wirkt (ein winziger Planet unter etwa 0,1 % des Bildes wird am ganzen Bild beurteilt). Es erreicht auch Rauschflecken von wenigen Pixeln, die körnigen Flecken, die entstehen, wenn die Layer 2 und 3 der Wavelets angehoben werden, nicht nur Rauschen auf Einzelpixel-Ebene. 0 ist aus und lässt das Bild genau so, wie es war; 100 entfernt alles, was nach Rauschen aussieht, wodurch feine Details glatt wirken können. Fang bei etwa 40 an, probiere 30 bis 60 und sieh dir den Planeten bei 100 % Zoom an; geh herunter, wenn feine Zeichnungen glatt wirken. Rauschen, das vom starken Anheben der Layer 1 bis 3 übrig bleibt, behandelst du am besten hier; für das feinste Korn siehe auch das Feld Entrauschen von Layer 1 in den Wavelet-Layern.
- **Deringing (%)** sucht Pixel, die das Schärfen dunkler gemacht hat als alles, was der ungeschärfte Stack in der Nähe hatte, und hebt sie wieder in Richtung dieses Niveaus an. Es wirkt nur neben starken Kanten, sodass Details auf dem Planeten, etwa die Bänder, so scharf bleiben, wie du sie gemacht hast. 100 bringt den Ring ganz auf das Niveau des Stacks zurück; 0 ist aus.
- **Radius (px)** (1 bis 10, Standard 4) gibt an, wie weit von einer Kante entfernt nach dem Ring gesucht wird. Nimm etwa die Breite des Rings, den du siehst.
- **Zurücksetzen** schaltet alles wieder aus.

Deringing hebt Pixel nur an und macht keines dunkler. Ist der Ring noch da, erhöhe zuerst den Radius, dann die Stärke.

## Maskierung

Eine Maske sagt der Schärfung, wo sie arbeiten darf. Mit eingeschalteter Maske wird das Bild nur dort geschärft, wo der ungeschärfte Stack heller ist als die **Schwelle**; überall sonst, meist im Himmel, siehst du den Stack so, wie er war. So bleibt das Rauschen des Himmels aus dem Ergebnis heraus.

1. Drück **Maske zeigen**. Der Teil, der geschärft wird, ist blau über das Bild gelegt. Das ändert nur die Anzeige im Fenster, nicht das Bild.
2. Verschieb **Schwelle** (0 ist Schwarz, 255 ist Weiß), bis das Blau den Planeten bedeckt und den Himmel nicht.
3. **Weiche Kante (px)** macht den Rand der Maske über einige Pixel weich, damit zwischen geschärftem und ungeschärftem Teil keine sichtbare Stufe entsteht. 0 ergibt eine harte Kante.
4. Schalte **Maske verwenden** ein. Schalte **Maske zeigen** aus, um das Ergebnis zu sehen.
5. **Umkehren** schärft den dunklen statt den hellen Teil. **Zurücksetzen** schaltet die Karte wieder aus.

Solange **Maske zeigen** eingeschaltet ist, zeigt der Bildbereich statt des Bildes die Maske. **Vorher** zeigt weiterhin den Stack.

## RGB Align

Die Luft wirkt wie ein schwaches Prisma: Tief am Himmel liegen das rote und das blaue Bild eines Planeten nicht an derselben Stelle. Das gibt auf der einen Seite einen roten, auf der anderen einen blauen Rand. RGB Align schiebt die Kanäle wieder übereinander.

1. Drück **Auto**. Siderea Planets sucht die Verschiebung von Rot und Blau, bei der ihre Kanten auf denen von Grün liegen, und trägt sie in die Felder ein. **Max. Versatz (px)** (Standard 5) gibt an, wie weit gesucht wird.
2. Prüf den Rand des Planeten. Bleibt ein Farbsaum, ändere die Felder **X (px)** und **Y (px)** eines Kanals von Hand, in Schritten von 0,1 Pixel.
3. **Zurücksetzen** stellt alle Kanäle zurück.

Ein positives **X (px)** schiebt einen Kanal nach rechts, ein positives **Y (px)** nach unten. Die Pfeile rechts an einem Feld oder die Pfeiltasten nach oben und unten im ausgewählten Feld ändern den Wert um 0,1 Pixel; du kannst auch einen Wert von −20 bis 20 eintippen. Die Verschiebung darf Nachkommastellen haben: Der Kanal wird dann mit einer weichen Interpolation verschoben, die seine feinen Details erhält. Das Bild behält seine Größe, und am Rand wird das letzte Pixel wiederholt. Die Verschiebungen werden in der Projektdatei gespeichert.

Auto vergleicht die Kanten der Kanäle, nicht ihre Helligkeit. Es funktioniert also auch, wenn der Planet in Blau viel dunkler ist als in Rot. Es braucht einen Planeten oder eine andere Struktur mit Kanten: Auf einem flachen Bild gibt es nichts zu finden, und die Werte bleiben 0. Liegt die beste Verschiebung ganz am Ende von **Max. Versatz (px)**, erhöhe diesen Wert und drück **Auto** erneut.

## Farbmischung

Jede Farbe des Ergebnisses wird aus den Farben des Bildes zusammengesetzt. Die Karte hat ein Raster von 3 × 3: Für jede der drei Ausgaben (**Ausgabe Rot**, **Ausgabe Grün**, **Ausgabe Blau**) gibt es je Eingangskanal (**Rot**, **Grün**, **Blau**) einen Schieber und ein Feld, in Prozent von −200 bis 200. Die Ausgabe ist die Summe der drei Eingänge, jeder mal seinem Prozentwert.

- Die Startwerte sind 100 auf der Diagonalen (Rot in Ausgabe Rot, Grün in Ausgabe Grün, Blau in Ausgabe Blau) und überall sonst 0. Damit bleibt das Bild, wie es ist.
- **Vorgabe** setzt alle neun Werte auf einmal: *Neutral* (die Startwerte), *Rot und Blau tauschen*, *Luminanz-Grau* (alle drei Ausgaben zeigen die Helligkeit des Farbbilds) und *Rot auf alle Kanäle* (für Daten, die durch einen einzelnen Filter aufgenommen wurden, zum Beispiel einen IR-Passfilter).
- **Helligkeit erhalten** skaliert jedes Pixel nach dem Mischen so, dass es seine vorherige Helligkeit behält. Ohne diese Option macht eine Mischung, die zusammen mehr als 100 % ergibt, das Bild heller, und eine, die weniger ergibt, dunkler. Ein Pixel, das sich zu Schwarz mischt, wird zu Grau in seiner alten Helligkeit.
- Mischen kann Licht nur hinzufügen oder wegnehmen: Ein Ergebnis unter 0 wird 0, und ein Ergebnis über Weiß wird abgeschnitten. Mit eingeschaltetem **Helligkeit erhalten** kann ein sehr helles Pixel, das abgeschnitten wird, seine Farbe etwas ändern.
- **Zurücksetzen** stellt die Startwerte wieder her.

Typische Anwendungen: ein Farbstich, der in allen Kanälen gleich ist (verringere den Anteil des zu starken Kanals in den anderen Ausgaben), Daten aus einer Monochromkamera oder durch einen IR-Passfilter, bei denen ein Kanal das Bild trägt (*Rot auf alle Kanäle*, dann gib jeder Ausgabe ihren eigenen Anteil für eine Falschfarbentönung), oder ein schneller Versuch mit einem anderen Farblook. Bei einer Graustufenaufnahme sind alle drei Eingänge gleich, deshalb bekommt jede Ausgabe einfach ihren eigenen Gesamtprozentwert, was das Bild tönt.

## Spiegeln und Drehen

Planeten werden meist mit Norden oben gespeichert, oder so ausgerichtet wie eine Karte oder ein anderes Bild desselben Planeten. Diese Karte spiegelt und dreht das Bild, und das Bild zeigt das Ergebnis sofort. So siehst du, was gespeichert wird.

- **Spiegeln** hat zwei Schalter: **Horizontal** spiegelt das Bild von links nach rechts, **Vertikal** von oben nach unten. Ein Schalter bleibt gedrückt, solange das Bild gespiegelt ist; drück ihn erneut, um es rückgängig zu machen. Beide wirken auf das, was du siehst, auch nachdem du das Bild gedreht hast.
- **Drehen** hat **90° links**, **90° rechts** und **180°**. Jeder Druck dreht das Bild um so viel.
- **Winkel (°)** dreht das Bild um einen beliebigen Winkel von −180° bis 180° in Schritten von 0,1°. Ein positiver Winkel dreht im Uhrzeigersinn, ein negativer gegen den Uhrzeigersinn. Die Buttons darüber ändern dieses Feld: 90° rechts addiert 90°. Drehungen um 0°, 90°, 180° und 270° verschieben nur Pixel und verlieren nichts; jeder andere Winkel erzeugt neue Pixel zwischen den alten.
- **Interpolation** legt fest, wie diese neuen Pixel berechnet werden. **Bikubisch** (der Startwert) erhält die meisten Details; **Bilinear** ist glatter und kann keinen schwachen Lichthof neben einer hellen Kante erzeugen.
- Ein um einen freien Winkel gedrehtes Bild bekommt eine größere Fläche, damit nichts abgeschnitten wird, und die Ecken sind schwarz. **Passend zuschneiden** schneidet das Bild auf das größte Rechteck gleicher Form ohne schwarze Ecken zu; bei Drehungen um 90°, 180° oder 270° wirkt es nicht.
- **Bild** zeigt die Größe des Bildes nach Spiegeln und Drehen. **Zurücksetzen** stellt die Karte auf nicht gespiegelt und nicht gedreht zurück.

Das gedrehte Bild ist das im Bildbereich, in den Schritten Wavelets und Speichern, und auch die linke Seite der **Vergleichsansicht**. Die Markierungen, die zum Stack gehören (Alignpoints und die Preview Area), werden auf einem gespiegelten oder gedrehten Bild nicht gezeichnet. **Merken**, **Zurückholen** und **Differenz** arbeiten mit dem Bild, wie es vor dem Spiegeln und Drehen ist.

Spiegeln und Drehen kommt zuletzt: nach allen anderen Karten, aber vor dem Zuschnitt. Das Zuschnittrechteck legst du deshalb auf dem Bild fest, so wie du es siehst. Spiegelst oder drehst du das Bild, nachdem du im Zuschneiden-Werkzeug **Fertig** gedrückt hast, wird das Rechteck entfernt (die Statusleiste meldet das). Solange das Zuschneiden-Werkzeug offen ist, lässt sich die Karte nicht ändern und zeigt *Schließe zuerst das Zuschneiden ab oder brich es ab.* Änderst du nur die **Interpolation**, bleibt der Zuschnitt erhalten. Die Werte bleiben für einen neuen Stack und werden in der Projektdatei gespeichert.

## Bildgröße ändern

**Bildgröße ändern** ändert die Größe des Bildes, das **Bild speichern** schreibt. Was das Fenster zeigt, ändert sich nicht: Der Bildbereich bleibt in der Größe des Stacks (gedreht und zugeschnitten, falls du das getan hast), und die Karte nennt das Ergebnis.

- **Prozent** skaliert beide Seiten um denselben Anteil, von 10 % bis 400 %. 100 % ändert nichts.
- **Pixel** skaliert auf eine **Breite (px)** und eine **Höhe (px)**. Mit **Seitenverhältnis sperren** (der Startwert) tippst du eine Seite ein, und die andere folgt, sodass das Bild seine Form behält; die Felder zeigen beide. Ohne Sperre bestimmst du beide Seiten selbst, und das Bild wird gestreckt oder gestaucht. Eine Seite hat mindestens 1 und höchstens 16384 Pixel.
- **Methode** legt fest, wie die neuen Pixel berechnet werden: **Lanczos3** (der Startwert) erhält die meisten Details, **Bikubisch** ist etwas weicher, **Bilinear** noch weicher, und **Nächster Nachbar** kopiert Pixel, was zum pixelgenauen Vergrößern gedacht ist. Wird das Bild kleiner, mittelt die Methode die Pixel, die sie ersetzt, damit das Ergebnis nicht treppig wird.
- **Ergebnis** zeigt die Größe der Datei, die **Bild speichern** schreibt. **Zurücksetzen** stellt die volle Größe wieder her.

Bildgröße ändern ist das Allerletzte, bevor eine Datei geschrieben wird: **Alles anwenden** (oder die Vorschau) → Karten für Farbe und Tonwerte → Spiegeln und Drehen → Zuschneiden → Bildgröße ändern. Mit Zuschnitt bedeutet 50 % die Hälfte des zugeschnittenen Rechtecks, nicht die Hälfte des ganzen Bildes. Die Werte bleiben für einen neuen Stack und werden in der Projektdatei gespeichert.

## RGB Balance

Ein Schieber je Kanal, von 0 bis 200 %, 100 ist unverändert; die Felder tragen das %-Zeichen. Senke Rot, um einen Rotstich zu entfernen, oder heb es an, um das Bild wärmer zu machen. Werte, die heller als Weiß werden, werden abgeschnitten.

**Auto** setzt Rot und Blau so, dass sie auf dem Planeten im Mittel dasselbe Niveau haben wie Grün. Siderea Planets misst nur den beleuchteten Teil des Bildes (jedes Pixel mit mindestens einem Viertel der Helligkeit des hellen Endes), damit der schwarze Himmel nicht mitzählt. Grün bleibt bei 100; Rot und Blau werden auf den Bereich 0 bis 200 % der Schieber begrenzt. Gemessen wird das Bild, wie es nach RGB Align und Farbmischung aussieht. Die Werte, die schon in der Karte stehen, ändern das Ergebnis also nicht, und du kannst Auto erneut drücken, nachdem du eines davon geändert hast.

Auto entfernt einen Farbstich, macht aber auch den Planeten selbst neutral: Ein Planet mit natürlicher Farbe, etwa dem Braun und Orange des Jupiter, wird grauer, als er ist. Nimm es als Ausgangspunkt und schieb die Regler nach Geschmack zurück. **Zurücksetzen** stellt alle drei wieder auf 100. Die Werte werden in der Projektdatei gespeichert.

## Histogram

Das Diagramm zeigt, wie viele Pixel es von jeder Helligkeit gibt, von Schwarz links bis Weiß rechts. Rot, Grün und Blau sind die farbigen Linien, die graue Fläche ist die Helligkeit des ganzen Bildes. Die Höhe ist logarithmisch, damit die wenigen hellen Pixel eines Planeten neben dem schwarzen Himmel noch sichtbar sind.

- **Schwarzpunkt** und **Weißpunkt** sind die beiden Marken unter dem Diagramm. Alles, was dunkler ist als der Schwarzpunkt, wird schwarz, alles, was heller ist als der Weißpunkt, wird weiß, und der Bereich dazwischen wird gespreizt. Zieh die Marken oder tipp die Werte ein (0 bis 255). Die Streckung ist für alle Kanäle gleich, deshalb verschieben sich die Farben nicht.
- **Auto** setzt beide Marken so, dass der dunkelste und der hellste **Beschnitt (%)** der Pixel (Standard 0,1) abgeschnitten wird. Nimm es als ersten Schritt und justiere von Hand nach.
- **Eingang** zeigt das Histogram vor der Streckung, also das Bild, auf dem die Marken sitzen. **Ergebnis** zeigt es nach allen Schritten.

## Gamma

Ein Schieber und ein Feld, Standard 1,00, von 0,10 bis 5,00. Ein Wert über 1 hellt die Mitteltöne auf, ein Wert unter 1 dunkelt sie ab. Schwarz und Weiß bleiben, wo sie sind. Damit ist Gamma der sanfte Weg, einen dunklen Planeten aufzuhellen, ohne die hellen Stellen zu beschneiden.

## Kontrast/Helligkeit

- **Kontrast** 100 ist unverändert. Höhere Werte rücken die Tonwerte vom mittleren Grau weg, niedrigere zu ihm hin.
- **Helligkeit** 0 ist unverändert. Der Schieber reicht von −512 bis 512, also über den ganzen Bereich von Schwarz bis Weiß.
- Das Feld Kontrast zeigt die Schieberposition geteilt durch 2,5 (250 ergibt 100).
- **Beibehalten** ist abgeblendet: **Noch nicht verfügbar**.

## Vergleichsansicht

Die **Vergleichsansicht** teilt das Bild an einer senkrechten **Trennlinie** in zwei Hälften. Links davon siehst du den Stack, wie er vor dem Schärfen war (**Vorher**), rechts das Bild mit Schärfung und allen Karten (**Nachher**). Beide Hälften haben denselben Zoom und dieselbe Position, sodass dasselbe Detail auf beiden Seiten der Linie zusammenpasst.

- Drück **Vergleichsansicht** im Bereich Anpassungen, um die Teilung ein- und auszuschalten. Der Button bleibt gedrückt, solange sie an ist.
- Zieh den Griff in der Mitte der Trennlinie nach links oder rechts. Die Trennlinie kann den Bildbereich nicht verlassen: Ein schmaler Streifen jeder Seite bleibt immer stehen. Zoomen und Verschieben des Bildes bewegen die Trennlinie nicht. Die Trennlinie lässt sich auch wie ein Schieber bewegen: am Mac mit VoiceOver, unter Windows nach einem Klick auf den Griff mit den Pfeiltasten nach links und rechts.
- Die Beschriftungen **Vorher** und **Nachher** sitzen in den unteren Ecken. Eine Beschriftung wird ausgeblendet, wenn die Trennlinie zu nah an ihrer Ecke steht.
- Das funktioniert im Schritt Wavelets. Im Schritt Speichern wird das fertige Bild ganz gezeigt.
- **Vorher/Nachher** in der Zoomleiste zeigt eines der beiden Bilder ganz. Ein Druck darauf schaltet die **Vergleichsansicht** aus, und ein Druck auf **Vergleichsansicht**, während *Vorher* an ist, zeigt das Ergebnis wieder geteilt. Beides läuft nie gleichzeitig.
- Der Button wird mit den anderen gedrückten Buttons unter Anpassungen in der Projektdatei gespeichert, die Position der Trennlinie nicht.

## Merken, Zurückholen und Differenz

Damit vergleichst du zwei Fassungen deines Bildes, zum Beispiel vor und nach einer Streckung.

1. Drück **Merken**, um das Bild aufzuheben, das du gerade siehst, mit allen angewendeten Karten. Es heißt dann *Gemerktes Bild*.
2. Ändere das Bild und wechsle dann unter *Anzeigen:* zwischen **Aktuelles Bild** und **Gemerktes Bild**, um zu vergleichen.
3. **Differenz** zeigt, wie stark sich die beiden unterscheiden, vierfach verstärkt, damit auch kleine Änderungen sichtbar werden. Schwarz heißt: keine Änderung. Die Anzeige folgt dem aktuellen Bild, solange sie zu sehen ist.
4. **Zurückholen** macht das gemerkte Bild zu deinem aktuellen Bild. Die Karten und Kontrast/Helligkeit gehen auf unverändert zurück, weil ihre Wirkung schon im gemerkten Bild steckt.

*Zurückholen* und *Differenz* brauchen zuerst ein gemerktes Bild (sonst meldet die Statusleiste *Zurückholen: noch nichts gemerkt*), und *Differenz* braucht zwei Bilder gleicher Größe.

## Farbe und Nur Helligkeit schärfen

**Farbe** (oben im Schritt Wavelets, über den Layern) bearbeitet die Aufnahme in Farbe; ohne diese Option ist das Ergebnis in Graustufen. **Nur Helligkeit schärfen** braucht Farbe und schärft nur die Helligkeit, während Farbton und Sättigung aus dem Stack kommen. So bleiben die Farben ruhig, wo die Wavelets sonst Farbrauschen hervorholen würden. Beide wirken auf die Vorschau im Schritt Wavelets und auf **Alles anwenden**, siehe [Schärfen mit Wavelets](wavelet-sharpening). Bei Graustufenaufnahmen sind beide ausgegraut.

| Teil | Status |
|---|---|
| Die beiden Kästchen und ihre Regeln | Funktioniert |
| Ihre Wirkung auf die Wavelet-Vorschau und **Alles anwenden** | Funktioniert |
