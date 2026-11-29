---
title: Allineare i frame
group: Usare la finestra
order: 5.1
---
# Allineare i frame

Un pianeta oscilla da un frame all’altro: l’aria lo fa ballare, la montatura va alla deriva. **Imposta Alignpoints** e **Align** scoprono di quanto si è spostato ogni frame e quanto è nitido. Un termine nuovo? Vedi il [Glossario](glossary). Le pagine successive lo usano per scegliere i frame migliori e sommarli nello stack.

## Passo dopo passo

1. [Selezionare una registrazione](select-a-recording). Il primo frame compare nell’area dell’immagine e si apre il passo *Alignpoints*.
2. Vai a un frame nitido che mostri bene il pianeta, con **Vai al frame** o con il cursore in basso. Questo frame è il riferimento per tutti gli altri. Dopo un primo Align, **Vai al frame migliore** ti porta al più nitido, vedi [Qualità dei frame e Frame migliori](frame-quality-and-limit). Al posto di un frame puoi caricare un’**immagine di riferimento**, vedi [Darkframe, Flatfield e immagine di riferimento](calibration).
3. Premi **Imposta Alignpoints**. Sul pianeta compaiono dei punti rossi, e l’etichetta del cursore Soglia dice *Soglia · 82 punti* o simile. Si apre il passo *Align*.
4. Facoltativo: apri di nuovo il passo *Alignpoints* e sposta il cursore **Soglia** verso *meno punti* per tenere meno punti, più stabili, o verso *più punti* per tenerne di più. Altro a riguardo sotto *Alignpoints* più avanti.
5. Facoltativo: prima di **Imposta Alignpoints**, premi **Disegna regione** nel passo *Alignpoints* e trascina un rettangolo sull’immagine, per allineare su una sola area. I punti finiscono allora dentro il rettangolo. Altro a riguardo sotto *Regione di interesse* più avanti.
6. Facoltativo: sotto **Avanzate** nel passo *Align*, premi **Scansiona frame** e trascina un rettangolo attorno al pianeta, se una luna, una stella luminosa o il bordo del frame sviano la ricerca. Vedi *Scansiona frame* più avanti. Attiva **Stima rotazione** se i frame ruotano lentamente durante la registrazione, vedi *Stima della rotazione* più avanti.
7. Premi **Align**. La barra di stato mostra *Allineamento del frame: n* e l’avanzamento, lo mostra anche il titolo della finestra (`Siderea Planets · Align 40%`). **Annulla** interrompe, **Pausa** sospende e diventa **Riprendi**.
8. Quando compare *Allineamento terminato*, si apre il passo *Frame migliori*: [Qualità dei frame e Frame migliori](frame-quality-and-limit).

## Allineare di nuovo

**Imposta Alignpoints** e **Align** restano disponibili anche dopo l’esecuzione, e anche dopo Frame migliori, Stack e Wavelets. Usali per provare altri punti, una regione di interesse o un’altra dimensione del riquadro senza riaprire la registrazione.

Fai clic sul passo *Alignpoints* o *Align* nella barra dei passi; il pannello offre allora **Imposta di nuovo Alignpoints** o **Align di nuovo**, con la nota *Se lo esegui di nuovo, i risultati dei passi successivi vengono scartati.* Eseguirli fa ripartire l’allineamento da capo. Tutto ciò che si basava sul vecchio allineamento viene scartato subito, così nessuna vecchia immagine resta sullo schermo e **Salva immagine** non può scriverne una:

- la qualità dei frame e la scelta dei frame di Frame migliori (tutti i frame vengono controllati di nuovo),
- lo stack e l’immagine resa nitida,
- la regolazione di colore e tono che veniva mostrata su di essi,
- i passi Frame migliori, Stack, Wavelets e Salva si bloccano di nuovo, e si apre il passo successivo da eseguire (dopo Imposta Alignpoints è Align, dopo Align è Frame migliori).

