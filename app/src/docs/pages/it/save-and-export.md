---
title: Salvare ed esportare
group: Risultati
order: 8
---
# Salvare ed esportare

Premi **Salva immagine** per scrivere un risultato in un file. È il pulsante del passo *Salva* (l’immagine resa nitida). Per l’immagine dello stack, fai clic sul passo *Stack* nella barra dei passi quando lo stack è pronto: **Salva immagine** si trova allora sotto il risultato. Il dialogo dei file è quello del tuo sistema operativo. **⌘S** (Windows e Linux: **Ctrl+S**) fa lo stesso senza l’elenco: salva nel tipo di file scelto per ultimo, all’inizio *TIFF (16 bit)*.

Nel passo *Salva* il file ha l’aspetto dell’immagine nella finestra: i valori di RGB Align, Miscelazione colori, RGB Balance, Histogram, Gamma e Contrasto/Luminosità vengono applicati all’immagine resa nitida prima che venga scritta, a piena precisione (non dall’immagine a 8 bit sullo schermo). Con tutti ai valori iniziali l’immagine resa nitida viene scritta senza modifiche. Il passo *Stack* salva lo stack senza questi valori. L’immagine resa nitida è il risultato di **Applica tutto**. Non devi eseguirlo prima di salvare: vedi sotto.

## Scegliere il formato

Premendo **Salva immagine** si apre prima un breve elenco di tipi di file, come *TIFF (16 bit) · .tif…*: sette per l’immagine dello stack (passo Stack), cinque per l’immagine resa nitida (passo Salva). Scegline uno e si apre il dialogo dei file del tuo sistema operativo per quel tipo. È il tipo di file a decidere il formato, non l’estensione che digiti: se l’estensione non corrisponde, Siderea Planets la sostituisce. Il dialogo propone il nome della tua registrazione e si apre nella sua cartella.

L’elenco mostra i tipi in quest’ordine:

| Tipo di file | Estensione | Che cosa scrive | Passo Stack | Passo Salva |
|---|---|---|---|---|
| BMP (8 bit) | .bmp | 8 bit per canale | Offerto | Offerto |
| JPEG (8 bit) | .jpg | 8 bit per canale, con perdita | Offerto | Offerto |
| FITS (16 bit) | .fit | intero a 16 bit | Offerto | Offerto |
| FITS (32 bit) | .fit | intero a 32 bit | Offerto | Non offerto |
| TIFF (16 bit) | .tif | 16 bit per canale, non compresso | Offerto | Offerto |
| PNG (16 bit) | .png | 16 bit per canale | Offerto | Offerto |
| FITS (32 bit float) | .fit | virgola mobile a 32 bit | Offerto | Non offerto |

- **Per l’elaborazione successiva** in altri programmi scegli TIFF o PNG (16 bit), oppure FITS se il programma si aspetta file astronomici. Conservano le sfumature fini di tono che la nitidezza produce.
- **Per condividere** scegli JPEG. È più piccolo, ma perde un po’ di dettaglio.
- Il nero è il valore più basso e il bianco il valore più alto del formato, quindi un file a 16 bit usa l’intero intervallo da 0 a 65535.
- **Salva immagine** nel passo Salva scrive ciò che producono le impostazioni attuali. Il passo si può aprire non appena lo stack esiste. Se hai mosso un cursore, cambiato un valore di un livello, attivato o disattivato **Colore** o **Nitidezza solo sulla luminosità**, creato un nuovo **Stack**, oppure non hai ancora premuto **Applica tutto**, Siderea Planets esegue prima **Applica tutto** con i valori attuali e poi salva. Quell’esecuzione mostra l’avanzamento come ogni altra e si può annullare con **Annulla**; se la annulli, o fallisce, non viene salvato nulla e la barra di stato lo dice. Se nulla è cambiato dall’ultimo **Applica tutto**, il file viene scritto subito. Cambiare la Preview Area non avvia un nuovo **Applica tutto**, perché decide solo che cosa mostra l’anteprima. Le schede di colore e tono (RGB Align, Miscelazione colori, RGB Balance, Histogram, Gamma, Contrasto/Luminosità) vengono applicate quando il file viene scritto, quindi non richiedono mai un nuovo **Applica tutto**. **Aggiorna anteprima** cambia solo la Preview Area e non viene salvato.
- Un’immagine a colori viene scritta con i suoi tre canali in un solo file. Un singolo file FITS li contiene come tre piani (rosso, verde, blu). Le immagini in bianco e nero restano a un solo canale.

