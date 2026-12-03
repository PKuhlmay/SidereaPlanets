---
title: Colore e toni
group: Elaborazione
order: 41
---
# Colore e toni

Dopo lo stacking, il passo Wavelets ha una serie di strumenti per correggere il colore e la luminosità del risultato. Si trovano nel pannello **Regolazioni** a destra (mostralo o nascondilo con **Regola ›** in alto nell’area dell’immagine): ogni pulsante apre una piccola scheda sopra l’immagine, e l’immagine segue subito ogni modifica. Un termine nuovo? Vedi il [Glossario](glossary).

| Strumento | Cosa fa |
|---|---|
| RGB Align | Sposta i canali rosso, verde e blu l’uno rispetto all’altro |
| Miscelazione colori | Compone ogni canale colore da una miscela di rosso, verde e blu |
| RGB Balance | Rende un canale più forte o più debole, anche in automatico |
| Histogram | Imposta il punto nero e il punto bianco e così estende l’intervallo di luminosità dell’immagine |
| Gamma | Schiarisce o scurisce i mezzitoni |
| Contrasto/Luminosità | Distribuisce i toni e li sposta verso l’alto o verso il basso |
| Riduzione rumore/ringing | Attenua il rumore e ammorbidisce l’anello scuro accanto ai bordi luminosi |
| Mascheratura | Limita la nitidezza al pianeta, così il cielo resta com’è nello stack |
| Memorizza, Ripristina, Differenza | Conservano un’immagine e la confrontano con quella su cui stai lavorando |
| Vista confronto | Mostra lo stack e il risultato fianco a fianco in un’unica immagine, con un divisore da trascinare |
| Rifletti e ruota | Specchia l’immagine, la ruota di 90° o di un angolo qualsiasi |
| Ridimensiona immagine | Ingrandisce o riduce l’immagine salvata, in percentuale o a una dimensione in pixel |

**Ritaglia** apre uno strumento a parte, vedi [Ritagliare prima di salvare](save-and-export). Gli altri quattro pulsanti di **Regolazioni** (Vista ingrandita, Vista dimensioni stack, Filtro Wavelet e Mostra grafico a linee) sono attenuati e non si possono premere: **Non ancora disponibile**.

## Come funzionano le schede

- Un pulsante di **Regolazioni** resta premuto finché la sua scheda è aperta. Premilo di nuovo, o premi la croce nella scheda, per chiudere la scheda.
- Chiudere una scheda ne conserva i valori. **Reimposta** nella scheda riporta i valori in modo che l’immagine non cambi.
- Tutti i valori vengono applicati all’immagine dello stack (o all’immagine resa nitida) in quest’ordine: Deringing, Riduzione rumore, Mascheratura, RGB Align, Miscelazione colori, RGB Balance, Histogram, Gamma, Contrasto/Luminosità. **Prima** mostra l’immagine senza nessuno di essi. Rifletti e ruota, Ritaglia e Ridimensiona immagine vengono dopo, in questo ordine, e solo quando viene scritto un file (Rifletti e ruota è anche nell’immagine sullo schermo).
- I valori cambiano ciò che mostra la finestra, e **Salva immagine** nel passo Salva scrive l’immagine con i valori applicati. **Applica tutto** di per sé non li comprende: l’immagine resa nitida resta com’è e le schede si applicano sopra di essa.
- RGB Align e RGB Balance richiedono un’immagine a colori. Con una registrazione in scala di grigi sono disattivati. Miscelazione colori funziona anche su immagini in scala di grigi, vedi sotto.
- Le schede lavorano sull’immagine dello stack, oppure sull’immagine resa nitida quando c’è. Premendo **Aggiorna anteprima** o **Applica tutto** una nuova immagine resa nitida compare nella finestra; le schede si applicano poi a quell’immagine.

## Riduzione rumore/ringing

Rendere nitida l’immagine con le Wavelets fa emergere i dettagli, ma rende più forte anche il rumore e può lasciare un anello scuro nel cielo accanto al bordo luminoso di un pianeta. Questa scheda ripulisce entrambi. Richiede uno stack, perché confronta l’immagine resa nitida con lo stack da cui è stata ottenuta.

