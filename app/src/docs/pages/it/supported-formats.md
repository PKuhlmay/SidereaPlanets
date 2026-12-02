---
title: Formati supportati
group: Riferimento
order: 10
---
# Formati supportati

Cosa Siderea Planets sa leggere oggi. Tutto ciò che è pianificato ma ancora non funziona è segnato **Non ancora disponibile**.

## SER

Video grezzo delle camere astronomiche. Profondità da 8 a 16 bit, mono come pure colore RGB e BGR. I dati Bayer vengono mantenuti come dati grezzi insieme al loro schema. Si aprono anche i video registrati con INDI.

## AVI

| Variante | Stato |
|---|---|
| Non compresso (8 bit con palette, 24 e 32 bit), compresi i file grandi in più segmenti | Funziona |
| Lagarith | Funziona |
| MJPEG | Funziona |
| HuffYUV | Funziona |
| MPEG (.mpg, .mpeg) | Non ancora disponibile |

Più file SER o AVI aperti insieme si susseguono come un’unica registrazione, vedi [Selezionare una registrazione](select-a-recording).

## Immagini singole

Immagini singole in formato BMP, JPEG, TIFF, PNG e FITS. Un file si apre come registrazione di un solo frame. Più file, selezionati insieme nella finestra di dialogo o trascinati sulla finestra, si aprono come un’unica serie con un frame per file, in ordine naturale per nome (`frame2` prima di `frame10`).

| Formato | Estensioni | Note |
|---|---|---|
| BMP, JPEG, TIFF, PNG | .bmp, .jpg .jpeg, .tif .tiff, .png | 8 bit e oltre (fino a 16 bit), mono e a colori; il canale alfa viene ignorato |
| FITS | .fit, .fits, .fts | Mono e a colori (tre piani) |

Tutti i frame di una serie devono avere le dimensioni e il formato colore del primo. Vedi [Selezionare una registrazione](select-a-recording).

## File di schema Wavelet

Le impostazioni dei livelli delle Wavelets si possono memorizzare in piccoli file `.rwv`, vedi [Nitidezza con le Wavelets](wavelet-sharpening). I file di progetto finiscono in `.sidereaplanets`, vedi [Salvare ed esportare](save-and-export).
