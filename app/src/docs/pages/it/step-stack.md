---
title: Il passo Stack
group: Usare la finestra
order: 6
---
# Il passo Stack

Passo 5: sommare i frame migliori in un’unica immagine più nitida. Il passo si apre dopo **Mantieni i frame migliori**. Un termine ti è nuovo? Guarda il [Glossario](glossary).

## Pulsante

| Pulsante | Che cosa fa | Stato |
|---|---|---|
| Stack | Somma i frame che restano dopo Frame migliori. Poi si apre il passo Wavelets | Funziona |
| Salva immagine | Salva l’immagine dello stack. Compare sotto il risultato quando riapri il passo completato (vedi [Salvare ed esportare](save-and-export)) | Funziona |

## Come viene creato lo stack

1. Ogni frame spuntato nell’Elenco dei frame viene riportato sul frame di riferimento, il frame su cui hai impostato gli Alignpoints. Con **Derotazione delle immagini** attiva, ogni frame viene prima ruotato all’indietro della rotazione del pianeta (vedi sotto).
2. Lo spostamento non è lo stesso ovunque. Un pianeta che ondeggia nel seeing viene spostato in modo un po’ diverso in ogni parte dell’immagine, quindi Siderea Planets prende il movimento degli Alignpoints **più vicini** a ogni pixel e lo fonde. Questo raddrizza localmente il frame prima che venga sommato. I movimenti dei punti vengono seguiti solo finché i punti vicini concordano tra loro; sui frame morbidi e sfocati, dove i punti si disperdono, l’intero frame si sposta invece con un unico valore.
3. I frame spostati vengono mediati. La luminosità resta quella dei frame, non viene sommata oltre l’intervallo.

Vengono usati solo gli Alignpoints con una spunta nella scheda *Alignpoints usati per lo stacking* (vedi *Mostra Alignpoints*).

La somma viene mantenuta con precisione in virgola mobile, quindi anche migliaia di frame a 16 bit si sommano senza overflow né arrotondamenti visibili. I frame vengono letti e sommati uno dopo l’altro, quindi un video lungo non deve stare per intero nella memoria.

Mentre **Stack** è in esecuzione, la barra di stato mostra l’avanzamento e il tempo. **Annulla** lo interrompe, **Pausa** lo ferma. Quando ha finito la barra di stato dice per esempio *Stack completato: 10 frame · 1024×680*, l’intervallo di valori del risultato è mostrato come *Intervallo di valori 0–255* e si apre il passo Wavelets.

Al bordo dell’immagine alcuni frame non arrivano, perché sono stati spostati. Lì ogni pixel è la media dei frame che lo coprono davvero, quindi la luminosità resta corretta, solo il rumore è un po’ più alto.

## Impostazioni nel pannello del passo

Vedi per prime: Usa i punti più vicini e Correggi geometria. Tutto il resto è sotto **Avanzate**: le altre opzioni di stacking e il gruppo *Crea AVI*.

| Impostazione | Predefinito | Stato |
|---|---|---|
| Usa i punti più vicini | 3 | Funziona. Quanti degli Alignpoints più vicini decidono lo spostamento di un pixel: di più dà una correzione più morbida, di meno segue più da vicino il movimento locale |
| Correggi geometria | sì | Funziona. Sposta ogni parte dell’immagine in base al proprio movimento; se disattivata, l’intero frame si sposta di un unico valore |
| Uniforma la luminosità dei frame | no | Funziona. Schiarisce o scurisce ogni frame alla luminosità del frame di riferimento prima della somma, utile quando passano delle nuvole |
| Stira l’Histogram dopo lo stacking | no | Funziona. Distribuisce lo stack sull’intero intervallo dopo che è stato creato (vedi sotto) |
| Derotazione delle immagini | no | Funziona. Riporta ogni frame al centro della registrazione (vedi *Derotazione delle immagini* più sotto) |
| Ignora i pixel del bordo (px) | 0 | Funziona. Lascia fuori dallo stack questo bordo di ogni frame |

Lo stack ha sempre le dimensioni dei frame.

### Stira l’Histogram dopo lo stacking

Lo stack di un pianeta è luminoso quanto i suoi frame: il cielo è scuro e la parte più luminosa del pianeta resta spesso ben al di sotto del bianco. Con questa casella lo stack viene stirato subito dopo la sua creazione: il suo valore più scuro diventa nero e il più chiaro diventa bianco, e tutto ciò che sta in mezzo viene distribuito in modo uniforme. Lo stesso stiramento vale per rosso, verde e blu, così i colori mantengono il loro equilibrio. Uno stack senza intervallo (un solo valore di grigio ovunque) resta com’è, e così uno che arriva già dal nero al bianco.

Lo stack stirato è l’immagine che il passo Wavelets rende nitida e che il passo Stack salva. È un modo rapido per vedere i dettagli deboli; più tardi puoi anche impostare tu stesso i punti nero e bianco con **Histogram** nel passo Wavelets, vedi [Colore e toni](color-and-tones). La casella viene memorizzata nel file di progetto.

## Derotazione delle immagini

Un pianeta ruota mentre lo riprendi: Giove una volta in circa 9 ore e 56 minuti, cioè 36° all’ora, Saturno una volta in 10 ore e 34 minuti, Marte una volta in 24 ore e 37 minuti. In pochi minuti i dettagli verso il bordo del disco si spostano di diversi pixel e si sfocano nello stack, e gli Alignpoints possono seguire solo i piccoli spostamenti dell’intero frame. **Derotazione delle immagini** riporta ogni frame a un solo istante, il centro della registrazione, prima che venga sommato. I dettagli al bordo del disco restano allora nitidi. Non servono dati dal telescopio.

