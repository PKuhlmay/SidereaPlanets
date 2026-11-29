---
title: Darkframe, Flatfield e imagen de referencia
group: Usar la ventana
order: 4.5
---
# Darkframe, Flatfield e imagen de referencia

Tres extras opcionales que hacen el resultado más limpio. Ninguno es necesario para un primer Stack. ¿Un término nuevo? Consulta el [Glosario](glossary).

## Darkframe y Flatfield

Una cámara añade un poco a cada imagen que no tiene nada que ver con el cielo: píxeles calientes y un leve resplandor del sensor. Y el telescopio no ilumina la imagen de forma uniforme: las esquinas son más oscuras y el polvo del sensor proyecta pequeñas sombras. Dos imágenes auxiliares corrigen esto:

- Un **darkframe** es una imagen tomada con la lente tapada, con los mismos ajustes de cámara (exposición, ganancia, temperatura) que la grabación. Muestra solo lo que añade la cámara.
- Un **flatfield** es una imagen de una superficie iluminada de forma uniforme (una pantalla blanca o una camiseta sobre la parte delantera del telescopio) tomada con la misma óptica y el mismo enfoque. Muestra cómo decae la luz y dónde está el polvo.

Ambos se cargan en el paso **Abrir**, en el grupo **Calibración**, una vez abierta una grabación. Pulsa **Cargar…** en la fila del darkframe o del flatfield y elige el archivo. Puede ser:

- una imagen (BMP, JPEG, TIFF, PNG o FITS), o
- un vídeo (AVI o SER), o varias imágenes seleccionadas juntas. Siderea Planets toma entonces el **promedio** de todos sus frames, que tiene menos ruido que cualquier imagen individual.

El archivo debe tener el tamaño y la disposición de color de la grabación (el mismo ancho, el mismo alto, y color o gris como la grabación). De lo contrario se rechaza, y el mensaje nombra ambos tamaños. **Reemplazar…** carga otro archivo, **Quitar** lo elimina de nuevo. Si abres otra grabación, un darkframe o un flatfield se conserva cuando encaja con la nueva grabación y se descarta cuando no.

### Qué se hace con ellos

Cada frame se corrige en el momento en que se lee, en este orden:

1. El darkframe se resta del frame, píxel a píxel. Un píxel no puede quedar más oscuro que el negro.
2. El frame se divide por el flatfield. Antes, el flatfield se **normaliza**: cada canal de color se divide por su propio promedio, de modo que el promedio del flatfield pasa a ser 1. Así el flatfield uniformiza la luz pero no cambia el brillo general. Dividir cada color por su propio promedio también elimina una dominante de color de la luz que usaste para el flatfield. Donde el flatfield es muy oscuro (un píxel muerto, menos de una décima parte de su promedio), se trata como una décima parte, de modo que un frame nunca se amplifica ahí.

El resultado queda limitado al rango del negro al blanco. El darkframe **no** se resta del flatfield: si tu flatfield necesita su propio darkframe, réstalo antes y carga el flatfield terminado.

Los frames corregidos son los que ves en el área de imagen y los que usan todos los pasos posteriores: Definir Alignpoints, Align, Conservar mejores frames, Stack y los dos vídeos **Guardar vídeo alineado…** y **Guardar vídeo promediado…**. Tu archivo de grabación nunca se modifica.

Cargar, reemplazar o quitar un darkframe o un flatfield cambia todos los frames, así que Align, Conservar mejores frames, Stack y todo lo posterior se descartan y tienen que ejecutarse de nuevo. Los Alignpoints se mantienen.

## Imagen de referencia

Normalmente, el frame que se muestra al pulsar **Definir Alignpoints** es la referencia: los Alignpoints se colocan sobre él y todos los demás frames se alinean con él. Una **imagen de referencia** sustituye ese frame por una imagen que cargas. Uso típico: una imagen más nítida de la misma grabación, por ejemplo el Stack de una ejecución anterior guardado con **Guardar imagen** en el paso Stack, para que los frames se alineen con una imagen nítida y no con un frame ruidoso.

Cárgala en el paso **Alignpoints**, en **Avanzado**, dentro del grupo **Imagen de referencia**. La imagen de referencia:

- debe ser un solo archivo de imagen (BMP, JPEG, TIFF, PNG o FITS) con exactamente el ancho, el alto y la disposición de color de la grabación;
- se usa tal como es: no se le aplican un darkframe ni un flatfield, porque es una imagen terminada;
- se muestra en el área de imagen en el paso Alignpoints (y en el paso Stack hasta que hay un Stack) con la etiqueta *Imagen de referencia*, en lugar de un frame; la barra de frames no se muestra en el paso Alignpoints mientras está ahí;
- es donde **Definir Alignpoints** coloca los Alignpoints, sea cual sea el frame mostrado;
- es aquello con lo que **Align**, **Stack**, **Guardar vídeo alineado…** y **Guardar vídeo promediado…** alinean todos los frames. El Stack queda donde está el planeta en la imagen de referencia, e **Igualar el brillo de los frames** nivela los frames al brillo de la imagen de referencia;
- con **Derrotar imágenes** activado, cuenta como tomada en el punto medio de la grabación, el momento al que se giran todos los frames. El planeta se mide sobre ella.

Cargar o quitar una imagen de referencia descarta los Alignpoints y todo lo construido sobre ellos (Align, Conservar mejores frames, Stack y los pasos posteriores): los puntos se colocaron sobre la referencia anterior. Definir Alignpoints tiene que ejecutarse de nuevo.

## Archivo de proyecto

Un proyecto recuerda los archivos del darkframe, del flatfield y de la imagen de referencia (sus rutas, no las imágenes). Al abrir el proyecto, Siderea Planets los carga de nuevo; un archivo que se ha movido o eliminado se nombra en la barra de estado y se omite, y el resto del proyecto se abre. Consulta [Guardar y exportar](save-and-export).
