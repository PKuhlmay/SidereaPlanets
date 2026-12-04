---
title: Menu e impostazioni
group: Usare la finestra
order: 8
---
# Menu e impostazioni

Un menu si chiude con Esc o con un clic all’esterno. Una voce con una freccia apre un sottomenu alla sua destra.

## Registrazioni recenti

Le registrazioni aperte per ultime, dalla più recente (fino a dieci). Un clic riapre il file. Nella barra dei menu del Mac (**File ▸ Apri recenti**) ogni voce riporta la cartella dopo il nome del file, per esempio *JUPITER.SER — /Users/me/Astro/2026-11-27*, perché un menu nativo non può mostrare un suggerimento; una cartella lunga viene abbreviata al centro. Nel menu della barra degli strumenti la cartella si trova nel suggerimento. Quando non ce ne sono ancora, il menu dice *Nessuna registrazione recente*. L’elenco viene conservato tra un avvio e l’altro. **Cancella recenti** in fondo al menu (e sotto l’elenco nel passo *Apri*) lo svuota; i file restano dove sono e la registrazione aperta resta aperta. Per togliere una sola voce, fai clic sulla **×** alla sua fine oppure fai clic destro su di essa e scegli **Rimuovi dall’elenco**; il file resta dov’è e non viene aperto nulla.

## Impostazioni

Su Windows e Linux la barra degli strumenti ha un menu **Impostazioni** con le voci qui sotto (si apre con **Ctrl+,**). Sul Mac non c’è un menu di questo tipo: **Siderea Planets ▸ Impostazioni… (⌘,)** apre una **finestra Impostazioni** a sé con **CPU**, **Preview Area**, **Lingua**, **Luce rossa**, **Mostra controlli avanzati**, **Mostra uso di CPU e memoria** e **Cerca aggiornamenti automaticamente**; una modifica ha effetto subito e viene conservata come descritto sotto. Esc chiude la finestra.

| Voce | Scelte | Predefinito |
|---|---|---|
| Preview Area | 2048 × 2048 px · 1024 × 1024 px · 512 × 512 px · 256 × 256 px · 128 × 128 px | 512 × 512 px; la dimensione scelta viene conservata tra un avvio e l’altro |
| Tema | Scuro · Chiaro · Luce rossa. Sul Mac la finestra segue macOS, e *Luce rossa* è una casella nella finestra Impostazioni | Scuro; la scelta resta tra un avvio e l’altro |
| Lingua | English · Deutsch · Français · Italiano · Español, ciascuna con il proprio nome; vedi *Lingua* più sotto | la lingua del computer se l’app la offre, altrimenti inglese; la tua scelta viene conservata tra un avvio e l’altro |
| Mostra controlli avanzati | casella di spunta: quando la attivi apre la sezione *Avanzate* di ogni pannello dei passi. Dopo puoi chiudere e aprire ogni sezione per conto suo; se la disattivi le sezioni restano come sono | no; la scelta viene conservata tra un avvio e l’altro |
| Mostra uso di CPU e memoria | casella di spunta: il carico della CPU dell’app come quota di tutti i core e la memoria che occupa, all’estremità sinistra della barra di stato. Viene misurato una volta al secondo mentre la finestra è visibile; se disattivi la casella, il campo scompare e non si misura nulla | sì |
| Cerca aggiornamenti automaticamente | casella di spunta: cerca una nuova versione all’avvio dell’app, al massimo una volta al giorno, vedi [Aggiornamenti](updates) | sì |
| Cerca aggiornamenti… | (Windows e Linux; sul Mac si trova nel menu *Siderea Planets*) cerca subito una nuova versione | |

**Luce rossa** serve di notte al telescopio: tutta la finestra diventa rossa su nero, perché gli occhi restino adattati al buio. L’immagine stessa mantiene i suoi colori, perché è su di essa che giudichi nitidezza e colore; un pianeta luminoso continua quindi a brillare. Le linee di un grafico che altrimenti si distinguono solo per il colore si riconoscono in luce rossa dal tratteggio.

Sotto, sotto *Non ancora disponibile*, il menu elenca voci in grigio che nessun passo usa ancora: Elaborazione automatica, Rileva colore/B/N, Impostazione luminanza, Stira FIT/TIFF, Riproduci suoni, Scambia canale rosso/blu, Attendi al caricamento di una sola immagine, Ingrandisci durante i messaggi, Salva in sottocartella e Sottrai bias. Le caselle che attivano e disattivano le cose sull’immagine non sono in un menu della barra degli strumenti ma in **Mostra ▾** in alto a destra nell’immagine, vedi [L’area immagine](image-area). La **Preview Area** è la parte dell’immagine che l’anteprima Wavelets calcola, vedi [Nitidezza con i Wavelets](wavelet-sharpening).

