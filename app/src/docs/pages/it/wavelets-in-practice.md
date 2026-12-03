---
title: I Wavelets in pratica
group: Elaborazione
order: 40.5
---
# I Wavelets in pratica

Un percorso attraverso il passo Wavelets con valori di esempio: che cosa fa ogni campo, come trovare buoni valori per il tuo stack e che cosa fare quando qualcosa sembra sbagliato. L’elenco completo dei controlli è in [Nitidezza con i Wavelets](wavelet-sharpening); le parole che non conosci sono nel [Glossario](glossary).

> I valori qui sotto sono **punti di partenza**, non regole. Ogni ripresa è diversa: rumore, nitidezza dello stack e dimensione del pianeta cambiano ciò che sembra buono. Giudica a occhio nell’anteprima, con zoom al 100 %.

## Che cosa contengono i livelli

Lo stack è diviso in sei livelli in base alla dimensione delle strutture. Con le impostazioni iniziali (Spaziatura dei livelli Lineare), più o meno così:

| Livello | Che cosa contiene | Alzalo per |
|---|---|---|
| 1 | I dettagli più fini e la grana più fine dell’immagine | Rendere più nitidi i piccoli dettagli e i bordi |
| 2 | Dettagli fini, i bordi dei piccoli segni | Segni più nitidi |
| 3 | Strutture medie: i bordi delle bande nuvolose, piccole macchie, crateri | Far emergere le bande e il loro contrasto |
| Da 4 a 6 | Strutture grossolane: bande larghe, sfumature, il bagliore vicino al bordo del disco | Raramente necessario. Alzarli dà più contrasto locale e può sembrare duro |

Il livello 1 contiene il rumore più fine. I livelli da 2 a 6 contengono solo strutture della propria dimensione, quindi puoi alzare i livelli 2 e 3 senza rafforzare la grana.

## Che cosa fa ogni campo

| Campo | Che cosa fa | Valori tipici |
|---|---|---|
| Casella | Disattivata lascia il livello com’è, qualunque cosa dicano gli altri campi | Attivata |
| Cursore (il numero sotto) | Con quale forza viene applicato il livello. 1,0 non cambia nulla, più alto è più nitido, 0 rimuove il livello | Livello 1: da 3 a 8. Livelli 2 e 3: da 1,5 a 4. Livelli da 4 a 6: 1,0 |
| **Rumore** | Rimuove i dettagli deboli del livello prima che venga rafforzato. Ciò che è debole si giudica rispetto al rumore sul pianeta. 0 è disattivato | Da 0 a 1,0 sui livelli da 1 a 3. Oltre 2 il livello è quasi vuoto |
| **Nitidezza** | La larghezza dell’attenuazione che ritaglia il livello dall’immagine: più larga cattura più dettaglio finissimo e rumore in questo livello. Non cambia l’intensità; la regola il cursore | 0,100 (iniziale). Da 0,15 a 0,20 sul livello 1 per catturare più rumore |

Che cosa fanno diversi valori di Rumore, misurato sullo stack di prova di Giove: con il livello 1 a Rumore 0,25 resta il 73 % del livello sul pianeta; a 1,0 ne resta il 23 %; a 3,0 non resta nulla. Raddoppiare Rumore da 1,0 a 2,0 toglie quindi la maggior parte del resto, perciò procedi a piccoli passi.

## Un primo passaggio, passo per passo

1. Esegui **Stack** e apri il passo Wavelets. Lascia attivo **Colore**. Se l’immagine ha rumore di colore, attiva anche **Nitidezza solo sulla luminosità**: allora viene resa nitida solo la luminosità.
2. Guarda l’anteprima al 100 %. Mostra la Preview Area con **Mostra Preview Area** se non la vedi.
3. Alza il cursore del **livello 1** a circa 3. I dettagli più fini diventano più nitidi. Alzalo a piccoli passi finché la grana comincia a disturbare, poi torna indietro un po’.
4. Alza il **livello 2** a circa 2, poi il **livello 3** a circa 2. Guarda i bordi delle bande nuvolose: devono diventare più nitidi, non più duri.
5. Se si vede la grana, toglila nel livello 1: imposta **Rumore** del livello 1 a 0,5 e alzalo finché la grana è calma ma i segni fini ci sono ancora.
6. Confronta con **Prima** nell’interruttore **Prima/Dopo**.
7. Premi **Applica tutto**. Applica i valori all’intera immagine e apre il passo Salva.