> Un file esistente con lo stesso nome viene sostituito solo quando il nuovo file è stato scritto per intero. Se il salvataggio fallisce, il vecchio file resta com’era.

## Riflettere, ruotare e ridimensionare prima di salvare

**Rifletti e ruota** e **Ridimensiona immagine** nel pannello Regolazioni del passo Wavelets cambiano l’immagine che **Salva immagine** scrive, per ogni tipo di file dei passi *Wavelets* e *Salva*. Per le schede vedi [Colore e toni](color-and-tones). L’immagine attraversa queste fasi in quest’ordine:

1. **Applica tutto** e le schede di colore e tono (l’immagine resa nitida come la vedi)
2. **Rifletti e ruota** (l’area immagine mostra subito il risultato)
3. **Ritaglia** (il rettangolo viene impostato sull’immagine riflessa e ruotata, quindi è esattamente ciò che vedi)
4. **Ridimensiona immagine** (l’ultimissima fase: scala ciò che resta dopo il ritaglio; l’area immagine non la mostra, la scheda e il passo Salva indicano la dimensione)

Il passo Salva indica la dimensione del file prima di salvare: *L’immagine viene salvata a 300 × 400 px.* L’immagine dello stack salvata dal passo *Stack* viene sempre scritta così com’è.

## Ritagliare prima di salvare

Usa **Ritaglia** per salvare solo una parte dell’immagine resa nitida, per esempio un pianeta al centro di un bordo scuro, in una forma adatta alla stampa o alla pubblicazione. Il ritaglio funziona per ogni tipo di file di **Salva immagine** nei passi *Wavelets* e *Salva*.

Apri lo strumento di ritaglio in uno di due modi: premi **Ritaglia** nel pannello Regolazioni del passo Wavelets, oppure premi **Ritaglia…** nel passo Salva sopra **Salva immagine**. È lo stesso strumento. Un rettangolo appare sull’immagine, con tutto ciò che sta fuori attenuato, e la scheda **Ritaglia** compare in alto a destra.

- **Formato** è **Libero**, **1:1**, **3:2** o **4:3**. Con un formato fisso il rettangolo mantiene la sua forma mentre lo trascini. Resta orizzontale (più largo che alto) o verticale (più alto che largo), com’è; per cambiarlo, disegna un nuovo rettangolo trascinando nell’altro senso. Scegliendo un altro formato il rettangolo cambia forma attorno al suo centro.
- **Sposta** il rettangolo trascinandolo all’interno e **ridimensionalo** con i piccoli quadrati sui bordi e sugli angoli. Non può uscire dall’immagine e non può essere più piccolo di 8 × 8 pixel. Trascinando fuori dal rettangolo se ne disegna uno nuovo.
- Una **piccola croce** segna il centro del rettangolo, e sottili linee lo dividono in terzi, per aiutarti ad allineare il pianeta.
- La **dimensione** in pixel (larghezza × altezza) appare nell’angolo del rettangolo e nella scheda.
- **Vista confronto** viene disattivata mentre lo strumento di ritaglio è aperto, perché il rettangolo è impostato su una sola immagine; premila di nuovo dopo **Fatto** o **Annulla**.
- **Reimposta** riporta l’immagine intera (il trascinamento successivo disegna un nuovo rettangolo). **Annulla**, o la croce della scheda, chiude lo strumento e scarta le tue modifiche. **Fatto** mantiene il rettangolo.