Esegui poi di nuovo Mantieni i frame migliori e Stack. I valori dei cursori, le impostazioni delle Wavelets e l’immagine memorizzata restano come sono. Se annulli **Align**, anche il vecchio allineamento è perso: i punti sono ancora impostati, ma Align deve essere eseguito di nuovo.

## Alignpoints

Un Alignpoint è un punto sul frame di riferimento che Siderea Planets cerca in ogni altro frame. Un punto è un piccolo quadrato (la *Dimensione riquadro per punto*); il programma cerca lo stesso motivo attorno a esso, fino a una distanza pari allo *Spostamento max. punto*, e trova la posizione con la precisione di una frazione di pixel. Molti punti sul pianeta mostrano anche come l’aria deforma l’immagine, non solo come la sposta.

I punti vengono posizionati sulle parti luminose e ricche di dettagli. Un bordo dritto è un punto poco adatto, perché il motivo può scorrere lungo di esso; un angolo o una macchia è un buon punto.

| Impostazione | Cosa fa | Predefinito |
|---|---|---|
| Distanza min. tra punti (px) | I punti restano a questa distanza l’uno dall’altro. Siderea Planets vi aggiunge lo *Spostamento max. punto*, così le aree di ricerca di due punti non si sovrappongono mai: con i valori predefiniti, 35 pixel | 30 |
| Distanza min. dal bordo (px) | Nessun punto vicino al bordo del frame (o della regione) | 20 |
| Misura della luminosità | Quale pixel decide se un punto è abbastanza luminoso: **Predefinito** (il centro), **Area 3×3** (la media di 3 per 3 pixel), **Valore minimo del pixel** (il più scuro tra essi) | Predefinito |
| Luminosità min. (0–255), Luminosità max. (0–255) | Solo i punti con una luminosità compresa tra questi valori ricevono un Alignpoint. Il cielo scuro e le zone bruciate restano liberi | 30, 230 |
| Soglia | Scarta i punti più deboli. Spostala a sinistra per più punti, a destra per meno. Il cursore va da 0 fino al numero di punti trovati; dopo Imposta Alignpoints si trova a circa un decimo | circa il 10% |
| Numero di Alignpoints | Quanti punti sono in uso. Solo visualizzato, non si può digitare | |
| Dimensione riquadro per punto (px) | Lato del quadrato attorno a ogni punto, in pixel | 30 |
| Spostamento max. punto (px) | Di quanto può spostarsi un punto tra il frame di riferimento e un altro frame, in pixel | 5 |

Soglia, Distanza min. tra punti e Distanza min. dal bordo si trovano nel passo *Alignpoints*; Misura della luminosità, Luminosità min., Luminosità max. e Numero di Alignpoints si trovano lì sotto **Avanzate**, nel gruppo *Posizionamento dei punti*. Dimensione riquadro per punto e Spostamento max. punto si trovano nel passo *Align*.

Imposta Alignpoints legge queste impostazioni quando lo premi, e Align rilegge *Dimensione riquadro per punto* e *Spostamento max. punto*. Se cambi un’impostazione che riguarda i punti, premi **Imposta di nuovo Alignpoints** prima di premere **Align**.

> **Frame che vanno alla deriva.** Un frame può trovarsi fino a circa 64 pixel dal riferimento. Siderea Planets trova prima questa deriva su un’immagine ridotta dell’intero frame, e solo dopo cerca i punti entro lo *Spostamento max. punto* da essa. Perciò i punti devono spostarsi al massimo di 5 pixel, per quanto l’intera immagine sia andata alla deriva.

## Allineare per baricentro

Se il pianeta salta più di circa 64 pixel tra un frame e l’altro (seeing forte, una montatura che non insegue bene), la ricerca descritta sopra lo perde. **Allinea per baricentro** sotto **Avanzate** nel passo *Align* trova la deriva in un altro modo: dal centro della luminosità del pianeta, come il centro di una moneta luminosa su un tavolo scuro. Funziona per quanto lontano si sposti il pianeta, purché resti intero nel frame. I punti cercano poi entro lo *Spostamento max. punto* da quel centro, come prima.

