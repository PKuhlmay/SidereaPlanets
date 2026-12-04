---
title: Alignpoints, Align e Frame migliori
group: Usare la finestra
order: 5
---
# Alignpoints, Align e Frame migliori

Passi da 2 a 4: trovare il pianeta in ogni frame, misurare di quanto deve spostarsi ogni frame e mantenere i più nitidi. Questa pagina nomina le parti dei tre passi; come funzionano è spiegato in [Allineare i frame](align-your-frames) e [Qualità dei frame e Frame migliori](frame-quality-and-limit).

## I tre passi

| Passo | Pulsante | Che cosa fa | Poi |
|---|---|---|---|
| 2 Alignpoints | Imposta Alignpoints | Posiziona gli Alignpoints sul frame mostrato | Align |
| 3 Align | Align | Allinea tutti i frame su di essi e valuta la nitidezza di ciascun frame | Frame migliori |
| 4 Frame migliori | Mantieni i frame migliori | Mantiene i frame più nitidi | Stack |

I passi si susseguono in quest’ordine: **Align** è possibile dopo **Imposta Alignpoints**, **Mantieni i frame migliori** dopo Align. Ogni pulsante esegue il suo passo e il passo successivo si apre da solo. Un passo completato porta una spunta; fai clic per rivederne il risultato. Dopo un’esecuzione il pannello mostra il risultato in una riga: *82 punti* per Alignpoints, *Valutazione: 10 frame* per Align, *8 su 10 frame mantenuti* per Frame migliori. **Imposta Alignpoints**, **Align** e **Mantieni i frame migliori** restano disponibili una volta eseguiti, anche dopo Stack e Wavelets; il pannello offre allora **Imposta di nuovo Alignpoints**, **Align di nuovo** o **Mantieni di nuovo i frame migliori**. Eseguirne uno di nuovo scarta ciò che era stato costruito sul vecchio risultato: per Imposta Alignpoints e Align la scelta dei frame, lo stack, l’immagine resa nitida e la correzione del colore, per Mantieni i frame migliori lo stack. Vedi [Allineare i frame](align-your-frames).

## Impostazioni nel pannello del passo

| Passo | Impostazioni che vedi per prime | Sotto Avanzate |
|---|---|---|
| Alignpoints | Il cursore **Soglia** (da *più punti* a *meno punti*, poi *Soglia · 82 punti* o simile), Distanza min. tra punti (px), Distanza min. dal bordo (px), **Disegna regione** | Il gruppo *Posizionamento dei punti*: Misura della luminosità con Luminosità min. (0–255) e Luminosità max. (0–255), Numero di Alignpoints, Mantieni i punti nel riquadro di scansione, e il gruppo *Immagine di riferimento* con **Carica…** e **Rimuovi** (vedi [Darkframe, Flatfield e immagine di riferimento](calibration)). Vedi [Allineare i frame](align-your-frames) |
| Align | Dimensione riquadro per punto (px), Spostamento max. punto (px) | *Modalità di allineamento* con **Nessun allineamento** e **Scansiona frame**, e le altre impostazioni dell’allineamento: Mostra allineamento, Allinea per baricentro, Soglia di luminosità, Stima rotazione |
| Frame migliori | Le quattro modalità Almeno % della qualità migliore, % migliore dei frame, Frame migliori per punto e Numero di frame migliori, ciascuna con il suo campo, e il grafico della qualità. Vedi [Qualità dei frame e Frame migliori](frame-quality-and-limit) | Nulla |

**Disegna regione**, **Scansiona frame**, *Mantieni i punti nel riquadro di scansione*, *Allinea per baricentro* con la sua *Soglia di luminosità* e *Stima rotazione* sono spiegati in [Allineare i frame](align-your-frames). **Nessun allineamento** è in grigio e contrassegnato **Non ancora disponibile**, come anche *Mostra allineamento*.

## Grafico della qualità

Il passo Frame migliori mostra la qualità dei frame come barre, una barra per frame, il frame più nitido a sinistra e il più sfocato a destra. I frame mantenuti sono arancioni, quelli scartati grigi. Una linea tratteggiata segna il limite: per Almeno % della qualità migliore una linea orizzontale a quella qualità, per le altre modalità una linea verticale dopo l’ultimo frame che resta. Con più frame che pixel, una barra rappresenta più frame. Il grafico segue subito ogni modifica del valore.