- **Riduzione rumore (%)** elimina il rumore mantenendo i bordi e le strutture deboli come le bande nuvolose. L’intensità è misurata rispetto al rumore reale della tua immagine sul pianeta, così la stessa percentuale agisce in modo confrontabile con rumore forte o debole e su pianeti grandi e piccoli (un pianeta minuscolo, sotto circa lo 0,1 % dell’immagine, viene giudicato dall’intera immagine). Raggiunge anche le macchie di rumore di pochi pixel, le zone granulose che compaiono quando si alzano i livelli 2 e 3 delle Wavelets, non solo il grano di un singolo pixel. 0 è disattivato e lascia l’immagine esattamente com’era; 100 elimina tutto ciò che sembra rumore, e questo può far sembrare lisci i dettagli fini. Parti da circa 40, prova da 30 a 60 e guarda il pianeta con zoom al 100 %; abbassa il valore se i segni fini iniziano a sembrare lisci. Il rumore che resta dopo aver alzato molto i livelli da 1 a 3 si tratta meglio qui; per il grano più fine vedi anche il campo Riduzione rumore del livello 1 nei livelli delle Wavelets.
- **Deringing (%)** cerca i pixel che la nitidezza ha reso più scuri di qualsiasi cosa lo stack senza nitidezza avesse nelle vicinanze, e li riporta verso quel livello. Agisce solo accanto a bordi forti, quindi i dettagli sul pianeta, come le bande, restano nitidi come li hai fatti. 100 riporta l’anello completamente al livello dello stack; 0 è disattivato.
- **Raggio (px)** (da 1 a 10, predefinito 4) è la distanza da un bordo entro cui si cerca l’anello. Usa circa la larghezza dell’anello che vedi.
- **Reimposta** riporta tutto su disattivato.

Il Deringing alza solo i pixel e non ne scurisce mai nessuno. Se l’anello c’è ancora, alza prima il raggio, poi la quantità.

## Mascheratura

Una maschera dice alla nitidezza dove può lavorare. Con la maschera attiva, l’immagine viene resa nitida solo dove lo stack senza nitidezza è più luminoso della **Soglia**; ovunque altrove, di solito il cielo, vedi lo stack com’era. Così il rumore del cielo resta fuori dal risultato.

1. Premi **Mostra maschera**. La parte che verrà resa nitida è colorata di blu sopra l’immagine. Questo cambia solo ciò che vedi nella finestra, non l’immagine.
2. Sposta **Soglia** (0 è nero, 255 è bianco) finché il blu copre il pianeta e non il cielo.
3. **Sfumatura (px)** ammorbidisce il bordo della maschera su alcuni pixel, così non c’è nessun gradino visibile tra la parte resa nitida e quella senza nitidezza. 0 dà un bordo netto.
4. Attiva **Usa maschera**. Disattiva **Mostra maschera** per vedere il risultato.
5. **Inverti** rende nitida la parte scura invece di quella chiara. **Reimposta** riporta la scheda su disattivato.

Finché **Mostra maschera** è attivo, l’area dell’immagine mostra la maschera invece dell’immagine. **Prima** mostra ancora lo stack.

## RGB Align

L’aria agisce come un debole prisma: in basso nel cielo, l’immagine rossa e quella blu di un pianeta non sono nello stesso punto, il che dà un bordo rosso da un lato e uno blu dall’altro. RGB Align riporta i canali l’uno sull’altro.

1. Premi **Auto**. Siderea Planets cerca lo spostamento del rosso e del blu che porta i loro bordi sui bordi del verde e compila i campi. **Spostamento max. (px)** (predefinito 5) è la distanza entro cui cerca.
2. Controlla il bordo del pianeta. Se resta un’aureola, cambia a mano i campi **X (px)** e **Y (px)** di un canale, a passi di 0,1 pixel.
3. **Reimposta** riporta tutti i canali com’erano.

Una **X (px)** positiva sposta un canale a destra, una **Y (px)** positiva lo sposta in basso. Le frecce a destra di un campo, o i tasti su e giù mentre il campo è selezionato, cambiano il valore di 0,1 pixel; puoi anche digitare un valore, da −20 a 20. Lo spostamento può avere decimali: il canale viene allora spostato con un’interpolazione morbida che ne conserva i dettagli fini. L’immagine mantiene le sue dimensioni, e al bordo viene ripetuto l’ultimo pixel. Gli spostamenti vengono salvati nel file di progetto.

Auto confronta i bordi dei canali, non la loro luminosità, quindi funziona anche quando il pianeta è molto più scuro nel blu che nel rosso. Richiede un pianeta o un’altra struttura con dei bordi: su un’immagine uniforme non c’è nulla da trovare e i valori restano 0. Se lo spostamento migliore si trova proprio al limite di **Spostamento max. (px)**, alza quel valore e premi di nuovo **Auto**.

## Miscelazione colori

