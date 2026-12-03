---
title: Wavelets e Salva
group: Usare la finestra
order: 7
---
# Wavelets e Salva

Passi 6 e 7: far emergere i dettagli fini nell’immagine dello stack, poi scrivere il risultato in un file. Il passo Wavelets si apre dopo **Stack**. Un termine ti è nuovo? Guarda il [Glossario](glossary).

## Pulsanti

| Pulsante | Dove | Che cosa fa | Stato |
|---|---|---|---|
| Applica tutto | Wavelets, in fondo al pannello | Applica le impostazioni all’intera immagine. Poi si apre il passo Salva | Funziona, con avanzamento; **Annulla** e **Pausa** funzionano, vedi [Avanzamento, Annulla e Pausa](progress-cancel-pause) |
| Aggiorna anteprima | Wavelets, a sinistra di Applica tutto | Calcola la Preview Area con le impostazioni attuali. Aggiorna solo l’anteprima: ciò che **Salva immagine** scrive è il risultato di **Applica tutto** con le stesse impostazioni | Funziona. **Annulla** scarta il risultato |
| Salva immagine | Salva, in fondo al pannello | Salva l’immagine resa nitida con le impostazioni attuali, con i valori di colore e tono applicati; esegue prima **Applica tutto** se le impostazioni sono cambiate dall’ultima volta (vedi [Salvare ed esportare](save-and-export)) | Funziona |
| Riallinea con l’immagine elaborata | Wavelets, sotto Avanzate | Allinea di nuovo con l’immagine resa nitida | In grigio: Non ancora disponibile |
| Stack di nuovo | Wavelets, sotto Avanzate | Esegue di nuovo lo stack | In grigio: Non ancora disponibile |
| Regola › | In alto nell’area immagine | Mostra o nasconde il pannello Regolazioni a destra | Funziona |
| Rifletti e ruota | Pannello Regolazioni | Apre una scheda che specchia l’immagine e la ruota di 90° o di un angolo qualsiasi, vedi [Colore e toni](color-and-tones) | Funziona |
| Ridimensiona immagine | Pannello Regolazioni | Apre una scheda che scala l’immagine salvata in percentuale o a una dimensione in pixel, vedi [Colore e toni](color-and-tones) | Funziona |
| Ritaglia | Pannello Regolazioni | Apre lo strumento di ritaglio: scegli la parte dell’immagine che viene salvata, vedi [Ritagliare prima di salvare](save-and-export) | Funziona |
| Ritaglia… | Salva, nel pannello | Lo stesso strumento di ritaglio | Funziona |

Salvare è possibile non appena lo stack esiste: se **Applica tutto** non è stato eseguito per i valori attuali, **Salva immagine** lo esegue prima. Le impostazioni del passo Wavelets sono memorizzate nel file di progetto, vedi [Salvare ed esportare](save-and-export).

## Impostazioni nel passo Wavelets

Vedi per prime le caselle **Colore** e **Nitidezza solo sulla luminosità** e i sei livelli; il resto è sotto **Avanzate**.

Sei livelli, ciascuno con una casella di spunta, **Rumore** (0,00), **Nitidezza** (0,100) e un cursore; Rumore accetta da 0 a 100 e Nitidezza da 0 fino al limite del filtro (0,5 Gaussiano, 0,16 Predefinito), un valore fuori da questo intervallo viene riportato al limite; il valore del cursore appare come testo alla sua destra. Il cursore va da −5,0 a 100,0 e parte da 1,0. Il pulsante **Anteprima** di un livello (un occhio) è in grigio: **Non ancora disponibile**. **Reimposta Wavelets**, un link accanto al titolo, riporta tutti i livelli a questi valori.

**Colore** e **Nitidezza solo sulla luminosità** decidono come vengono trattati i colori, vedi [Nitidezza con i Wavelets](wavelet-sharpening). Entrambe sono bloccate per le registrazioni in scala di grigi, e *Nitidezza solo sulla luminosità* anche senza Colore.