Dopo **Fatto** l’immagine mostra il rettangolo con l’esterno attenuato, e il passo Salva dice *Viene salvato solo 800 × 600 px.* **Rimuovi ritaglio** lo toglie di nuovo. **Salva immagine** scrive allora solo ciò che sta dentro il rettangolo, a piena precisione e con i valori di colore e tono applicati; il rettangolo non viene reso più piccolo né scalato. Il rettangolo è impostato sull’immagine dopo **Rifletti e ruota** (vedi sopra), quindi riflettere o ruotare l’immagine lo rimuove, e **Ridimensiona immagine** scala ciò che sta al suo interno. Il rettangolo appartiene all’immagine dello stack: un nuovo **Stack**, o un’altra registrazione, lo rimuove. Non viene memorizzato in un file di progetto. L’immagine dello stack salvata dal passo *Stack* viene sempre scritta intera.

## Inviare a Siderea (Mac)

Sul Mac, **Salva immagine** può inviare ogni immagine salvata all’app Siderea, così la guardi su iPhone e iPad in **Siderea Viewer**. Attivalo con la casella **Invia a Siderea durante il salvataggio** nel gruppo **Siderea** del passo *Salva*; la scelta viene ricordata. Vale per ogni **Salva immagine**, per tutti i tipi di file, e anche nel passo *Stack*. Il gruppo c’è solo sul Mac.

Siderea Planets scrive nella cartella *Siderea* di iCloud Drive, quella che usa anche Siderea Stack; iCloud Drive porta poi i file sui tuoi dispositivi. Apri Siderea Stack una volta perché la cartella esista. Finché manca, la casella è disattivata e il gruppo lo dice.

Ogni registrazione ottiene nel viewer un progetto proprio, che prende il nome dalla registrazione con *· Planets* alla fine, così non si mescola mai con un progetto di Siderea Stack con lo stesso nome. A ogni invio nel progetto entra un’anteprima dell’immagine: l’immagine esattamente come salvata (con i valori di colore e tono, riflessione e rotazione, ritaglio e ridimensionamento), di al massimo 2048 pixel sul lato lungo. Per i tre tipi di file FITS viene inviato per intero anche il file FITS salvato. Se salvi di nuovo con lo stesso nome di file, l’immagine sostituisce quella vecchia nel progetto e riappare se l’avevi nascosta nel viewer.

Un invio che fallisce non fa mai fallire il salvataggio: il file viene scritto per primo, poi la barra di stato dice *Salvato JUPITER.tif · inviato a Siderea* oppure *Salvato JUPITER.tif · invio a Siderea non riuscito:* con il motivo. Siderea Planets non coordina la scrittura con il viewer: un’immagine che hai rimosso nel viewer può tornare se iCloud Drive non aveva ancora consegnato la rimozione al tuo Mac quando salvi di nuovo.

## Uscire con un risultato non salvato

L’immagine dello stack e quella resa nitida non fanno parte di un file di progetto, e chiudere l’app non le scrive. Aprire un’altra registrazione o un altro progetto, iniziare un nuovo progetto (**Nuovo progetto**), chiudere la finestra (il pulsante di chiusura, **Alt+F4**, o **⌘W** sul Mac) e uscire chiedono quindi *Scartare il risultato non salvato?* quando lo stack, o l’immagine resa nitida dopo **Applica tutto**, non è stato scritto in un file con **Salva immagine**. **Annulla** (il valore predefinito, anche Esc) lascia tutto com’è; **Scarta e apri**, **Scarta e ricomincia**, **Scarta e chiudi** o **Scarta ed esci** prosegue e il risultato è perso. Non c’è alcuna domanda quando non è ancora stato fatto nessuno stack, quando lo stack è stato salvato e dopo non è stato reso nitido nulla, o quando l’immagine resa nitida è stata salvata. La domanda considera solo ciò che è mostrato nella finestra: un file di progetto riporta la registrazione e le impostazioni, non le immagini.

Ogni finestra chiede del proprio risultato: chiudere una finestra riguarda solo ciò che contiene. **Esci** lo chiede in ogni finestra che contiene un risultato non salvato, una dopo l’altra; **Annulla** in una qualsiasi ferma l’uscita (vedi [Menu e impostazioni](menus-and-settings)).

