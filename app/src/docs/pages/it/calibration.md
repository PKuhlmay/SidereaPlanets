---
title: Darkframe, Flatfield e immagine di riferimento
group: Usare la finestra
order: 4.5
---
# Darkframe, Flatfield e immagine di riferimento

Tre extra facoltativi che rendono il risultato più pulito. Nessuno è necessario per un primo stack. Un termine nuovo? Vedi il [Glossario](glossary).

## Darkframe e Flatfield

Una camera aggiunge a ogni immagine qualcosa che non c’entra con il cielo: hot pixel e un debole bagliore del sensore. E il telescopio non illumina l’immagine in modo uniforme: gli angoli sono più scuri, e la polvere sul sensore proietta piccole ombre. Due immagini di aiuto correggono tutto questo:

- Un **Darkframe** è un’immagine ripresa con l’obiettivo coperto, con le stesse impostazioni della camera (esposizione, guadagno, temperatura) della registrazione. Mostra solo ciò che aggiunge la camera.
- Un **Flatfield** è un’immagine di una superficie illuminata in modo uniforme (uno schermo bianco o una maglietta sulla parte anteriore del telescopio) ripresa con la stessa ottica e la stessa messa a fuoco. Mostra come cala la luce e dove c’è la polvere.

Entrambi si caricano nel passo **Apri**, nel gruppo **Calibrazione**, dopo che una registrazione è aperta. Premi **Carica…** nella riga del Darkframe o del Flatfield e scegli il file. Può essere:

- un’immagine (BMP, JPEG, TIFF, PNG o FITS), oppure
- un video (AVI o SER), o più immagini selezionate insieme. Siderea Planets ne calcola allora la **media** di tutti i frame, che è meno rumorosa di qualsiasi singola immagine.

Il file deve avere le dimensioni e il formato colore della registrazione (stessa larghezza, stessa altezza, e a colori o in grigi come la registrazione). Altrimenti viene rifiutato, e il messaggio indica entrambe le dimensioni. **Sostituisci…** carica un altro file, **Rimuovi** lo toglie di nuovo. Se apri un’altra registrazione, un Darkframe o un Flatfield resta se si adatta alla nuova registrazione e viene scartato se non si adatta.

### Cosa se ne fa

Ogni frame viene corretto nel momento in cui viene letto, in quest’ordine:

1. Il Darkframe viene sottratto dal frame, pixel per pixel. Un pixel non può diventare più scuro del nero.
2. Il frame viene diviso per il Flatfield. Prima, il Flatfield viene **normalizzato**: ogni canale colore viene diviso per la propria media, così la media del Flatfield diventa 1. Il Flatfield uniforma quindi la luce ma non cambia la luminosità complessiva. Dividere ogni colore per la propria media toglie anche una dominante di colore della luce che hai usato per il Flatfield. Dove il Flatfield è molto scuro (un pixel morto, meno di un decimo della sua media), viene trattato come un decimo, così un frame non viene mai amplificato lì.

Il risultato è limitato all’intervallo dal nero al bianco. Il Darkframe **non** viene tolto dal Flatfield: se il tuo Flatfield ha bisogno di un proprio Darkframe, sottrailo prima e carica il Flatfield finito.

I frame corretti sono quelli che vedi nell’area dell’immagine e che usano tutti i passi successivi: Imposta Alignpoints, Align, Mantieni i frame migliori, Stack e i due video **Salva video allineato…** e **Salva video mediato…**. Il file della tua registrazione non viene mai modificato.

Caricare, sostituire o rimuovere un Darkframe o un Flatfield cambia ogni frame, quindi Align, Mantieni i frame migliori, Stack e tutto ciò che segue vengono scartati e devono essere eseguiti di nuovo. Gli Alignpoints restano.

## Immagine di riferimento

Normalmente il frame mostrato quando premi **Imposta Alignpoints** è il riferimento: gli Alignpoints vengono posizionati su di esso, e tutti gli altri frame vengono allineati su di esso. Un’**immagine di riferimento** sostituisce quel frame con un’immagine che carichi. Uso tipico: un’immagine più nitida della stessa registrazione, ad esempio lo stack di un’esecuzione precedente salvato con **Salva immagine** nel passo Stack, così che i frame vengano allineati su un’immagine nitida e non su un singolo frame rumoroso.

Caricala nel passo **Alignpoints**, sotto **Avanzate**, nel gruppo **Immagine di riferimento**. L’immagine di riferimento:

- deve essere un unico file immagine (BMP, JPEG, TIFF, PNG o FITS) con esattamente la larghezza, l’altezza e il formato colore della registrazione;
- viene usata così com’è: un Darkframe e un Flatfield non vengono applicati ad essa, perché è un’immagine finita;
- viene mostrata nell’area dell’immagine nel passo Alignpoints (e nel passo Stack finché non c’è uno stack) con l’etichetta *Immagine di riferimento*, al posto di un frame; la barra dei frame non viene mostrata nel passo Alignpoints finché è presente;
- è il punto in cui **Imposta Alignpoints** posiziona gli Alignpoints, qualunque frame fosse mostrato;
- è ciò su cui **Align**, **Stack**, **Salva video allineato…** e **Salva video mediato…** allineano tutti i frame. Lo stack si trova dove sta il pianeta nell’immagine di riferimento, e **Uniforma la luminosità dei frame** livella i frame alla luminosità dell’immagine di riferimento;
- con **Derotazione delle immagini** attiva, vale come ripresa a metà della registrazione, l’ora a cui tutti i frame vengono ruotati. Il pianeta viene misurato su di essa.

Caricare o rimuovere un’immagine di riferimento scarta gli Alignpoints e tutto ciò che si basa su di essi (Align, Mantieni i frame migliori, Stack e i passi successivi): i punti erano stati impostati sul vecchio riferimento. Imposta Alignpoints deve essere eseguito di nuovo.

## File di progetto

Un progetto ricorda i file del Darkframe, del Flatfield e dell’immagine di riferimento (i loro percorsi, non le immagini). Quando apri il progetto, Siderea Planets li carica di nuovo; un file che è stato spostato o eliminato viene nominato nella barra di stato e saltato, e il resto del progetto si apre. Vedi [Salvare ed esportare](save-and-export).