Ogni colore del risultato è composto dai colori dell’immagine. La scheda ha una griglia 3 × 3: per ciascuna delle tre uscite (**Output Rosso**, **Output Verde**, **Output Blu**) ci sono un cursore e un campo per ogni canale di ingresso (**Rosso**, **Verde**, **Blu**), in percentuale da −200 a 200. L’uscita è la somma dei tre ingressi, ciascuno moltiplicato per la sua percentuale.

- I valori iniziali sono 100 sulla diagonale (rosso nell’output rosso, verde nell’output verde, blu nell’output blu) e 0 ovunque altrove. Così l’immagine resta com’è.
- **Preimpostazione** imposta tutti e nove i valori in una volta: *Neutro* (i valori iniziali), *Scambia rosso e blu*, *Grigio luminanza* (tutte e tre le uscite mostrano la luminosità dell’immagine a colori) e *Rosso su tutti i canali* (per dati ripresi con un solo filtro, ad esempio un filtro passa-infrarosso).
- **Mantieni la luminosità** scala ogni pixel dopo la miscelazione in modo che conservi la luminosità che aveva prima. Senza di essa, una miscela che somma più di 100% rende l’immagine più chiara e una che somma meno la rende più scura. Un pixel che si miscela in nero diventa grigio alla sua vecchia luminosità.
- La miscelazione può solo aggiungere o togliere luce: un risultato sotto 0 diventa 0, e un risultato oltre il bianco viene tagliato. Con **Mantieni la luminosità** attiva, un pixel molto luminoso che viene tagliato può cambiare un poco il suo colore.
- **Reimposta** riporta i valori iniziali.

Usi tipici: una dominante di colore uguale in tutti i canali (abbassa la quota del canale troppo forte negli altri output), dati di una camera monocromatica o di un filtro passa-infrarosso in cui un solo canale porta l’immagine (*Rosso su tutti i canali*, poi dai a ogni output la sua quota per una tinta in falsi colori), o una rapida prova di un altro aspetto dei colori. Su una registrazione in scala di grigi i tre ingressi sono uguali, quindi ogni output riceve semplicemente la sua percentuale totale, che tinge l’immagine.

## Rifletti e ruota

I pianeti si salvano di solito con il nord in alto, o con l’orientamento di una carta o di un’altra immagine dello stesso pianeta. Questa scheda specchia l’immagine e la ruota, e l’immagine mostra subito il risultato, così vedi ciò che verrà salvato.

- **Rifletti** ha due interruttori: **Orizzontale** specchia l’immagine da sinistra a destra, **Verticale** dall’alto in basso. Un interruttore resta premuto finché l’immagine è specchiata; premilo di nuovo per annullare. Entrambi agiscono su ciò che vedi, anche dopo aver ruotato l’immagine.
- **Ruota** ha **Sinistra 90°**, **Destra 90°** e **180°**. Ogni pressione ruota l’immagine di tanto.
- **Angolo (°)** ruota l’immagine di un angolo qualsiasi da −180° a 180° a passi di 0,1°. Un angolo positivo ruota in senso orario, uno negativo in senso antiorario. I pulsanti qui sopra cambiano questo campo: Destra 90° aggiunge 90°. Le rotazioni di 0°, 90°, 180° e 270° spostano solo pixel e non perdono nulla; qualsiasi altro angolo crea nuovi pixel tra quelli vecchi.
- **Interpolazione** è il modo in cui vengono calcolati quei nuovi pixel. **Bicubica** (il valore iniziale) conserva più dettagli; **Bilineare** è più morbida e non può aggiungere una debole aureola accanto a un bordo luminoso.
- Un’immagine ruotata di un angolo libero ottiene una tela più grande, così nulla viene tagliato, e gli angoli sono neri. **Ritaglia per adattare** taglia l’immagine al rettangolo più grande della stessa forma che non ha angoli neri; non ha effetto sulle rotazioni di 90°, 180° o 270°.
- **Immagine** mostra la dimensione dell’immagine dopo la riflessione e la rotazione. **Reimposta** riporta la scheda su nessuna riflessione e nessuna rotazione.

L’immagine ruotata è quella nell’area dell’immagine, nei passi Wavelets e Salva, e anche il lato sinistro di **Vista confronto**. I segni che appartengono allo stack (Alignpoints e Preview Area) non vengono disegnati su un’immagine riflessa o ruotata. **Memorizza**, **Ripristina** e **Differenza** lavorano sull’immagine com’è prima della riflessione e della rotazione.

