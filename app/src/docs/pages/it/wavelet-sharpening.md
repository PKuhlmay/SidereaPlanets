---
title: Nitidezza con i Wavelets
group: Elaborazione
order: 40
---
# Nitidezza con i Wavelets

Il passo Wavelets fa emergere i dettagli fini nell’immagine dello stack. Divide l’immagine in sei livelli, dalle strutture più fini (livello 1) a quelle più grossolane (livello 6), e ti lascia rafforzare o indebolire ogni livello per conto suo. È il passo che trasforma uno stack morbido in un pianeta nitido. Un termine ti è nuovo? Guarda il [Glossario](glossary).

> Richiede un’immagine dello stack, quindi funziona non appena il passo Stack è stato eseguito. I pulsanti del passo sono descritti in [Wavelets e Salva](step-wavelets-save).

## I sei livelli

Ogni livello ha un cursore da -5,0 a 100,0. Il valore del cursore è un fattore per quel livello:

| Cursore | Effetto |
|---|---|
| 1,0 | Il livello resta com’è. È il valore iniziale, quindi un’immagine nuova non viene modificata |
| Sopra 1,0 | Il dettaglio del livello si rafforza, l’immagine appare più nitida |
| Tra 0 e 1,0 | Il dettaglio si indebolisce |
| 0 | Il livello viene rimosso |
| Sotto 0 | Il livello viene invertito. Raramente utile |

Inizia con i livelli da 1 a 3 e alzali un poco alla volta. Troppo sul livello 1 fa crescere il rumore dell’immagine insieme al dettaglio.

## Che cosa puoi impostare

I livelli sono in alto nel passo. Il gruppo *Impostazioni Wavelet* con **Spaziatura dei livelli**, **Filtro Wavelet**, **Dimensione del primo livello**, **Passo di dimensione**, **Esegui Applica tutto automaticamente**, **Mantieni i valori dei livelli per un nuovo stack** e **Muovi insieme tutti i cursori** è sotto **Avanzate**.

| Controllo | Che cosa fa | Valore iniziale |
|---|---|---|
| Casella di un livello | Disattivata lascia il livello intatto, qualunque cosa dica il suo cursore | Attiva |
| Cursore | Intensità del livello. Il suo valore appare come testo a destra del cursore. Il pulsante **Anteprima** del livello (un occhio) è **Non ancora disponibile** | 1,0 |
| **Rumore** | Rimuove i dettagli deboli del livello, che sono per lo più rumore, prima che venga rafforzato. 0 è disattivato | 0,00 |
| **Nitidezza** | Regolazione fine del livello: scala quanto intensamente agisce il cursore. A 0,100 il cursore agisce esattamente come indicato | 0,100 |
| **Spaziatura dei livelli** | Come crescono i livelli in dimensione: Lineare (in modo uniforme) o Diadica (2^n: raddoppiano da un livello al successivo) | Lineare |
| **Filtro Wavelet** | L’attenuazione da cui sono costruiti i livelli: Predefinito o Gaussiano (più morbido) | Gaussiano |
| **Dimensione del primo livello**, **Passo di dimensione** | Dimensione del livello più fine e di quanto cresce ogni livello successivo | 1 e 0 |
| **Reimposta Wavelets** | Un link accanto al titolo dei livelli. Riporta tutto ai valori iniziali | |

I valori fuori dall’intervallo dei cursori vengono riportati al limite. Rumore e Nitidezza accettano da 0 a 100.

## Un’immagine leggermente più scura

Anche con ogni cursore a 1,0, **Applica tutto** rende l’immagine un po’ più scura, di circa un per cento nei mezzitoni: il risultato passa per una curva di tono fissa. Anche l’anteprima mostra la curva, e così l’immagine salvata. **Prima** (nell’interruttore **Prima/Dopo**) mostra lo stack senza di essa.

## Colore e Nitidezza solo sulla luminosità

Le due caselle **Colore** e **Nitidezza solo sulla luminosità** decidono come vengono trattati i colori, nell’anteprima e in **Applica tutto**. Si trovano in alto nel passo Wavelets, sopra i livelli:

| Colore | Nitidezza solo sulla luminosità | Risultato |
|---|---|---|
| sì | no | Rosso, verde e blu vengono resi nitidi ciascuno per conto suo |
| sì | sì | Viene resa nitida solo la luminosità. Tinta e saturazione restano come nello stack, il che evita che il rumore di colore cresca insieme al dettaglio |
| no | | L’immagine viene prima ridotta in grigio e il risultato è in scala di grigi |

*Nitidezza solo sulla luminosità* conta solo insieme a Colore. Entrambe sono in grigio per le registrazioni in scala di grigi, dove non cambia nulla.

## Aggiorna anteprima e Applica tutto

Muovere un cursore aggiorna subito l’anteprima. Viene calcolata solo la *Preview Area*, un quadrato di 512×512 pixel per impostazione predefinita che puoi cambiare in Impostazioni > Preview Area e mostrare con **Mostra Preview Area**. La barra di stato indica quanto è durata l’ultima anteprima, per esempio *Anteprima calcolata in 85 ms*. L’anteprima viene eseguita solo nel passo Wavelets: quando apri Salva, o torni a Wavelets dopo **Applica tutto** con gli stessi valori, l’immagine di **Applica tutto** resta com’è. Questo mantiene l’anteprima veloce, anche per immagini grandi. L’area viene calcolata insieme a un piccolo bordo attorno, così ciò che vedi corrisponde a come sarà l’intera immagine.

**Aggiorna anteprima** calcola ancora una volta la Preview Area con le impostazioni attuali. **Applica tutto**, il pulsante in fondo al passo, applica le impostazioni all’intera immagine e apre il passo Salva (puoi annullarlo o metterlo in pausa, vedi [Avanzamento, Annulla e Pausa](progress-cancel-pause)); dopo, muovere un cursore mostra di nuovo l’anteprima dell’area sull’immagine dello stack. **Prima** nell’interruttore **Prima/Dopo** mostra l’immagine dello stack senza alcuna modifica, per confrontare.

> Con Rumore, l’anteprima valuta la quantità di rumore dalla Preview Area, **Applica tutto** dall’intera immagine. I due valori possono differire leggermente.

## Esegui Applica tutto automaticamente, Mantieni i valori dei livelli e Muovi insieme tutti i cursori

Queste tre caselle sono sotto **Avanzate**, nel gruppo *Impostazioni Wavelet*:

| Casella | Che cosa fa |
|---|---|
| Esegui Applica tutto automaticamente | Quando smetti di muovere i cursori per circa mezzo secondo, **Applica tutto** viene eseguito da solo |
| Mantieni i valori dei livelli per un nuovo stack | Mantiene i valori dei livelli quando arriva una nuova immagine dello stack. Senza di essa, i livelli tornano ai valori iniziali. I valori dei livelli che provengono da un file di progetto vengono mantenuti in ogni caso per la prima immagine dello stack dopo **Apri progetto…** |
| Muovi insieme tutti i cursori | Muovendo un cursore si muovono tutti e sei della stessa quantità |

## Schemi Wavelet

**Salva schema…** e **Carica schema…** chiedono un file e memorizzano o leggono le impostazioni del pannello. Uno schema Wavelet è un piccolo file `.rwv`, quindi gli schemi creati una volta si possono usare di nuovo in qualsiasi sessione successiva. La barra di stato dice poi *Schema salvato* o *Schema caricato* con il nome del file, oppure l’errore se il file non ha potuto essere scritto o letto. Dopo **Carica schema…** l’anteprima viene calcolata con i nuovi valori, e il messaggio resta. L’elenco *Schemi salvati* è **Non ancora disponibile**.

## Che cosa funziona oggi

| Parte | Stato |
|---|---|
| Sei livelli con intensità, Rumore e Nitidezza, Spaziatura dei livelli Lineare e Diadica, entrambi i filtri | Funziona |
| Anteprima della Preview Area, **Aggiorna anteprima**, **Applica tutto** e **Prima/Dopo** | Funziona |
| **Colore** e **Nitidezza solo sulla luminosità** nell’anteprima e in **Applica tutto** | Funziona |
| **Salva schema…** e **Carica schema…** | Funziona |
| Elenco **Schemi salvati** | **Non ancora disponibile** |
| Pulsante **Anteprima** di un livello | In grigio: **Non ancora disponibile** |
| **Riallinea con l’immagine elaborata** | In grigio: **Non ancora disponibile** |
| **Stack di nuovo** | In grigio: **Non ancora disponibile** |
