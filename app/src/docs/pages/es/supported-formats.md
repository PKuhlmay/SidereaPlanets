---
title: Formatos admitidos
group: Referencia
order: 10
---
# Formatos admitidos

Lo que Siderea Planets puede leer hoy. Todo lo que está previsto pero todavía no funciona está marcado como **Aún no disponible**.

## SER

Vídeo sin procesar de cámaras de astronomía. Profundidades de bits de 8 a 16 bits, mono y también color RGB y BGR. Los datos Bayer se conservan como datos sin procesar junto con su patrón. También se abren los vídeos grabados con INDI.

## AVI

| Variante | Estado |
|---|---|
| Sin comprimir (8 bits con paleta, 24 y 32 bits), incluidos archivos grandes en varios segmentos | Funciona |
| Lagarith | Funciona |
| MJPEG | Funciona |
| HuffYUV | Funciona |
| MPEG (.mpg, .mpeg) | Aún no disponible |

Varios archivos SER o AVI abiertos juntos se suceden como una sola grabación, consulta [Seleccionar una grabación](select-a-recording).

## Imágenes individuales

Imágenes fijas en formato BMP, JPEG, TIFF, PNG y FITS. Un archivo se abre como una grabación de un solo frame. Varios archivos, seleccionados juntos en el diálogo o soltados sobre la ventana, se abren como una serie con un frame por archivo, en orden natural por nombre (`frame2` antes de `frame10`).

| Formato | Extensiones | Notas |
|---|---|---|
| BMP, JPEG, TIFF, PNG | .bmp, .jpg .jpeg, .tif .tiff, .png | 8 bits y más (hasta 16 bits), mono y color; el canal alfa se ignora |
| FITS | .fit, .fits, .fts | Mono y color (tres planos) |

Todos los frames de una serie deben tener el tamaño y la disposición de color del primero. Consulta [Seleccionar una grabación](select-a-recording).

## Archivos de esquema de Wavelets

Los ajustes de las capas de Wavelets se pueden guardar en pequeños archivos `.rwv`, consulta [Enfoque con Wavelets](wavelet-sharpening). Los archivos de proyecto terminan en `.sidereaplanets`, consulta [Guardar y exportar](save-and-export).