Rifletti e ruota viene applicato per ultimo: dopo tutte le altre schede, ma prima del ritaglio. Il rettangolo di ritaglio viene quindi impostato sull’immagine come la vedi. Se rifletti o ruoti l’immagine dopo aver premuto **Fatto** nello strumento di ritaglio, il rettangolo viene rimosso (la barra di stato lo dice). Finché lo strumento di ritaglio è aperto, la scheda non si può cambiare e dice *Prima termina o annulla il ritaglio.* Cambiare solo l’**Interpolazione** mantiene il ritaglio. I valori restano per un nuovo stack e sono memorizzati nel file di progetto.

## Ridimensiona immagine

**Ridimensiona immagine** cambia le dimensioni dell’immagine che **Salva immagine** scrive. Non cambia ciò che mostra la finestra: l’area dell’immagine resta alle dimensioni dello stack (ruotato e ritagliato, se l’hai fatto), e la scheda indica il risultato.

- **Percentuale** scala entrambi i lati della stessa quota, dal 10% al 400%. 100% non cambia nulla.
- **Pixel** scala a una **Larghezza (px)** e a un’**Altezza (px)**. Con **Blocca proporzioni** (il valore iniziale) digiti un lato e l’altro segue, così l’immagine mantiene la sua forma; i campi mostrano entrambi. Senza il blocco entrambi i lati sono tuoi, e l’immagine viene allungata o schiacciata. Un lato è di almeno 1 e al massimo 16384 pixel.
- **Metodo** è il modo in cui vengono calcolati i nuovi pixel: **Lanczos3** (il valore iniziale) conserva più dettagli, **Bicubica** è un po’ più morbida, **Bilineare** ancora più morbida, e **Vicino più prossimo** copia i pixel, il che serve per ingrandire pixel per pixel. Quando l’immagine diventa più piccola, il metodo calcola la media dei pixel che sostituisce, così il risultato non diventa frastagliato.
- **Risultato** mostra la dimensione del file che **Salva immagine** scrive. **Reimposta** riporta le dimensioni piene.

Ridimensiona immagine è l’ultima cosa prima che venga scritto un file: **Applica tutto** (o l’anteprima) → schede di colore e tono → Rifletti e ruota → Ritaglia → Ridimensiona immagine. Con un ritaglio, 50% significa metà del rettangolo ritagliato, non metà dell’intera immagine. I valori restano per un nuovo stack e sono memorizzati nel file di progetto.

## RGB Balance

Un cursore per canale, da 0 a 200%, 100 è invariato; i campi portano il segno %. Abbassa il rosso per togliere una dominante rossa, oppure alzalo per scaldare l’immagine. I valori che diventano più luminosi del bianco vengono tagliati.

**Auto** imposta rosso e blu in modo che, sul pianeta, abbiano lo stesso livello medio del verde. Siderea Planets misura solo la parte illuminata dell’immagine (ogni pixel con almeno un quarto della luminosità dell’estremo luminoso), così il cielo nero non conta. Il verde resta a 100; rosso e blu vengono limitati all’intervallo da 0 a 200% dei cursori. Misura l’immagine com’è dopo RGB Align e Miscelazione colori, quindi i valori già presenti nella scheda non cambiano il risultato, e puoi premerlo di nuovo dopo aver cambiato uno di quelli.

Auto toglie una dominante di colore, ma rende neutro anche il pianeta stesso: un pianeta con un colore naturale, come il marrone e l’arancione di Giove, risulta più grigio di quanto sia. Usalo come punto di partenza e riporta i cursori a tuo gusto. **Reimposta** riporta tutti e tre a 100. I valori sono memorizzati nel file di progetto.

## Histogram

Il grafico mostra quanti pixel ci sono per ogni luminosità, dal nero a sinistra al bianco a destra. Rosso, verde e blu sono le linee colorate, l’area grigia è la luminosità dell’intera immagine. L’altezza è logaritmica, così i pochi pixel luminosi di un pianeta si vedono ancora accanto al cielo nero.

- **Punto nero** e **Punto bianco** sono i due indicatori sotto il grafico. Tutto ciò che è più scuro del punto nero diventa nero, tutto ciò che è più chiaro del punto bianco diventa bianco, e l’intervallo tra i due viene esteso. Trascina gli indicatori o digita i valori (da 0 a 255). L’estensione è la stessa per tutti i canali, quindi i colori non si spostano.
- **Auto** imposta entrambi gli indicatori in modo che vengano tagliati il **Clipping (%)** (predefinito 0,1) dei pixel più scuri e di quelli più chiari. Usalo come primo passo e rifinisci a mano.
- **Ingresso** mostra l’Histogram prima dell’estensione, cioè l’immagine su cui stanno gli indicatori. **Risultato** lo mostra dopo tutti i passi.

