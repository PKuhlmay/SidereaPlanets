---
title: La finestra in sintesi
group: Per iniziare
order: 3
---
# La finestra in sintesi

La finestra ti guida nel lavoro in sette passi; dove si trova un’impostazione dipende dal passo a cui appartiene. Se un termine ti è nuovo, cercalo nel [Glossario](glossary). Dall’alto verso il basso:

| Parte | Che cosa fa |
|---|---|
| Barra degli strumenti | **Seleziona registrazione…** apre una registrazione. Accanto si trovano i menu Registrazioni recenti e Impostazioni (non sul Mac, vedi [Menu e impostazioni](menus-and-settings)), seguiti da **Apri progetto…** e **Salva progetto…** per i file di progetto. **Annulla** e **Pausa** sono al centro; **Aiuto**, **Info** e, su Windows e Linux, il numero di core della CPU da usare (thread per i calcoli, tutti i core per impostazione predefinita) a destra; sul Mac quel campo si trova nella finestra Impostazioni |
| Barra dei passi | I sette passi **Apri · Alignpoints · Align · Frame migliori · Stack · Wavelets · Salva**. A destra: nome del file, dimensioni, numero di frame e codec |
| Pannello del passo (a sinistra) | Mostra solo il passo in cui ti trovi: che cosa fa, le sue impostazioni e, in fondo, l’unico pulsante che lo esegue |
| Area immagine | L’immagine. **Mostra ▾** in alto a destra contiene le caselle che attivano e disattivano le cose sull’immagine; nel passo Wavelets **Regola ›** si trova accanto |
| Pannello Regolazioni (a destra) | Solo nel passo Wavelets: i pulsanti delle Regolazioni, Contrasto/Luminosità e Memorizza, Ripristina, Differenza |
| Barra dei frame | Solo in Alignpoints, Align e Frame migliori: stato, **Vai al frame**, **Riproduci** con la sua durata e un cursore su tutti i frame |
| Barra di stato | A sinistra il carico della CPU dell’app come quota di tutti i core (**CPU (12)** significa 12 core) e la memoria che occupa, che puoi nascondere nelle Impostazioni; poi avanzamento, azione in corso, risultato, posizione sotto il puntatore e tempo; a destra la versione, la build e quando è stata creata, per esempio `0.1.0 · a4e826b · 2026-11-13 13:38` |

> La finestra viene costruita passo dopo passo. Le parti che non funzionano ancora sono in grigio e contrassegnate **Non ancora disponibile**; passaci sopra con il mouse per vedere la nota.

## I sette passi

| Passo | Che cosa fa | Pulsante in fondo | Descritto in |
|---|---|---|---|
| 1 Apri | Scegliere una registrazione | **Seleziona registrazione** | [Selezionare una registrazione](select-a-recording) |
| 2 Alignpoints | Segnare i dettagli su cui vengono allineati i frame | **Imposta Alignpoints** | [Alignpoints, Align e Frame migliori](steps-alignpoints-align-limit) |
| 3 Align | Allineare ogni frame e valutarne la nitidezza | **Align** | [Alignpoints, Align e Frame migliori](steps-alignpoints-align-limit) |
| 4 Frame migliori | Mantenere i frame più nitidi | **Mantieni i frame migliori** | [Alignpoints, Align e Frame migliori](steps-alignpoints-align-limit) |
| 5 Stack | Sommare i frame mantenuti in un’unica immagine | **Stack** | [Il passo Stack](step-stack) |
| 6 Wavelets | Rendere nitido lo stack | **Applica tutto** (e **Aggiorna anteprima**) | [Wavelets e Salva](step-wavelets-save) |
| 7 Salva | Scrivere l’immagine finita in un file | **Salva immagine** | [Wavelets e Salva](step-wavelets-save) |

## Prima di aprire una registrazione

È disponibile solo il passo **Apri**. Gli altri passi sono in grigio, e l’area immagine ti chiede di selezionare una registrazione o di trascinarvi sopra un video o delle immagini. Passa con il mouse su un passo in grigio per vedere che cosa va fatto prima, per esempio *Prima esegui Align*.

## Che cosa mostra un pannello del passo

Dall’alto verso il basso:

1. Una riga in verde con il risultato del passo precedente, per esempio *Alignpoints · 82 punti* o *Align · Valutazione: 10 frame*. Appare quando sei sul passo successivo da eseguire.
2. L’intestazione: *Passo 3 di 7*, il nome del passo e una frase su che cosa fa.
3. Le impostazioni che ti servono di più.
4. **Avanzate**: una riga che apre le impostazioni restanti del passo. Non manca nulla, le impostazioni usate raramente sono solo nascoste. La finestra ricorda per ogni passo se Avanzate è aperta, anche dopo un riavvio.
5. In fondo, il pulsante che esegue il passo, e sotto di esso *Poi:* e il passo successivo.

Passa con il mouse su un pulsante o su un’impostazione per vedere una breve spiegazione. Le impostazioni che non fanno ancora nulla sono in grigio e contrassegnate **Non ancora disponibile**, così non puoi impostarle per errore.

## Il passo successivo si apre da solo

Fuori da un calcolo, esattamente un pulsante in tutta la finestra è pieno color arancione: il pulsante in fondo al pannello del passo. Quando un passo è stato eseguito, il passo successivo si apre da solo e il suo pulsante è quello pieno. Dopo **Seleziona registrazione** è Alignpoints, dopo **Applica tutto** è Salva. Mentre un calcolo è in corso, il pulsante è bloccato e solo **Annulla** è pieno.

Dopo **Salva immagine** il passo Salva resta aperto e mostra il risultato; al posto di *Poi:* offre di nuovo **Salva immagine** e **Seleziona un’altra registrazione…**.

## La barra dei passi

| Aspetto di un passo | Significato |
|---|---|
| Sfondo arancione | Il passo che stai guardando |
| Spunta verde | Completato. Fai clic per rivederlo; passaci sopra per vederne il risultato |
| Numero | Possibile, non ancora completato. Fai clic per aprirlo |
| Grigio | Non ancora possibile. Il suggerimento dice quale passo manca |

Durante un calcolo nessun passo può essere cliccato. **Alt+1** fino a **Alt+7** (sul Mac **⌥⌘1** fino a **⌥⌘7**, anche nel menu **Esegui ▸ Vai al passo**) aprono i passi dalla tastiera, come un clic su di essi; un passo grigio non si apre. Tutte le scorciatoie sono elencate in [Menu e impostazioni](menus-and-settings).

## Tornare a un passo

Fai clic su un passo con una spunta per rivederne il risultato e le impostazioni. Il pannello offre allora **‹Azione› di nuovo**, per esempio **Align di nuovo**, e un pulsante pieno **Continua:** che ti porta al prossimo passo ancora aperto. Quando i passi successivi verrebbero scartati, il pannello dice *Se lo esegui di nuovo, i risultati dei passi successivi vengono scartati.*

**Imposta Alignpoints**, **Align** e **Mantieni i frame migliori** si possono eseguire di nuovo in qualsiasi momento una volta eseguiti, anche dopo Stack e Wavelets. Una nuova esecuzione scarta ciò che era stato costruito sulla precedente, e la barra dei passi torna al prossimo passo da eseguire. Vedi [Allineare i frame](align-your-frames).

Wavelets conta come completato finché il risultato di **Applica tutto** corrisponde alle impostazioni attuali. Se in seguito cambi un livello o un’altra impostazione del passo, perde la sua spunta, e così Salva.

## Aiuto

**Aiuto** nella barra degli strumenti apre questa documentazione in una finestra a sé, davanti alla finestra principale. Il tuo lavoro resta dov’è, quindi puoi tenere l’aiuto aperto accanto. Premi Esc nella finestra dell’aiuto, o chiudila, quando hai finito. La scorciatoia è **F1** (Mac: **⇧⌘H**, anche nella barra dei menu sotto **Aiuto ▸ Aiuto di Siderea Planets**); vedi [Menu e impostazioni](menus-and-settings).

## Titolo della finestra

Il titolo mostra il nome del file. Mentre un passo è in esecuzione mostra il passo e la percentuale completata, per esempio `Siderea Planets · Align 40%`, così puoi seguirlo nella barra delle applicazioni.

## Chiaro e scuro

La finestra è scura per impostazione predefinita, in modo che non alteri il tuo giudizio sui colori di un’immagine. Scegli **Impostazioni ▸ Tema ▸ Chiaro** per il tema chiaro. L’area attorno all’immagine resta scura in entrambi i temi. La scelta viene ricordata. Sul Mac la finestra segue invece l’aspetto di macOS (Impostazioni di Sistema ▸ Aspetto), e non c’è una voce *Tema*.

Altro sulle parti: [L’area immagine](image-area), [Menu e impostazioni](menus-and-settings), [Avanzamento, Annulla e Pausa](progress-cancel-pause).