## Lingua

La finestra, i suoi menu, i messaggi di stato, i dialoghi e questa documentazione sono disponibili in **English**, **Deutsch**, **Français**, **Italiano** ed **Español**. Al primo avvio l’app usa la lingua del computer, oppure l’inglese se non la offre. **Impostazioni ▸ Lingua** la cambia; ogni lingua è elencata con il proprio nome, così la trovi anche quando la finestra è in una lingua che non leggi. La modifica vale subito, senza riavvio, nella finestra principale, nella finestra Impostazioni, in questo Aiuto e, sul Mac, nella barra dei menu, e viene conservata per il prossimo avvio.

- L’Aiuto mostra le pagine nella lingua che hai scelto. Una pagina non ancora tradotta viene mostrata in inglese.
- L’inglese è la lingua di partenza; il tedesco è scritto a mano. **Francese, italiano e spagnolo sono traduzioni automatiche** e possono contenere errori: il dialogo Informazioni lo segnala quando una di esse è attiva. Le correzioni sono benvenute, vedi la sezione *Translations* di CONTRIBUTING.md nel codice sorgente.
- I termini tecnici dell’astrofotografia mantengono il nome inglese quando è quello che incontri in altri programmi e nei forum: Alignpoints, Align, Stack, Wavelets, frame, Preview Area, Darkframe e Flatfield. Il [Glossario](glossary) riporta entrambe le forme, quella inglese e quella locale.
- Numeri, dimensioni e date seguono la lingua: l’italiano ha la virgola decimale (*0,50*), l’inglese il punto (*0.50*). In un campo numerico puoi digitare sia un punto sia una virgola.
- I testi che provengono dal motore di calcolo stesso, come il dettaglio tecnico di un errore su un file, e l’elenco delle licenze di terze parti restano in inglese.

## Barra degli strumenti

**Seleziona registrazione…** apre una registrazione, come il pulsante nel passo *Apri*; puoi anche trascinare un video o delle immagini sulla finestra. **Nuovo progetto** accanto ai menu riporta la finestra all’inizio (vedi *File* più sotto); è bloccato mentre un calcolo è in corso e finché nessuna registrazione è aperta. **Nuova finestra** apre un’altra finestra con un progetto a sé (vedi *Più finestre*); è sempre disponibile. **Apri progetto…** e **Salva progetto…** accanto ai menu aprono e salvano un file di progetto (vedi [Salvare ed esportare](save-and-export)). **Apri progetto…** è bloccato mentre un calcolo è in corso; **Salva progetto…** è bloccato anche finché non c’è una registrazione aperta. Il campo **CPU** (core della CPU da usare; sul Mac si trova invece nella finestra Impostazioni, non nella barra degli strumenti) è il numero di thread che usano tutti i calcoli: Imposta Alignpoints, Align, Stack, Salva video allineato e Salva video mediato, l’anteprima Wavelets e Applica tutto, i pannelli di colore e tono e il salvataggio di un’immagine. Parte dal numero di core logici del tuo computer e va da 1 fino a quel numero; un valore più piccolo o più grande viene portato al più vicino. Quindi tutti i core vengono usati fin dall’inizio; abbassa il numero se il computer deve restare libero per altro lavoro. Una modifica vale per il calcolo successivo, un calcolo in corso termina con il numero con cui è partito. Il valore non viene salvato nel file di progetto, perché il numero di core appartiene al computer. **Info** mostra la versione di Siderea Planets, la sua licenza (GPL-3.0-or-later) e un link al codice sorgente; **Licenze di terze parti** nello stesso dialogo elenca le licenze dei componenti che il programma contiene. Esc chiude il dialogo.

In una finestra stretta alcuni pulsanti della barra degli strumenti mostrano solo l’icona, così che tutto entri; il suggerimento (tooltip) continua a dire che cosa fa il pulsante e uno screen reader continua a leggerne il nome. Il campo **CPU** perde per primo la sua etichetta, poi **Info**, **Aiuto**, **Salva progetto…**, **Apri progetto…** e **Nuovo progetto**, infine **Annulla** e **Pausa** insieme. **Info** mostra allora un cerchio informativo, **Annulla** una croce e **Pausa** un simbolo di pausa (un simbolo di riproduzione mentre il calcolo è in pausa). In una finestra più larga le etichette tornano.

## Più finestre