## Valori di esempio

| Caso | Livello 1 | Livello 2 | Livello 3 | Livelli da 4 a 6 | Rumore (livello 1) | Nitidezza (livello 1) |
|---|---|---|---|---|---|---|
| Partenza delicata, qualsiasi pianeta | 3,0 | 2,0 | 1,5 | 1,0 | 0 | 0,100 |
| Stack nitido di un pianeta grande, come Giove | 6,0 | 3,0 | 3,0 | 1,0 | da 0 a 0,5 | 0,100 |
| Pianeta piccolo, come Saturno | 6,0 | 3,0 | 3,0 | 1,0 | da 0,5 a 1,0 | 0,100 |
| Stack granuloso | 6,0 | 2,5 | 2,0 | 1,0 | 1,0 | 0,200 |

Tutto ciò che non è nominato resta al valore iniziale (Rumore 0, Nitidezza 0,100, cursore 1,0). Con i livelli da 1 a 3 a 6,0, 3,0 e 3,0 il pianeta appare chiaramente più nitido dello stack ma non duro su entrambe le riprese di prova (Giove e Saturno); usalo come riferimento quando provi altri valori.

## Togliere il rumore

Ci sono tre strumenti. Usa i primi due prima di **Applica tutto**, il terzo dopo:

- **Rumore di un livello.** Rimuove ciò che è debole in quel livello, prima che il livello venga alzato. Ideale per i livelli 1 e 2.
- **Nitidezza del livello 1.** Alzala da 0,10 a 0,15 e poi a 0,20 (con Predefinito il campo si ferma a 0,16) e abbassa un po’ il cursore del livello 1: ora più grana sta nel livello 1, quindi se ne va con lui. Il prezzo è un po’ meno dettaglio finissimo.
- **Riduzione rumore (%) sulla scheda Riduzione rumore/ringing** (Regolazioni, vedi [Colore e toni](color-and-tones)). Agisce sull’immagine finita e raggiunge anche la grana larga pochi pixel che l’alzare i livelli 2 e 3 può lasciare. Un valore intorno al 40 % è un buon inizio.

## Quando qualcosa sembra sbagliato

| Che cosa vedi | Che cosa fare |
|---|---|
| Pianeta granuloso, rumoroso | Abbassa il livello 1, imposta Rumore del livello 1 da 0,5 a 1,0, oppure alza Nitidezza del livello 1 a 0,15–0,20 (con Predefinito al massimo 0,16). Poi Riduzione rumore (%) sulla scheda a circa 40 % |
| Superficie macchiata, a chiazze | Abbassa il livello 3, oppure usa Riduzione rumore (%) sulla scheda |
| Anello scuro o chiaro intorno al pianeta | Abbassa i livelli 1 e 2, poi usa **Deringing** sulla scheda Riduzione rumore/ringing |
| Liscio come plastica, segni fini scomparsi | Rumore è troppo alto: abbassalo, oppure abbassa Riduzione rumore (%) sulla scheda |
| Non cambia nulla | La casella del livello è disattivata, il suo cursore è ancora a 1,0, oppure Nitidezza è 0 (allora il livello è vuoto) |
| I colori sembrano rumorosi | Attiva **Nitidezza solo sulla luminosità** |

## Impostazioni avanzate in breve

Sotto **Avanzate** puoi cambiare come vengono ricavati i livelli. I valori predefiniti sono una buona scelta per la maggior parte degli stack:

- **Spaziatura dei livelli**: Lineare (i livelli crescono in modo uniforme) o Diadica (ogni livello raddoppia). Diadica rende i livelli 5 e 6 molto più grossolani.
- **Filtro Wavelet**: Gaussiano (predefinito) o Predefinito (un’altra attenuazione). Gaussiano mantiene la grana più fine nel livello 1, il che rende efficace lì il Rumore.
- **Dimensione del primo livello** e **Passo di dimensione**: la dimensione del livello 1 e di quanto cresce ogni livello successivo.

I valori che ti piacciono si possono conservare con **Salva schema…** e riutilizzare con **Carica schema…**, vedi [Nitidezza con i Wavelets](wavelet-sharpening).