Conviene per registrazioni che durano più di uno o due minuti. Quando il pianeta ruota di meno di 1° nei frame che mantieni, il pannello dice *Troppo breve per essere rilevante* e il risultato cambia a malapena.

La casella resta come l’hai impostata quando apri un’altra registrazione; il pianeta e l’ora di inizio vengono proposti di nuovo per il nuovo file.

Impostazioni, mostrate sotto la casella quando è attiva:

| Impostazione | Che cos’è |
|---|---|
| Pianeta | Giove, Saturno o Marte. Siderea Planets propone il pianeta quando il suo nome è nel nome del file. Decide quanto in fretta il pianeta ruota e quanto è schiacciato |
| Ora di inizio | Quando è stato ripreso il primo frame. Compila ogni parte del campo, la data e l’ora; il valore conta una volta completo. Se manca, Stack si ferma e ti dice di inserirlo qui. Viene richiesto solo quando il file non ha un’ora per ogni frame (la maggior parte dei video AVI; i file SER della maggior parte dei programmi di acquisizione hanno le ore e il campo non compare). Il campo mostra l’ora del tuo computer; sotto vedi la stessa ora in UTC. La proposta è l’ora in cui il file è stato salvato per ultimo meno la durata della registrazione, e la riga lo dice: controllala. Contano solo la data e l’ora del giorno con una precisione di pochi minuti, perché decidono come l’asse del pianeta è inclinato verso la Terra. Con più video è l’inizio del primo; le pause tra di essi contano da sole, vedi [Selezionare una registrazione](select-a-recording). |
| Angolo della camera (°) | 0 quando il nord celeste è in alto nell’immagine (l’est è allora a sinistra). Se hai ruotato la camera, inserisci di quanto, in gradi in senso antiorario sullo schermo |
| Immagine speculare | Attiva quando la tua immagine è speculare, come la produce un singolo specchio nel percorso della luce: l’est è a destra quando il nord è in alto. Impostazioni sbagliate ruotano il pianeta nel verso sbagliato e peggiorano lo stack, quindi controlla il contorno (sotto) |

Sotto le impostazioni una riga indica *Intervallo 3 min 12 s · rotazione 5,8°*: il tempo dal primo all’ultimo frame mantenuto e di quanto ruota il pianeta in esso.

Nel passo Stack l’immagine mostra il frame di riferimento con un contorno arancione: il pianeta come lo ha misurato Siderea Planets, un contorno tratteggiato per il bordo esterno degli anelli di Saturno e una **N** dove punta il polo nord del pianeta. Se il contorno non sta sul pianeta, o la **N** punta nel verso sbagliato, correggi il pianeta, l’angolo della camera o l’impostazione dello specchio.

Come funziona: il pianeta viene misurato nel frame di riferimento (il suo centro e il suo raggio, dal bordo del disco; un Marte non pieno o gli anelli di Saturno non contano). L’inclinazione e la direzione del suo asse nel cielo vengono calcolate dalla data e dall’ora, con la precisione di circa un grado. Ogni pixel del disco viene ricondotto alla superficie della sfera schiacciata, ruotato della rotazione tra l’ora del frame e il centro della registrazione, e letto dal frame in quel punto. I pixel fuori dal disco restano come sono. Gli anelli di Saturno non cambiano quando il pianeta ruota, quindi dove passano davanti al globo non viene spostato nulla.

Da sapere:

- Il primo e l’ultimo frame di una registrazione lunga sono quelli ruotati di più. Una struttura che ha appena girato oltre il bordo del disco non ha nulla da cui essere letta, i pixel al bordo restano come sono.
- Le nuvole che si spostano rispetto alla superficie (vento) e le ombre degli anelli non vengono considerate.
- Il pianeta misurato deve stare interamente dentro l’immagine nel frame di riferimento. Usa il frame più nitido come riferimento (*Vai al frame migliore*).
- **Salva video allineato…** e **Salva video mediato…** non eseguono la derotazione.
- Le impostazioni sono memorizzate nel file di progetto in una sezione a parte.

## Caselle nel menu Mostra

In questo passo **Mostra ▾** in alto a destra nell’immagine contiene: Mostra immagine intera · Mostra Alignpoints (mostra la scheda *Alignpoints usati per lo stacking* con una casella di spunta per punto) · Mostra grafico dello Stack · Mostra elenco dello Stack. Mostra immagine intera, Mostra grafico dello Stack e Mostra elenco dello Stack sono **Non ancora disponibili**: si trovano nel menu sotto un’intestazione con questo nome e non si possono scegliere.

## Crea AVI

Sotto **Avanzate** nel passo Stack. Salva i frame allineati come video, ad esempio per animazioni o altri programmi. Il video viene sempre scritto non compresso, nelle dimensioni del frame di riferimento.

| Impostazione | Predefinito |
|---|---|
| Frame rate (fps) | 25 |
| Ordina per qualità (video allineato) | no |
| Media di … frame (video mediato) | 5 |

**Salva video allineato…** scrive come video i frame che restano dopo Frame migliori, **Salva video mediato…** una media mobile su più di essi. Entrambi sono descritti nella pagina [Salvare ed esportare](save-and-export). Richiedono che il passo Align sia completato.
