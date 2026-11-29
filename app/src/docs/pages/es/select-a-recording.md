---
title: Seleccionar una grabación
group: Primeros pasos
order: 2
---
# Seleccionar una grabación

Pulsa **Seleccionar grabación** en el paso *Abrir* (o en la barra de herramientas) y elige una grabación. También puedes soltar un vídeo o una serie de imágenes sobre la ventana, o pulsar **⌘O** (Windows y Linux: **Ctrl+O**). En el Mac también puedes soltar los archivos sobre el icono del Dock o elegir **Abrir con ▸ Siderea Planets** en el Finder. Siderea Planets la lee frame a frame, así que ni siquiera los vídeos largos, con miles de frames, tienen que caber en la memoria.

## Archivos compatibles

| Formato | Extensiones | Qué funciona |
|---|---|---|
| SER | .ser | De 8 a 16 bits, mono y color |
| Vídeo AVI | .avi | Sin comprimir, Lagarith, MJPEG, HuffYUV |
| Imágenes fijas | .bmp .jpg .jpeg .tif .tiff .png | Una imagen, o varias imágenes como una serie |
| Frames FITS | .fit .fits .fts | Una imagen, o varias imágenes como una serie |

> Tu grabación solo se lee, nunca se modifica.

## Paso a paso

1. Pulsa **Seleccionar grabación** en la parte inferior del panel del paso, o arriba a la izquierda de la barra de herramientas. Ambos hacen lo mismo. El panel también enumera los archivos que abriste por última vez en *Grabaciones recientes*; un clic abre uno de ellos.
2. Elige un archivo .ser o .avi, o una o varias imágenes. La lista de tipos de archivo del diálogo ofrece *Vídeo (\*.avi \*.ser)*, *Imágenes fijas (\*.bmp \*.jpg \*.tif \*.png)*, *Frames FITS (\*.fit \*.fits \*.fts)* y *Todos los archivos*. Para abrir una serie de imágenes, selecciona todos sus archivos a la vez en el diálogo, o suéltalos sobre la ventana.
3. La grabación se abre y sigue el paso *Alignpoints*. El nombre, el tamaño, el número de frames y el códec aparecen a la derecha de la barra de pasos, por ejemplo `1024×680 · 10 frames · DIB`. El paso *Abrir* enumera entonces el archivo al detalle: formato, códec, tamaño, profundidad de bits, número de frames, color y frecuencia de frames, y observador, instrumento y telescopio cuando el archivo los tiene.

Dos imágenes auxiliares opcionales, un **Darkframe** y un **Flatfield**, se pueden cargar en el paso *Abrir* una vez abierta la grabación; consulta [Darkframe, Flatfield e imagen de referencia](calibration).

Para abrir otra grabación más tarde, haz clic de nuevo en el paso *Abrir*, o pulsa **Seleccionar grabación** en la barra de herramientas. Una grabación nueva empieza el trabajo de cero; si el Stack o la imagen enfocada no se han guardado, se te pregunta antes (consulta [Guardar y exportar](save-and-export)). **Borrar recientes**, bajo la lista de *Grabaciones recientes*, la vacía. Cuando termines con una grabación, el paso *Abrir* ofrece **Seleccionar otra grabación…**.

## Series de imágenes

Varios archivos de imagen se abren como **una grabación con un frame por archivo**, por ejemplo los frames que una cámara guardó como archivos PNG o TIFF sueltos. Los archivos se ordenan por nombre, con los números contados por su valor, así que `frame2` va antes que `frame10`. El nombre que se muestra en el título de la ventana y en la barra de pasos es el del primer archivo en ese orden, sea cual sea el que elegiste primero. Se pueden mezclar archivos PNG, TIFF, BMP, JPEG y FITS, siempre que cada imagen tenga el mismo tamaño y la misma disposición de color (mono o color) que la primera; de lo contrario, el frame que no encaja se rechaza con un mensaje. Un archivo de vídeo no se puede mezclar con imágenes. Los canales alfa se ignoran, y las imágenes de más de 8 bits se conservan hasta 16 bits.

Encontrarás más detalles sobre los archivos en la página [Formatos admitidos](supported-formats).