1. Nel passo *Align*, apri **Avanzate** e attiva **Allinea per baricentro**.
2. **Soglia di luminosità** (0–255, 20 per cominciare): i pixel fino a questa luminosità non contano, così il cielo scuro e il suo rumore non spostano il centro verso la metà del frame. Alzala se una luna o un bordo luminoso sviano il pianeta; tienila sotto il bordo debole del pianeta.
3. Premi **Align** (oppure **Align di nuovo**). Stack usa la stessa impostazione quando allinea i frame.

- Usalo per un pianeta intero su cielo scuro. Per la Luna, o per il Sole in primo piano con la superficie che riempie il frame, lascialo disattivato: non c’è un centro da seguire, e la ricerca trova la deriva dai dettagli.
- Il centro viene misurato nell’intero frame, anche quando è disegnata una regione: la regione resta dov’è, mentre il pianeta può uscirne.
- Se nessun pixel è più luminoso della soglia, Siderea Planets ricade sulla ricerca sull’immagine ridotta.

## Regione di interesse

Non tutto ciò che sta nel frame è il pianeta: una luna al bordo, un bordo scuro, hot pixel. **Disegna regione** ti permette di disegnare un rettangolo su cui si basa l’allineamento. Il rettangolo si chiama regione di interesse.

1. Nel passo *Alignpoints*, premi **Disegna regione**. Il pulsante resta premuto e il puntatore diventa una croce.
2. Trascina un rettangolo sull’immagine, attorno al pianeta con un po’ di cielo intorno. Un trascinamento lungo solo pochi pixel non viene preso come regione.
3. Il rettangolo resta nell’immagine come linea tratteggiata. **Mostra regione** nel menu **Mostra ▾** lo mostra o lo nasconde. Disegna di nuovo per sostituirlo.
4. Per tornare all’intero frame, premi **Disegna regione** due volte: una per iniziare a disegnare, un’altra per rimuovere la regione.
5. Premi **Imposta Alignpoints** (oppure **Imposta di nuovo Alignpoints**) nel passo *Alignpoints*.

- Imposta Alignpoints posiziona i punti solo dentro il rettangolo. La *Distanza min. dal bordo* si conta dai bordi del rettangolo.
- La deriva tra i frame viene misurata solo dentro il rettangolo, così ciò che sta fuori non sposta il risultato.
- La regione si può cambiare solo prima di **Align**. Se è più piccola del doppio della *Distanza min. dal bordo*, non c’è spazio per un punto e Imposta Alignpoints lo segnala.

Senza un rettangolo conta l’intero frame.

## Scansiona frame

Prima di cercare gli Alignpoints, Align scopre di quanto è andato alla deriva l’intero frame. Lo fa confrontando il frame con il frame di riferimento; con **Allinea per baricentro** usa invece il centro della luminosità. Una luna o una stella luminosa accanto al pianeta che non si muove con esso sposta questa ricerca. **Scansiona frame** limita la ricerca a un rettangolo, il *riquadro di scansione*.

1. Apri il passo *Align* (è il passo dopo *Alignpoints*), poi **Avanzate**. Sotto *Modalità di allineamento*, premi **Scansiona frame**. Il pulsante resta premuto e il puntatore diventa una croce.
2. Trascina un rettangolo sull’immagine: attorno al pianeta, con spazio perché possa muoversi, ma senza la luna o la stella. Un trascinamento lungo solo pochi pixel non viene preso.
3. Il rettangolo resta nell’immagine come linea a puntini (la regione di interesse è tratteggiata). Per rimuoverlo, premi di nuovo **Scansiona frame**; premilo due volte per smettere di disegnare.
4. Premi **Align**. Stack usa lo stesso riquadro di scansione quando allinea i frame.

- Solo la ricerca della deriva dell’intero frame guarda dentro il riquadro di scansione. Gli Alignpoints possono trovarsi ovunque; vengono cercati attorno al punto indicato dalla deriva.
- Con un riquadro di scansione la *regione di interesse* non decide più dove si cerca la deriva. La regione decide ancora dove **Imposta Alignpoints** posiziona i punti.
- Con **Allinea per baricentro** contano per il centro solo i pixel dentro il riquadro di scansione.
- Il riquadro di scansione si può cambiare solo prima di **Align**, come la regione. Non viene salvato nel file di progetto.