## Gamma

Un cursore e un campo, predefinito 1,00, da 0,10 a 5,00. Un valore sopra 1 schiarisce i mezzitoni, un valore sotto 1 li scurisce. Nero e bianco restano dove sono, quindi è il modo delicato per schiarire un pianeta scuro senza tagliare le parti luminose.

## Contrasto/Luminosità

- **Contrasto** 100 è invariato. Valori più alti allontanano i toni dal grigio medio, valori più bassi li avvicinano.
- **Luminosità** 0 è invariato. Il cursore va da −512 a 512, cioè l’intero intervallo dal nero al bianco.
- Il campo Contrasto mostra la posizione del cursore divisa per 2,5 (250 dà 100).
- **Mantieni** è attenuato: **Non ancora disponibile**.

## Vista confronto

**Vista confronto** divide l’immagine in due metà lungo un **divisore** verticale. A sinistra vedi lo stack com’era prima della nitidezza (**Prima**), a destra l’immagine con la nitidezza e tutte le schede applicate (**Dopo**). Entrambe le metà hanno lo stesso zoom e la stessa posizione, così lo stesso dettaglio si allinea sui due lati della linea.

- Premi **Vista confronto** nel pannello Regolazioni per attivare e disattivare la divisione. Il pulsante resta premuto finché è attiva.
- Trascina la maniglia al centro del divisore a sinistra o a destra. Il divisore non può uscire dall’area dell’immagine: resta sempre una sottile striscia per ogni lato. Zoomare e spostare l’immagine non muovono il divisore. Il divisore si può muovere anche come un cursore: con VoiceOver sul Mac, con i tasti freccia sinistra e destra dopo un clic sulla maniglia in Windows.
- Le etichette **Prima** e **Dopo** stanno negli angoli in basso. Un’etichetta viene nascosta quando il divisore è troppo vicino al suo angolo.
- Funziona nel passo Wavelets. Nel passo Salva l’immagine finita viene mostrata per intero.
- **Prima/Dopo** nella barra dello zoom mostra per intero una delle due immagini. Premerlo disattiva **Vista confronto**, e premere **Vista confronto** mentre *Prima* è attivo mostra di nuovo il risultato come divisione. I due non funzionano mai insieme.
- Il pulsante viene memorizzato nel file di progetto con gli altri pulsanti premuti di Regolazioni; la posizione del divisore no.

## Memorizza, Ripristina e Differenza

Usali per confrontare due versioni della tua immagine, ad esempio prima e dopo un’estensione.

1. Premi **Memorizza** per conservare l’immagine che vedi ora, con tutte le schede applicate. Si chiama *Immagine memorizzata*.
2. Cambia l’immagine, poi passa tra **Immagine attuale** e **Immagine memorizzata** sotto *Mostra:* per confrontare.
3. **Differenza** mostra quanto le due differiscono, amplificato quattro volte in modo che si vedano le piccole modifiche. Il nero significa nessuna modifica. Segue l’immagine attuale finché viene mostrata.
4. **Ripristina** fa dell’immagine memorizzata la tua immagine attuale. Le schede e Contrasto/Luminosità tornano su invariato, perché il loro effetto è già nell’immagine memorizzata.

*Ripristina* e *Differenza* richiedono prima un’immagine memorizzata (altrimenti la barra di stato dice *Ripristina: ancora nulla di memorizzato*), e *Differenza* richiede che le due immagini abbiano le stesse dimensioni.

## Colore e Nitidezza solo sulla luminosità

**Colore** (in alto nel passo Wavelets, sopra i livelli) elabora la registrazione a colori; senza di esso il risultato è in scala di grigi. **Nitidezza solo sulla luminosità** richiede Colore e rende nitida solo la luminosità, mentre tonalità e saturazione vengono dallo stack. Così i colori restano calmi quando le Wavelets farebbero altrimenti emergere il rumore di colore. Entrambi agiscono sull’anteprima del passo Wavelets e su **Applica tutto**, vedi [Nitidezza con le Wavelets](wavelet-sharpening). Entrambi sono disattivati per le registrazioni in scala di grigi.

| Parte | Stato |
|---|---|
| Le due caselle e le loro regole | Funziona |
| Il loro effetto sull’anteprima delle Wavelets e su **Applica tutto** | Funziona |
