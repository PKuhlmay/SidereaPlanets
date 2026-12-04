---
title: Avanzamento, Annulla e Pausa
group: Usare la finestra
order: 9
---
# Avanzamento, Annulla e Pausa

Align, Stack e Applica tutto possono richiedere un po’ di tempo. Mentre uno di essi è in corso, la finestra mostra a che punto è e ti permette di fermarlo.

## Mentre un passo è in corso

| Dove | Cosa vedi |
|---|---|
| Barra di stato, primo campo | Una barra di avanzamento con la percentuale completata. Torna vuota quando il passo è finito, sia che sia terminato, sia stato annullato o sia fallito |
| Barra di stato, secondo campo | Cosa sta succedendo, ad esempio *Allineamento del frame: 4* |
| Barra di stato, ultimo campo | *Tempo trascorso* e *Tempo rimasto* |
| Titolo della finestra | Passo e percentuale, ad esempio `Siderea Planets · Align 40%` |
| Barra dei passi | Nessun passo si può aprire |
| Pulsante in basso nel pannello del passo | Bloccato. Solo **Annulla** è a tinta piena |

## Annulla e Pausa

**Annulla** diventa arancione mentre un passo è in corso e lo interrompe (**⌘.**, Windows e Linux **Ctrl+.**); la barra di stato dice allora *Annullato*. **Pausa** (**⌘P**, Windows e Linux **Ctrl+P**) mette in pausa il passo e dice **Riprendi** finché non lo premi di nuovo; il tempo trascorso non conta mentre è in pausa. Fuori da un passo entrambi i pulsanti sono bloccati.

## Messaggi

Il terzo campo della barra di stato mostra il risultato dell’ultimo passo, ad esempio *Allineamento terminato*. Anche un problema viene mostrato lì, nella forma *‹Passo›: operazione non riuscita (‹motivo›)*, ad esempio *Align: operazione non riuscita (…)*. Un controllo la cui funzione non è ancora realizzata è attenuato e dice *Non ancora disponibile* nella sua descrizione.

Quando un’esecuzione termina con successo, il passo successivo si apre da solo. Se annulli, il passo resta dov’è.

## Applica tutto e Aggiorna anteprima

**Applica tutto** (passo Wavelets) si può fermare e mettere in pausa come Align e Stack. Lavora livello per livello e controlla tra un livello e l’altro, quindi **Annulla** e **Pausa** hanno effetto dopo il livello in corso di calcolo; su un’immagine grande è un attimo. La barra di avanzamento conta i livelli. Un **Applica tutto** annullato non cambia nulla: l’immagine mantiene il risultato dell’esecuzione precedente, e **Salva immagine** scrive ancora quello, non un risultato a metà.

**Aggiorna anteprima** calcola solo la Preview Area, il che richiede una frazione di secondo, quindi non viene fermato a metà. **Annulla** scarta il risultato quando arriva, e l’immagine resta com’era.
