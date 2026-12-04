---
title: Qualità dei frame e Frame migliori
group: Usare la finestra
order: 5.2
---
# Qualità dei frame e Frame migliori

Non tutti i frame sono ugualmente buoni. Dopo [Align](align-your-frames) ogni frame ha una qualità, e il passo **Frame migliori** mantiene per lo stack solo i migliori. Il suo pulsante è **Mantieni i frame migliori**. Un termine ti è nuovo? Guarda il [Glossario](glossary).

## Qualità

La qualità di un frame dice quanto è nitido. Viene misurata dentro i riquadri attorno agli Alignpoints, dove il pianeta ha dei dettagli: più sono netti i bordi e le marcature, più alto è il valore. È legata alla luminosità del frame, così un frame esposto più a lungo non vince solo perché è più luminoso. L’immagine viene attenuata leggermente prima della misura, in modo che la grana di una registrazione rumorosa non conti come dettaglio.

Contano solo l’ordine e i rapporti tra i frame. Il valore non è una percentuale di qualcosa e non si può confrontare tra due registrazioni.

Frame di nitidezza quasi uguale si scambiano facilmente di posto nella classifica.

## Elenco dei frame e Grafico della qualità

Entrambi si trovano nel menu **Mostra ▾** in alto a destra nell’immagine (passi Alignpoints, Align e Frame migliori).

Attiva **Mostra elenco dei frame** per vedere tutti i frame, ciascuno con una casella di spunta. Dopo Align il frame migliore è il primo, con la sua qualità in percentuale di quella del frame migliore. Togli la spunta per escludere un frame dallo stack. **Seleziona tutti** e **Deseleziona tutti** cambiano tutti i frame in una volta.

Attiva **Mostra grafico della qualità** per vedere **Qualità** e **Differenza** come due linee su tutti i frame, nell’ordine della registrazione. Un calo della Qualità è un momento sfocato. Una Differenza alta significa che l’immagine si è deformata, non solo spostata. Prima di Align la scheda ti chiede di eseguire prima Align.

## Frame migliori

Scegli nel passo *Frame migliori* che cosa mantenere, poi premi **Mantieni i frame migliori**. Almeno un frame resta sempre. Mentre il calcolo è in corso, la barra di stato mostra per esempio *Frame mantenuti: 8 su 10*.

Sotto le impostazioni il passo mostra la qualità di tutti i frame come barre, il frame più nitido a sinistra e il più sfocato a destra. I frame mantenuti sono arancioni, quelli scartati grigi, e una linea tratteggiata segna il limite: orizzontale alla qualità scelta per Almeno % della qualità migliore, verticale dopo l’ultimo frame mantenuto per le altre modalità. Il grafico segue subito ogni modifica del valore, così vedi quanti frame restano prima di premere **Mantieni i frame migliori**.

| Modalità | Che cosa resta | Campo |
|---|---|---|
| Almeno % della qualità migliore | I frame la cui qualità è almeno questa quota di quella del frame migliore. Con 80, un frame resta se è nitido almeno all’80% del migliore | Valore percentuale, predefinito 80 |
| % migliore dei frame | Questa quota di tutti i frame, i più nitidi, arrotondata per eccesso. Con 10 frame e 30%, restano tre frame | Valore percentuale |
| Frame migliori per punto | Ogni Alignpoint mantiene i propri frame più nitidi, in questo numero: i frame in cui quel punto è più nitido. Un frame resta se almeno un punto lo mantiene | Numero di frame |
| Numero di frame migliori | Questo numero di frame, i più nitidi | Numero di frame, predefinito 200 |

Il numero di frame si può impostare solo nelle due modalità che contano i frame, **Frame migliori per punto** e **Numero di frame migliori**. Se il numero è maggiore di quello dei frame, restano tutti i frame.

**Frame migliori per punto** è adatto a un pianeta le cui parti sono nitide in frame diversi: il lato sinistro può essere migliore in un frame e il destro in un altro. Ogni punto giudica solo il proprio riquadro. Il passo Stack prende i frame che restano per l’intera immagine.

## Usare il frame migliore come riferimento

Imposta Alignpoints e Align usano come riferimento per tutti gli altri il frame mostrato quando premi **Imposta Alignpoints**. Un riferimento nitido dà punti migliori, e Align ti ha appena detto qual è il frame più nitido. Premi **Vai al frame migliore** per usarlo:

1. Esegui Align. **Vai al frame migliore** resta disattivato fino ad allora.
2. Premi **Vai al frame migliore**, sotto il grafico della qualità nel passo *Frame migliori* o nella scheda Elenco dei frame. Il frame migliore, il primo della classifica, appare nell’immagine e nella barra dei frame, e si apre il passo *Alignpoints*.
3. Il pannello indica il frame, per esempio *Frame migliore: 295. Esegui di nuovo Imposta Alignpoints e Align per allineare tutti i frame su questo.* Il numero è quello che mostra la barra dei frame.
4. Premi **Imposta di nuovo Alignpoints** e poi **Align di nuovo**, ed esegui ancora **Mantieni i frame migliori** e **Stack**.

Il salto non scarta nulla: la valutazione, la scelta dei frame e lo stack restano come sono finché non esegui di nuovo **Imposta Alignpoints**. Il nuovo allineamento li sostituisce, vedi [Allineare i frame](align-your-frames). Se passi a un altro frame prima di premere **Imposta Alignpoints**, è quel frame a diventare il riferimento.

## Dopo Mantieni i frame migliori

La barra di stato indica quanti frame verranno sommati nello stack e quanto è buono il più debole, per esempio *8 frame verranno sommati nello stack · il più debole mantenuto: 72%* (la qualità del frame più debole che resta, in percentuale del migliore). Si apre il passo *Stack*. Gli Alignpoints ora appaiono come anelli gialli. Il tratto verde su ogni anello mostra quanto quel punto dista da dove lo mette il movimento dell’intero frame, in media sui frame che restano, ingrandito quattro volte per renderlo visibile. Un tratto corto indica un’immagine stabile, uno lungo un’immagine deformata in quel punto. Puoi fare di nuovo clic sul passo *Frame migliori*, cambiare la modalità e premere **Mantieni di nuovo i frame migliori**; questo scarta uno stack esistente. Puoi anche eseguire di nuovo **Imposta Alignpoints** o **Align**, il che scarta anche la scelta dei frame, vedi [Allineare i frame](align-your-frames).
