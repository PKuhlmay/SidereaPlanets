---
title: Aggiornamenti
group: Usare la finestra
order: 8.5
---
# Aggiornamenti

Siderea Planets può cercare una nuova versione e installarla per te. Le nuove versioni vengono pubblicate come rilasci su GitHub; l’app le trova lì.

## Cercare una nuova versione

- **All’avvio.** Quando l’app si avvia cerca una nuova versione, al massimo una volta al giorno. Lo disattivi con **Impostazioni ▸ Cerca aggiornamenti automaticamente**. Se il computer è offline, questa verifica non dice nulla; riprova al prossimo avvio in un altro giorno.
- **A mano.** **Cerca aggiornamenti…** cerca subito, quando vuoi. Sul Mac si trova nel menu **Siderea Planets**; su Windows e Linux si trova nel menu **Impostazioni** della barra degli strumenti. Il risultato compare nella barra di stato: *Siderea Planets è aggiornato*, oppure una nota che la verifica non ha funzionato (ad esempio perché sei offline). È bloccato mentre è in corso un calcolo.

## La finestra di dialogo

Quando c’è una nuova versione, una finestra di dialogo mostra il suo numero e le novità (le note di rilascio). Hai tre scelte:

- **Installa e riavvia** scarica l’aggiornamento, lo installa e avvia di nuovo Siderea Planets. Il pulsante è bloccato mentre è in corso un calcolo (Align, Stack, Wavelets …); la sua descrizione lo dice. Attendi che il calcolo sia terminato, oppure annullalo. Il lavoro non salvato non viene salvato per te: usa prima **Salva progetto…** se vuoi conservare la sessione.
- **Più tardi** chiude la finestra di dialogo. La verifica automatica propone la stessa versione di nuovo il giorno dopo.
- **Salta questa versione** chiude la finestra di dialogo e la verifica automatica non menziona più questa versione. Una versione più recente viene comunque proposta. **Cerca aggiornamenti…** mostra sempre la versione più recente, saltata o no.

L’aggiornamento viene verificato con una firma prima di essere installato; un download modificato lungo la strada viene rifiutato.

## Cosa fa ogni installazione

| Installazione | Si aggiorna da sola |
|---|---|
| App per macOS | sì |
| Programma di installazione per Windows | sì |
| Versione portatile per Windows (lo ZIP) | no |
| AppImage per Linux | sì |
| Pacchetto `.deb` per Linux | no |

Il pacchetto `.deb` appartiene al tuo gestore di pacchetti, e la versione portatile per Windows è un singolo EXE che non è mai stato installato, quindi Siderea Planets non può sostituire né l’uno né l’altra. La finestra di dialogo ti informa comunque della nuova versione, con l’indirizzo della pagina dei rilasci: scarica il nuovo `.deb` e installalo come prima, oppure decomprimi il nuovo ZIP sopra il vecchio. Se vuoi un’app che si aggiorna da sola, usa il programma di installazione per Windows oppure, su Linux, l’AppImage.