## Caselle nel menu Mostra

In questi tre passi **Mostra ▾** in alto a destra nell’immagine contiene: Mostra immagine intera · Mostra regione · Mostra Alignpoints (attivo) · Mostra dati di Align · Mostra elenco dei frame · Mostra grafico della qualità · Mostra prefiltro. **Mostra regione** è bloccato finché non viene disegnata una regione. **Mostra immagine intera**, **Mostra dati di Align** e **Mostra prefiltro** sono **Non ancora disponibili**: si trovano nel menu sotto un’intestazione con questo nome e non si possono scegliere. Le altre sono descritte in [L’area immagine](image-area).

## Barra dei frame

In basso: lo stato (*Caricati*, dopo Align *Allineati*), **Vai al frame**, le frecce per il frame precedente e successivo, un cursore su tutti i frame e la posizione, per esempio `Frame 5 di 10`. Muovendo il cursore l’immagine mostra quel frame. Le frecce sono bloccate al primo e all’ultimo frame. Sulla tastiera i tasti freccia sinistra e destra fanno lo stesso, finché nessun campo ha il focus; **⌘[** e **⌘]** (Windows e Linux: **Ctrl+[** e **Ctrl+]**) lo fanno anche in un campo; sul Mac lo fanno anche **⌥⌘←** e **⌥⌘→** (menu **Vista ▸ Frame precedente** e **Frame successivo**). La barra dei frame c’è solo in Alignpoints, Align e Frame migliori. Nel passo Alignpoints è nascosta mentre è caricata un’immagine di riferimento, perché l’area immagine mostra allora quell’immagine e non un frame.

**Riproduci** accanto alle frecce mostra i frame uno dopo l’altro, come un film; durante la riproduzione il pulsante diventa **Pausa**. **Durata (s)** stabilisce quanto dura un passaggio su tutti i frame: ogni frame resta visibile per la durata divisa per il numero di frame. Il campo parte dalla durata reale della registrazione: per un AVI il numero di frame diviso per la sua frequenza, per un file SER il tempo dal primo all’ultimo frame, per più video le durate sommate (le pause tra l’uno e l’altro non contano). Le immagini singole non hanno un tempo proprio e partono da 25 frame al secondo. Il menu della velocità accanto al cursore riproduce 2×, 5× o 10× più veloce della durata (1× è la durata stessa); si può cambiare durante la riproduzione e resta quando apri un’altra registrazione. Puoi cambiare la durata mentre il film scorre. La riproduzione parte dal frame mostrato e si ferma all’ultimo frame; Riproduci sull’ultimo frame ricomincia dal frame 1. **Pausa** si ferma sul frame mostrato e Riproduci riprende da lì. Il cursore, le frecce, **Vai al frame**, un clic su un altro passo o l’apertura di un’altra registrazione fermano il film. La **barra spaziatrice** fa lo stesso di Riproduci e Pausa, finché nessun campo o pulsante ha il focus. Nessun frame viene mai saltato: se i frame non si caricano veloci quanto chiede la durata, il film va veloce quanto si caricano e dura più del previsto.

## Elenco dei frame e Grafico della qualità

**Mostra elenco dei frame** elenca ogni frame con una spunta; dopo Align il frame migliore è il primo, con la sua qualità in percentuale di quella del frame migliore e, con **Stima rotazione**, l’angolo del frame in gradi. **Seleziona tutti** e **Deseleziona tutti** funzionano, **Svuota elenco** è **Non ancora disponibile**. **Vai al frame migliore** nella scheda (e sotto il grafico della qualità nel passo Frame migliori) mostra il frame migliore e apre il passo Alignpoints, così puoi allineare tutti i frame su di esso; è in grigio finché Align non è stato eseguito. Vedi [Qualità dei frame e Frame migliori](frame-quality-and-limit). **Mostra grafico della qualità** disegna Qualità e Differenza per frame come due linee; prima di Align ti chiede di eseguire Align.

Un termine ti è nuovo? Guarda il [Glossario](glossary).