**Nuova finestra** (**⇧⌘N**, su Windows e Linux **Ctrl+Maiusc+N**; nella barra degli strumenti accanto a *Nuovo progetto* e, sul Mac, nel menu *File*) apre un’altra finestra nello stato iniziale vuoto. Ogni finestra è un progetto a sé: ha la propria registrazione, i propri alignpoint, risultati, il proprio avanzamento, **Annulla** e **Pausa**. Così puoi allineare una registrazione mentre ne guardi un’altra, e un calcolo in una finestra non tocca le altre. Il titolo di una finestra riporta la registrazione o il progetto che contiene, così le finestre si distinguono; sul Mac le elenca il menu **Finestra**.

Tutte le finestre girano sullo stesso computer. Il numero di thread di **CPU** vale per tutte; se due finestre calcolano insieme, si dividono i core e ogni calcolo dura di più. Le impostazioni, l’elenco delle *Registrazioni recenti*, gli schemi, il tema e la lingua sono gli stessi in tutte le finestre; una modifica in una si vede subito nelle altre.

Sul Mac la barra dei menu e le scorciatoie agiscono sulla finestra in cui hai lavorato per ultima. Un file aperto dall’esterno (doppio clic nel Finder, **Apri con**, un secondo avvio su Windows e Linux) si apre in quella finestra se non ha ancora una registrazione, altrimenti in una nuova finestra.

Chiudere una finestra termina il suo progetto: la registrazione e i risultati vengono scartati, la memoria viene liberata e un calcolo ancora in corso viene fermato. Se la finestra contiene un risultato non salvato, ti viene chiesto prima (vedi [Salvare ed esportare](save-and-export)). **Esci da Siderea Planets** (**⌘Q**) lo chiede in ogni finestra che contiene un risultato simile, una dopo l’altra, portando ogni volta quella finestra in primo piano; **Annulla** in una qualsiasi ferma l’uscita, e lo fa anche chiudere la finestra che sta chiedendo. Su Windows e Linux non c’è Esci: chiudere l’ultima finestra termina l’app.

## Sul Mac

Il Mac ha una barra dei menu oltre alla barra degli strumenti; ogni voce fa ciò che fa lo stesso pulsante della finestra ed è in grigio quando il pulsante è bloccato.

- **Siderea Planets ▸ Informazioni su Siderea Planets** apre lo stesso dialogo Info della barra degli strumenti (versione, licenza, codice sorgente). **Cerca aggiornamenti…** cerca una nuova versione, vedi [Aggiornamenti](updates). **Impostazioni… (⌘,)** apre la finestra Impostazioni (vedi *Impostazioni* più sopra). **Esci da Siderea Planets (⌘Q)** chiede prima conferma quando un risultato non è salvato (vedi [Salvare ed esportare](save-and-export)). Il tema segue l’aspetto di macOS, chiaro o scuro, anche mentre l’app è in esecuzione, quindi non c’è una voce *Tema*; *Luce rossa* nella finestra Impostazioni passa alla luce rossa e torna indietro. La barra degli strumenti del Mac non ha né il menu *Impostazioni* né il campo *CPU*; entrambi si trovano nella finestra Impostazioni.
- **File** ha **Nuovo progetto (⌘N)**, che riporta la finestra all’inizio: la registrazione, gli alignpoint, lo stack e tutti gli altri risultati vengono chiusi e il passo *Apri* torna visibile. Le tue impostazioni, gli schemi e le *Registrazioni recenti* restano come sono. La voce è in grigio mentre un calcolo è in corso e finché nessuna registrazione è aperta; se lo stack o l’immagine resa nitida non sono stati salvati, ti viene chiesto prima (vedi [Salvare ed esportare](save-and-export)). Il menu ha anche **Nuova finestra (⇧⌘N)** (vedi *Più finestre*), **Seleziona registrazione… (⌘O)**, **Apri recenti** (l’elenco delle *Registrazioni recenti*, con la cartella di ogni file; è in grigio mentre un calcolo è in corso, e **Cancella menu** in fondo lo svuota), **Apri progetto…**, **Salva immagine… (⌘S)** e **Salva progetto…**. **Salva immagine…** scrive l’immagine dello stack o resa nitida nel tipo di file scelto per ultimo (all’inizio *TIFF (16 bit)*), senza chiedere di nuovo il tipo; è in grigio finché lo stack non esiste.
- **Modifica** ha Annulla, Ripeti, Taglia, Copia, Incolla e Seleziona tutto per i campi numerici e di testo.
- **Vista** ha **Ingrandisci (⌘+)**, **Riduci (⌘-)**, **Adatta alla finestra (⌘0)** e **Dimensione reale (⌘1)** per l’immagine; **Frame precedente (⌥⌘←)** e **Frame successivo (⌥⌘→)**, che funzionano nei passi con la barra dei frame; **Mostra immagine**, le caselle di spunta del menu **Mostra ▾** in alto a destra nell’immagine (vedi [L’area immagine](image-area)) per il passo in cui ti trovi, così puoi attivarle senza il mouse; e lo schermo intero. *Mostra immagine* dice *Niente da mostrare* finché non c’è una registrazione aperta e il passo non è *Apri*.
- **Esegui** ha **Annulla (⌘.)**, **Pausa (⌘P)** (diventa **Riprendi** mentre è in pausa) e **Vai al passo** con i sette passi, chiamati come nella barra dei passi (*Apri*, *Alignpoints*, *Align*, *Frame migliori*, *Stack*, *Wavelets*, *Salva*; ⌥⌘1 fino a ⌥⌘7), che aprono un passo come un clic sulla barra dei passi.
- **Finestra** ha Riduci a icona e Zoom, poi l’elenco delle finestre aperte con il loro titolo; sceglierne una la porta in primo piano. **Aiuto ▸ Aiuto di Siderea Planets (⇧⌘H)** apre questa documentazione.

