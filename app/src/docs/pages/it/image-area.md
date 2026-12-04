---
title: L’area immagine
group: Usare la finestra
order: 4
---
# L’area immagine

L’immagine sta su uno sfondo scuro al centro della finestra. Mostra il frame su cui ti trovi (passi Alignpoints, Align, Frame migliori e, finché lo stack non esiste, Stack), l’immagine dello stack (Stack, dopo Stack) e l’immagine resa nitida (Wavelets e Salva). In alto a sinistra un’etichetta dice di quale si tratta: *Frame 3 di 10*, *Stack di 8 frame* o *Stack nitido*. Prima che una registrazione sia aperta l’area dice *Seleziona una registrazione oppure trascina qui un video o delle immagini*; quando non c’è ancora nulla da mostrare dice *Ancora nessuna immagine da mostrare*.

## Menu Mostra

Sul Mac le stesse caselle di spunta si trovano nella barra dei menu sotto **Vista ▸ Mostra immagine**.

**Mostra ▾** in alto a destra nell’immagine contiene le caselle che decidono che cosa viene mostrato sull’immagine. Quali contiene dipende dal passo:

| Passi | Caselle |
|---|---|
| Alignpoints, Align, Frame migliori | Mostra immagine intera · Mostra regione · Mostra Alignpoints (attivo) · Mostra dati di Align · Mostra elenco dei frame · Mostra grafico della qualità · Mostra prefiltro |
| Stack | Mostra immagine intera · Mostra Alignpoints · Mostra grafico dello Stack · Mostra elenco dello Stack |
| Wavelets, Salva | Mostra immagine intera · Mostra Alignpoints · Mostra Preview Area |
| Apri | Nessun menu |

**Mostra immagine intera**, **Mostra dati di Align**, **Mostra prefiltro**, **Mostra grafico dello Stack** e **Mostra elenco dello Stack** sono **Non ancora disponibili**: si trovano in fondo al menu sotto un’intestazione con questo nome e non si possono scegliere. **Mostra regione** è bloccato finché non hai disegnato una regione.

Nel passo Wavelets **Regola ›** sta a sinistra di **Mostra ▾**. Nasconde e mostra il pannello Regolazioni a destra; l’immagine usa allora lo spazio che si libera.

## Zoom e spostamento

| Azione | Come |
|---|---|
| Zoom | Rotella del mouse, oppure **−** e **+** nella barra dello zoom. La rotella ingrandisce attorno al puntatore. Sul Mac: pizzica sul trackpad, oppure tieni premuto **⌥** o **⌘** e scorri, per ingrandire attorno alle dita o al puntatore; **⌘+** e **⌘-** nel menu **Vista** (Windows e Linux: **Ctrl+più** e **Ctrl+meno**) ingrandiscono attorno al centro. Una rotella del mouse senza tasto non fa zoom sul Mac |
| Spostamento | Trascina l’immagine. Sul Mac la scorri anche con due dita |
| Adatta | **Adatta** nella barra dello zoom mostra l’immagine intera (**⌘0**, Windows e Linux **Ctrl+0**) |
| 100% | Fai clic sulla scala nella barra dello zoom (**⌘1**, Windows e Linux **Ctrl+1**). Mostra lo zoom in percentuale dei pixel dell’immagine |
| Adatta o 100% | Fai doppio clic sull’immagine (doppio tocco con un dito sul trackpad): dalla vista adattata ingrandisce al 100% attorno al puntatore, da qualsiasi altro zoom adatta di nuovo l’immagine. Non mentre disegni una regione o modifichi il rettangolo di ritaglio |

Il puntatore mostra che cosa fa un trascinamento: una mano aperta sull’immagine (chiusa mentre la sposti), un mirino mentre disegni una regione o un rettangolo di ritaglio, e la freccia di ridimensionamento del bordo o dell’angolo sotto il puntatore sul rettangolo di ritaglio. Dove non c’è un’immagine il puntatore resta una freccia.

Una registrazione si apre adattata e segue le dimensioni della finestra finché non fai zoom o non la sposti (un clic sull’immagine senza trascinare non conta). Ogni volta che passi a un altro passo l’immagine viene adattata di nuovo, perché lo spazio attorno cambia da un passo all’altro. Oltre il 200% i singoli pixel vengono mostrati come quadrati.

## Immagini riflesse e ruotate

Con **Rifletti e ruota** (pannello Regolazioni) i passi Wavelets e Salva mostrano l’immagine specchiata e ruotata come verrà salvata; un angolo libero ingrandisce la tela, con angoli neri a meno che **Ritaglia per adattare** sia attivo, e l’immagine si adatta di nuovo all’area. I segni che appartengono allo stack, gli Alignpoints e la Preview Area, non vengono disegnati su una simile immagine. **Prima/Dopo** e **Vista confronto** mostrano lo stack riflesso e ruotato allo stesso modo. **Ridimensiona immagine** non cambia l’immagine nell’area, vedi [Colore e toni](color-and-tones).

## Prima e dopo

Nei passi Wavelets e Salva la barra dello zoom ha un interruttore **Prima/Dopo**. Nella posizione *Prima* la finestra mostra lo stack com’era prima della nitidezza; torna indietro per vedere l’immagine resa nitida. Le due viste differiscono non appena hai premuto **Aggiorna anteprima** o **Applica tutto**. Per vederle entrambe insieme premi **Vista confronto** nel pannello Regolazioni: un divisore divide l’immagine, con lo stack a sinistra e il risultato a destra, vedi [Colore e toni](color-and-tones). Premendo **Prima/Dopo** il confronto termina.

## Segni sull’immagine

| Segno | Quando |
|---|---|
| Punti rossi | Alignpoints dopo Imposta Alignpoints, con **Mostra Alignpoints** nel menu Mostra |
| Anelli gialli con un tratto verde | Alignpoints dopo Mantieni i frame migliori, con **Mostra Alignpoints** (Stack, Wavelets, Salva). Il tratto mostra lo spostamento del punto, ingrandito |
| Quadrato arancione tratteggiato | La Preview Area nei passi Wavelets e Salva, con **Mostra Preview Area**. La sua dimensione deriva da **Impostazioni ▸ Preview Area** |

I segni si spostano e si ingrandiscono con l’immagine.

## Schede sopra l’immagine

Elenco dei frame, Grafico della qualità e Alignpoints usati per lo stacking sono piccole schede nell’angolo in alto a destra dell’immagine, sotto il pulsante **Mostra ▾**, una sotto l’altra. Una scheda viene mostrata finché la sua casella di spunta nel menu Mostra è attiva. La croce nella scheda toglie la spunta. Le schede non si possono spostare.

## Posizione

Nei passi Wavelets e Salva la barra di stato mostra il pixel sotto il puntatore, per esempio `X=200 Y=201 Stack=10`.
