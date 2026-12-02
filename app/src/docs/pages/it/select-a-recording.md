---
title: Selezionare una registrazione
group: Per iniziare
order: 2
---
# Selezionare una registrazione

Premi **Seleziona registrazione** nel passo *Apri* (o nella barra degli strumenti) e scegli una registrazione. Puoi anche trascinare un video o una serie di immagini sulla finestra, oppure premere **⌘O** (Windows e Linux: **Ctrl+O**). Sul Mac puoi anche rilasciare i file sull’icona del Dock o scegliere **Apri con ▸ Siderea Planets** nel Finder. Siderea Planets la legge frame per frame, quindi anche video lunghi con migliaia di frame non devono stare per intero nella memoria.

## File supportati

| Formato | Estensioni | Che cosa funziona |
|---|---|---|
| SER | .ser | Da 8 a 16 bit, mono e a colori |
| Video AVI | .avi | Non compresso, Lagarith, MJPEG, HuffYUV |
| Immagini singole | .bmp .jpg .jpeg .tif .tiff .png | Un’immagine, oppure più immagini come una serie |
| Immagini FITS | .fit .fits .fts | Un’immagine, oppure più immagini come una serie |

> La tua registrazione viene solo letta, mai modificata.

## Passo dopo passo

1. Premi **Seleziona registrazione** in fondo al pannello del passo, oppure in alto a sinistra nella barra degli strumenti. Fanno la stessa cosa. Il pannello elenca anche i file aperti per ultimi sotto *Registrazioni recenti*; un clic ne apre uno.
2. Scegli un file .ser o .avi, oppure una o più immagini. L’elenco dei tipi di file nel dialogo offre *Video (\*.avi \*.ser)*, *Immagini singole (\*.bmp \*.jpg \*.tif \*.png)*, *Immagini FITS (\*.fit \*.fits \*.fts)* e *Tutti i file*. Per aprire una serie di immagini, seleziona tutti i suoi file in una volta nel dialogo, oppure trascinali sulla finestra.
3. La registrazione si apre e subito dopo si apre il passo *Alignpoints*. Nome, dimensioni, numero di frame e codec appaiono a destra della barra dei passi, per esempio `1024×680 · 10 frame · DIB`. Il passo *Apri* elenca poi il file in dettaglio: formato, codec, dimensioni, profondità in bit, numero di frame, colore e frame rate, e osservatore, strumento e telescopio dove il file li contiene.

Due immagini ausiliarie facoltative, un **Darkframe** e un **Flatfield**, si possono caricare nel passo *Apri* una volta aperta la registrazione; vedi [Darkframe, Flatfield e immagine di riferimento](calibration).

Per aprire un’altra registrazione più tardi, fai di nuovo clic sul passo *Apri*, oppure premi **Seleziona registrazione** nella barra degli strumenti. Una nuova registrazione ricomincia il lavoro da capo; se lo stack o l’immagine resa nitida non sono stati salvati, ti viene chiesto prima (vedi [Salvare ed esportare](save-and-export)). **Cancella recenti** sotto l’elenco delle *Registrazioni recenti* lo svuota. Quando hai finito con una registrazione, il passo *Apri* offre **Seleziona un’altra registrazione…**. Per ricominciare invece con una finestra vuota, scegli **File ▸ Nuovo progetto** (**⌘N**, Windows e Linux: **Ctrl+N**): la registrazione e tutti i risultati vengono chiusi, mentre le tue impostazioni e le *Registrazioni recenti* restano. Se lo stack o l’immagine resa nitida non sono stati salvati, ti viene chiesto prima.

## Serie di immagini

Più file di immagini si aprono come **una registrazione con un frame per file**, per esempio i frame che una camera ha salvato come singoli file PNG o TIFF. I file sono ordinati per nome, con i numeri contati per il loro valore, quindi `frame2` viene prima di `frame10`. Il nome mostrato nel titolo della finestra e nella barra dei passi è il primo file in quell’ordine, qualunque file tu abbia scelto per primo. File PNG, TIFF, BMP, JPEG e FITS si possono mescolare, purché ogni immagine abbia le stesse dimensioni e la stessa disposizione dei colori (mono o a colori) della prima; altrimenti il frame che non corrisponde viene rifiutato con un messaggio. Un file video non si può mescolare con delle immagini. I canali alfa vengono ignorati, e le immagini con più di 8 bit vengono mantenute fino a 16 bit.

Altri dettagli sui file si trovano nella pagina [Formati supportati](supported-formats).

## Più video

Più file SER o AVI, selezionati insieme nella finestra di dialogo o trascinati sulla finestra, si aprono come **un’unica registrazione**: prima i frame del primo video, poi quelli del secondo e così via, in ordine naturale per nome come per le immagini. Così le riprese di una notte vengono sommate insieme. Il passo *Open* elenca i video sotto *File* nell’ordine in cui scorrono, ognuno con il suo numero di frame, e il nome della registrazione conta gli altri video (`(+2)`); mentre si aprono, lo dice la barra di stato. Tutti i video devono avere le dimensioni e il colore del primo; altrimenti non se ne apre nessuno e il messaggio indica il file che non va. SER e AVI si possono mescolare, video e immagini no.

Per *Derotazione delle immagini* contano le pause tra i video. I file SER i cui frame portano tutti un’ora usano quelle ore. Altrimenti ogni video inizia all’ora in cui il suo file è stato salvato per ultimo meno la sua durata; se queste date mancano o si sovrappongono (una copia può dare a tutti i file la stessa data), i video contano come ripresi uno subito dopo l’altro.