## Salvare un progetto

Un progetto ricorda la tua sessione: la registrazione e le impostazioni dei passi (impostazioni degli Alignpoints, opzioni di stacking, livelli Wavelets, colore) e i file del Darkframe, del Flatfield e dell’immagine di riferimento, vedi [Darkframe, Flatfield e immagine di riferimento](calibration). Salvalo con **Salva progetto…** nella barra degli strumenti e riaprilo più tardi con **Apri progetto…**. Entrambi i pulsanti sono a destra dei menu; **Salva progetto…** è bloccato finché non c’è una registrazione aperta, ed entrambi sono bloccati mentre un calcolo è in corso. I file di progetto terminano con `.sidereaplanets`. Un doppio clic su un file di progetto lo apre (Mac: Finder; Windows e Linux: il gestore di file, dopo l’installazione con il programma di installazione o il pacchetto), e lo apre anche rilasciarlo sulla finestra. Se Siderea Planets è già in esecuzione su Windows o Linux, il progetto si apre nella finestra in cui hai lavorato per ultima se non ha ancora una registrazione, altrimenti in una nuova finestra.

Quando apri un progetto e un file di registrazione è stato spostato o eliminato, Siderea Planets ti dice quale file manca. Le immagini non sono memorizzate nel progetto; Align e Stack vengono eseguiti di nuovo sulla registrazione. Un Darkframe, un Flatfield o un’immagine di riferimento il cui file è stato spostato o eliminato viene nominato nella barra di stato e lasciato fuori. Il passo Wavelets resta bloccato finché Stack non è stato eseguito, quindi i valori dei livelli del progetto vengono conservati per quella prima immagine dello stack, anche quando **Mantieni i valori dei livelli per un nuovo stack** è disattivato; li rivedi non appena il passo Wavelets si apre. Una seconda immagine dello stack riporta i livelli ai valori iniziali, come di consueto.

## Schemi Wavelet

**Salva schema…** e **Carica schema…** nel passo Wavelets (sotto **Avanzate**) memorizzano le impostazioni dei sei livelli in un piccolo file di schema Wavelet con l’estensione `.rwv`. Caricalo di nuovo per riavere gli stessi valori dei livelli.

## Video allineati e mediati

Nel passo Stack, sotto **Avanzate**, il gruppo **Crea AVI** ha due pulsanti, **Salva video allineato…** e **Salva video mediato…**. Entrambi richiedono che il passo Align sia completato e usano gli Alignpoints e i frame che restano dopo **Mantieni i frame migliori** (i frame spuntati dell’Elenco dei frame). Dopo averne premuto uno, scegli un nome nel dialogo dei file; il video viene poi scritto con avanzamento, e **Annulla** e **Pausa** funzionano come per Stack. Un video annullato o non riuscito non lascia alcun file. Entrambi scrivono un AVI non compresso delle dimensioni del frame di riferimento, quindi il file diventa grande; non c’è alcun codec né impostazione di qualità. Il limite di dimensione è 4 GiB; un video più lungo si interrompe con un messaggio.

| Pulsante | Che cosa contiene il video |
|---|---|
| Salva video allineato… | Ogni frame che resta, spostato sul frame di riferimento come lo fa Stack (contano *Correggi geometria*, *Uniforma la luminosità dei frame* e *Usa i punti più vicini*). Le parti che un frame non copre sono nere. *Ordina per qualità* mette per primo il frame migliore. |
| Salva video mediato… | Una media mobile: ogni frame del video è la media di *Media di n frame* frame allineati consecutivi, e la finestra avanza di un frame. Da N frame si ottengono N − n + 1 frame del video; con meno di n frame, un solo frame con la loro media. |

La velocità del video è *Frame rate (fps)* (predefinito 25). Se è caricato un Darkframe o un Flatfield, i frame del video vengono corretti con essi, vedi [Darkframe, Flatfield e immagine di riferimento](calibration).