Un doppio clic su un file di progetto (`.sidereaplanets`) nel Finder, oppure la scelta di **Apri con ▸ Siderea Planets**, apre il progetto. **Apri con** e un rilascio sull’icona del Dock (o sull’app nel Finder) funzionano anche per le registrazioni: video SER e AVI, immagini FITS e immagini singole (BMP, JPEG, TIFF, PNG). Più file di immagini rilasciati insieme si aprono come una sola serie. Siderea Planets è l’app predefinita solo per i file SER; per gli altri tipi viene proposta sotto **Apri con** e non sostituisce il programma che hai scelto. Su Windows e Linux un doppio clic su un file di progetto nel gestore di file fa lo stesso, una volta installata l’app con il suo programma di installazione o pacchetto; se Siderea Planets è già in esecuzione, il progetto si apre nella finestra in cui hai lavorato per ultima se è vuota, altrimenti in una nuova finestra. Anche rilasciare una registrazione o un file di progetto sulla finestra lo apre.

## Scorciatoie da tastiera

Le scorciatoie usano **⌘ (Cmd)** sul Mac e **Ctrl** su Windows e Linux. Le scorciatoie dei passi sono diverse perché Alt con una cifra è libero solo su Windows.

| Che cosa | Mac | Windows e Linux |
|---|---|---|
| Nuovo progetto | ⌘N | Ctrl+N |
| Nuova finestra | ⇧⌘N | Ctrl+Maiusc+N |
| Seleziona registrazione… | ⌘O | Ctrl+O |
| Salva immagine… (nel tipo di file scelto per ultimo) | ⌘S | Ctrl+S |
| Menu Impostazioni | ⌘, | Ctrl+, |
| Annullare un calcolo | ⌘. | Ctrl+. |
| Mettere in pausa o riprendere un calcolo | ⌘P | Ctrl+P |
| Aprire il passo da 1 a 7 | ⌥⌘1 fino a ⌥⌘7 | Alt+1 fino a Alt+7 |
| Frame precedente e successivo | ← → oppure ⌥⌘← e ⌥⌘→ oppure ⌘[ e ⌘] | ← → oppure Ctrl+[ e Ctrl+] |
| Aprire questo Aiuto | ⇧⌘H | F1 |
| Ingrandire, ridurre | ⌘+ e ⌘- | Ctrl+più e Ctrl+meno |
| Adattare l’immagine, mostrarla al 100% | ⌘0 e ⌘1 | Ctrl+0 e Ctrl+1 |

Una scorciatoia che non si adatta al momento non fa nulla: durante un calcolo funziona solo Annulla, e i tasti freccia lasciano al cursore un campo di testo o numerico. I tasti parentesi vengono riconosciuti dalla loro posizione sulla tastiera, quindi funzionano anche con una tastiera tedesca (i tasti a destra della lettera P). Lì il secondo è il tasto più, che ingrandisce, quindi usa → per il frame successivo; ⌘ü torna comunque indietro. Il menu riporta **⌥⌘←** e **⌥⌘→** per Frame precedente e successivo perché ⌘[ sarebbe ⌥⌘5 su una tastiera tedesca, la scorciatoia del passo 5; i tasti freccia sono nello stesso posto su ogni tastiera. L’Aiuto sta su una lettera e su F1 perché sia lo stesso tasto su una tastiera americana e su una tedesca (la solita ⇧⌘/ sarebbe lì ⇧⌘ß).

## Campi numerici

Fai clic in un campo e digita, oppure usa le piccole frecce o i tasti su e giù. Digita il separatore decimale come punto o come virgola; il campo lo mostra nel modo in cui lo scrive la tua lingua (una virgola in tedesco, francese, italiano e spagnolo). Riduzione rumore mostra due decimali, Nitidezza tre.
