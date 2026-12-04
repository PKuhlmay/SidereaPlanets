---
title: El área de imagen
group: Usar la ventana
order: 4
---
# El área de imagen

La imagen está sobre un fondo oscuro, en el centro de la ventana. Muestra el frame en el que estás (pasos Alignpoints, Align, Mejores frames y, hasta que existe el Stack, Stack), la imagen apilada (Stack, una vez hecho el Stack) y la imagen enfocada (Wavelets y Guardar). Arriba a la izquierda, una etiqueta indica cuál es: *Frame 3 de 10*, *Stack de 8 frames* o *Stack enfocado*. Antes de abrir una grabación, el área dice *Selecciona una grabación o suelta aquí un vídeo o imágenes*; cuando todavía no hay nada que mostrar, dice *Aún no hay imagen que mostrar*.

## Menú Mostrar

En el Mac, las mismas casillas están en la barra de menús, en **Visualización ▸ Mostrar imagen**.

**Mostrar ▾**, arriba a la derecha de la imagen, contiene las casillas que deciden qué se muestra sobre la imagen. Cuáles contiene depende del paso:

| Pasos | Casillas |
|---|---|
| Alignpoints, Align, Mejores frames | Mostrar imagen completa · Mostrar región · Mostrar Alignpoints (activado) · Mostrar datos de Align · Mostrar lista de frames · Mostrar gráfico de calidad · Mostrar prefiltro |
| Stack | Mostrar imagen completa · Mostrar Alignpoints · Mostrar gráfico del Stack · Mostrar lista del Stack |
| Wavelets, Guardar | Mostrar imagen completa · Mostrar Alignpoints · Mostrar Preview Area |
| Abrir | Sin menú |

**Mostrar imagen completa**, **Mostrar datos de Align**, **Mostrar prefiltro**, **Mostrar gráfico del Stack** y **Mostrar lista del Stack** figuran como **Aún no disponible**: se encuentran bajo un encabezado con ese nombre al final del menú y no se pueden elegir. **Mostrar región** está bloqueada hasta que dibujes una región.

En el paso Wavelets, **Ajustar ›** está a la izquierda de **Mostrar ▾**. Oculta y muestra el panel de ajustes de la derecha; la imagen aprovecha entonces el espacio que queda libre.

## Zoom y desplazamiento

| Acción | Cómo |
|---|---|
| Zoom | Rueda del ratón, o **−** y **+** en la barra de zoom. La rueda hace zoom alrededor del puntero. En el Mac: pellizca en el trackpad, o mantén **⌥** o **⌘** y desplázate, para hacer zoom alrededor de los dedos o del puntero; **⌘+** y **⌘-** en el menú **Visualización** (Windows y Linux: **Ctrl+más** y **Ctrl+menos**) hacen zoom alrededor del centro. En el Mac, la rueda del ratón sin tecla no hace zoom |
| Desplazar | Arrastra la imagen. En el Mac, desplazarse con dos dedos también la mueve |
| Ajustar | **Ajustar** en la barra de zoom muestra la imagen completa (**⌘0**, Windows y Linux **Ctrl+0**) |
| 100 % | Haz clic en la escala de la barra de zoom (**⌘1**, Windows y Linux **Ctrl+1**). Muestra el zoom en porcentaje de los píxeles de la imagen |
| Ajustar o 100 % | Haz doble clic en la imagen (doble toque con un dedo en el trackpad): desde la vista ajustada hace zoom al 100 % alrededor del puntero; desde cualquier otro zoom vuelve a ajustar la imagen. No mientras dibujas una región o editas el rectángulo de recorte |

El puntero muestra lo que hace un arrastre: una mano abierta sobre la imagen (cerrada mientras la mueves), una cruz mientras dibujas una región o un rectángulo de recorte, y la flecha de cambio de tamaño del borde o la esquina que está bajo el puntero en el rectángulo de recorte. Donde no hay imagen, el puntero sigue siendo una flecha.

Una grabación empieza ajustada y sigue el tamaño de la ventana hasta que haces zoom o la mueves (un clic en la imagen sin arrastrar no cuenta). Cada vez que pasas a otro paso, la imagen se vuelve a ajustar, porque el espacio a su alrededor cambia de un paso a otro. Por encima del 200 %, los píxeles sueltos se muestran como cuadrados.

## Imágenes volteadas y giradas

Con **Voltear y girar** (panel de ajustes) los pasos Wavelets y Guardar muestran la imagen reflejada y girada tal como se guardará; un ángulo libre agranda el lienzo, con esquinas negras salvo que **Recortar al ajustar** esté activado, y la imagen vuelve a ajustarse al área. Las marcas que pertenecen al Stack, los Alignpoints y el Preview Area, no se dibujan sobre una imagen así. **Antes/Después** y **Ver comparación** muestran el Stack volteado y girado del mismo modo. **Cambiar tamaño de imagen** no cambia la imagen del área, consulta [Color y tonos](color-and-tones).

## Antes y después

En los pasos Wavelets y Guardar, la barra de zoom tiene un interruptor **Antes/Después**. En la posición *Antes*, la ventana muestra el Stack tal como estaba antes del enfoque; vuelve a cambiar para ver la imagen enfocada. Las dos vistas se diferencian en cuanto has pulsado **Actualizar vista previa** o **Aplicar todo**. Para ver ambas a la vez, pulsa **Ver comparación** en el panel de ajustes: un divisor parte la imagen en el Stack a la izquierda y el resultado a la derecha, consulta [Color y tonos](color-and-tones). Al pulsar **Antes/Después** termina.

## Marcas sobre la imagen

| Marca | Cuándo |
|---|---|
| Puntos rojos | Alignpoints tras Definir Alignpoints, con **Mostrar Alignpoints** en el menú Mostrar |
| Anillos amarillos con un trazo verde | Alignpoints tras Conservar mejores frames, con **Mostrar Alignpoints** (Stack, Wavelets, Guardar). El trazo muestra el desplazamiento del punto, ampliado |
| Cuadrado naranja discontinuo | El Preview Area en los pasos Wavelets y Guardar, con **Mostrar Preview Area**. Su tamaño viene de **Ajustes ▸ Preview Area** |

Las marcas se mueven y se amplían con la imagen.

## Tarjetas sobre la imagen

Lista de frames, Gráfico de calidad y Alignpoints usados para el Stack son pequeñas tarjetas en la esquina superior derecha de la imagen, bajo el botón **Mostrar ▾**, una debajo de otra. Una tarjeta se muestra mientras su casilla del menú Mostrar está marcada. La cruz de la tarjeta quita la marca. Las tarjetas no se pueden mover.

## Posición

En los pasos Wavelets y Guardar, la barra de estado muestra el píxel que hay bajo el puntero, por ejemplo `X=200 Y=201 Stack=10`.