| Impostazione sotto Avanzate (gruppo *Impostazioni Wavelet*) | Predefinito |
|---|---|
| Esegui Applica tutto automaticamente, Mantieni i valori dei livelli per un nuovo stack, Muovi insieme tutti i cursori | no (vedi [Nitidezza con i Wavelets](wavelet-sharpening)) |
| Spaziatura dei livelli | Lineare (oppure Diadica (2^n)) |
| Dimensione del primo livello | 1 |
| Passo di dimensione | 0 |
| Filtro Wavelet | Gaussiano (oppure Predefinito) |

L’anteprima si aggiorna mentre muovi un cursore; come funziona e che cosa fa ogni impostazione è nella pagina [Nitidezza con i Wavelets](wavelet-sharpening). **Carica schema…** e **Salva schema…** (sotto Avanzate) aprono e salvano file di schema Wavelet (`.rwv`). L’elenco *Schemi salvati* è **Non ancora disponibile**.

## Caselle nel menu Mostra

Nei passi Wavelets e Salva **Mostra ▾** in alto a destra nell’immagine contiene: Mostra immagine intera · Mostra Alignpoints · Mostra Preview Area. **Mostra immagine intera** è **Non ancora disponibile**. **Prima/Dopo** nella barra dello zoom confronta con lo stack senza nitidezza, vedi [L’area immagine](image-area).

## Regolazioni (a destra)

Quindici pulsanti in tre colonne, da Histogram a Ritaglia. Histogram, Gamma, Miscelazione colori, RGB Align, RGB Balance, Riduzione rumore/ringing, Mascheratura, Rifletti e ruota e Ridimensiona immagine funzionano: ognuno è un interruttore per la propria scheda sopra l’immagine, vedi [Colore e toni](color-and-tones). **Vista confronto** è un interruttore per la vista divisa di stack e risultato. **Ritaglia** apre lo strumento di ritaglio, vedi [Ritagliare prima di salvare](save-and-export). RGB Align e RGB Balance richiedono un’immagine a colori e sono in grigio per una registrazione in scala di grigi. Gli altri quattro (Vista ingrandita, Vista dimensioni stack, Filtro Wavelet e Mostra grafico a linee) sono in grigio e non si possono premere: **Non ancora disponibili**.

**Contrasto/Luminosità** ha due cursori, ciascuno con la sua etichetta e un campo sopra. Il Contrasto parte da 100 e la Luminosità da 0. **Reimposta** riporta entrambi. **Mantieni** è **Non ancora disponibile**. **Memorizza**, **Ripristina** e **Differenza** conservano e confrontano immagini, vedi [Colore e toni](color-and-tones); *Immagine memorizzata* è bloccata finché non è stato memorizzato qualcosa.

## Salva

Il passo Salva salva lo stack reso nitido con le tue impostazioni di colore e tono. Sopra **Salva immagine** c’è il gruppo **Ritaglio** con **Ritaglia…**: ritaglia l’immagine a un rettangolo al momento del salvataggio, vedi [Ritagliare prima di salvare](save-and-export). Il gruppo **Dimensioni** indica le dimensioni del file e se l’immagine è riflessa o ruotata; i valori si impostano con **Rifletti e ruota** e **Ridimensiona immagine** nel passo Wavelets. **Salva immagine** apre l’elenco dei tipi di file, vedi [Salvare ed esportare](save-and-export). Se il risultato di **Applica tutto** non corrisponde ai valori attuali, il pannello dice che le tue ultime modifiche vengono applicate prima all’intera immagine (Applica tutto). Dopo il salvataggio il passo mostra il nome del file; **Salva immagine** resta disponibile, per un altro tipo di file o un’altra posizione, e **Seleziona un’altra registrazione…** funziona come **Seleziona registrazione**. Con **Invia a Siderea durante il salvataggio** attivo (solo Mac), il gruppo **Siderea** invia ogni immagine salvata a Siderea Viewer, vedi [Salvare ed esportare](save-and-export).