**Mantieni i punti nel riquadro di scansione** si trova nel passo *Alignpoints*, sotto **Avanzate**, nel gruppo *Posizionamento dei punti*. Quando è attivo, restano in uso solo gli Alignpoints dentro il riquadro di scansione; gli altri vengono scartati, come se il cursore **Soglia** li avesse tolti. Ha effetto subito, finché il passo *Alignpoints* è l’ultimo eseguito: quando disegni o rimuovi il riquadro di scansione, e quando attivi o disattivi la casella. Dopo **Align** i punti sono fissi. Se dentro non resta nessun punto, la barra di stato lo dice. Senza riquadro di scansione la casella non cambia nulla.

## Stima della rotazione

Su alcune montature l’immagine ruota lentamente durante una lunga registrazione, perché la montatura non segue la rotazione del cielo. I punti lontani dal centro si spostano allora più dello *Spostamento max. punto*, anche se il centro si muove appena, e vanno persi. Con **Stima rotazione** (passo *Align*, **Avanzate**) Align cerca questa rotazione in ogni frame e la segue.

1. Attiva **Stima rotazione**.
2. Premi **Align** (oppure **Align di nuovo**). Stack usa la stessa impostazione.

Cosa fa per ogni frame:

- Calcola l’angolo di cui i punti nel loro insieme sono ruotati attorno al loro centro, e lo spostamento in quel centro.
- Cerca di nuovo i punti nei luoghi indicati da quell’angolo, così i punti al bordo dell’immagine vengono ritrovati.
- Misura la *Differenza* e i trattini verdi dopo Mantieni i frame migliori rispetto a quella rotazione: mostrano la deformazione dell’immagine, non la rotazione stessa.
- Stack e **Salva video allineato** ruotano il frame all’indietro di quell’angolo insieme allo spostamento.

L’angolo di ogni frame si trova nell’**Elenco dei frame** (**Mostra elenco dei frame**), in gradi, positivo in senso orario. Quando Align ha finito, la barra di stato indica l’intervallo: *Allineamento terminato · rotazione di campo da -0,40° a 1,20°*. Se gli angoli restano sotto 0,05°, dice *nessuna rotazione di campo trovata*; la registrazione si è solo spostata. Con meno di tre punti per ricavare l’angolo, un frame non ha un angolo.

- Questa è la rotazione dell’intera immagine, non la rotazione del pianeta su se stesso; per quella vedi *Derotazione delle immagini* in [Il passo Stack](step-stack).
- Ogni frame riceve il proprio angolo; non vengono uniformati lungo la registrazione.
- Va bene per rotazioni di pochi gradi al massimo. Richiede più tempo per frame, fino a circa tre volte tanto.
- Lasciala disattivata per una registrazione che non ruota; gli angoli mostrano allora solo rumore.

## Cosa ti dà Align

Per ogni frame Align misura, e mostra nell’Elenco dei frame e nel Grafico della qualità (**Mostra elenco dei frame** e **Mostra grafico della qualità** nel menu **Mostra ▾**):

- **Qualità**: quanto è nitido il frame, vedi [Qualità dei frame e Frame migliori](frame-quality-and-limit).
- **Differenza**: di quanto i punti si spostano l’uno rispetto all’altro, in pixel. Un valore basso significa che il frame è stato solo spostato; un valore alto significa che l’immagine è stata deformata.
- **Rotazione**, con **Stima rotazione** attiva: l’angolo di cui il frame è ruotato rispetto al frame di riferimento, in gradi, vedi sopra.

Dietro entrambi c’è lo spostamento dell’intero frame. È il valore mediano di tutti i punti, quindi pochi punti inseguiti male non contano.

Un punto che non è stato trovato in un frame (il motivo è sparito, o il frame è troppo piccolo) viene escluso per quel frame. I frame di dimensioni diverse dal riferimento non vengono inseguiti affatto.
