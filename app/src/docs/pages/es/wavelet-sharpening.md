---
title: Enfoque con Wavelets
group: Procesamiento
order: 40
---
# Enfoque con Wavelets

El paso Wavelets resalta el detalle fino de la imagen apilada. Divide la imagen en seis capas, desde las estructuras más finas (capa 1) hasta las más gruesas (capa 6), y te deja reforzar o debilitar cada capa por separado. Este es el paso que convierte un Stack blando en un planeta nítido. ¿Algún término nuevo? Consulta el [Glosario](glossary).

> ¿Nuevo en el paso Wavelets? [Los Wavelets en la práctica](wavelets-in-practice) lo recorre con valores de ejemplo.

> Necesita una imagen apilada, así que funciona en cuanto se ha ejecutado el paso Stack. Los botones del paso se describen en [Wavelets y Guardar](step-wavelets-save).

## Las seis capas

Cada capa tiene un control deslizante de -5,0 a 100,0. El valor del control deslizante es un factor para esa capa:

| Control deslizante | Efecto |
|---|---|
| 1,0 | La capa se queda como está. Es el valor inicial, así que una imagen nueva no cambia |
| Por encima de 1,0 | El detalle de la capa se refuerza, la imagen se ve más nítida |
| Entre 0 y 1,0 | El detalle se debilita |
| 0 | Se elimina la capa |
| Por debajo de 0 | La capa se invierte. Rara vez es útil |

Empieza con las capas 1 a 3 y súbelas poco a poco. Demasiado en la capa 1 hace que el ruido de la imagen crezca junto con el detalle.

Con el filtro gaussiano (predeterminado), la capa 1 contiene las estructuras más finas y el ruido más fino. Cada una de las capas 2 a 6 contiene las estructuras de su propio tamaño y lleva poco del ruido de píxel más fino (de la capa 3 en adelante, casi nada). Así puedes subir las capas 2 y 3 para estructuras medianas, como las bandas de nubes, sin mucho ruido añadido.

## Qué puedes ajustar

Las capas están en la parte superior del paso. El grupo *Ajustes de Wavelets* con **Espaciado de capas**, **Filtro Wavelet**, **Tamaño de la primera capa**, **Incremento de tamaño**, **Ejecutar Aplicar todo automáticamente**, **Conservar valores de capa en un Stack nuevo** y **Mover todos los controles juntos** está en **Avanzado**.

| Control | Qué hace | Valor inicial |
|---|---|---|
| Casilla de una capa | Desactivada deja la capa intacta, diga lo que diga su control deslizante | Activada |
| Control deslizante | Intensidad de la capa. Su valor aparece como texto a la derecha del control deslizante. El botón **Vista previa** de la capa (un ojo) está **Aún no disponible** | 1,0 |
| **Reducir ruido** | Elimina el detalle débil de la capa antes de reforzarla. Lo que cuenta como débil se juzga por el ruido del propio planeta, no por el cielo oscuro que lo rodea, así que el mismo valor actúa igual en un planeta grande y en uno pequeño (un planeta diminuto, por debajo de cerca del 0,1 % de la imagen, se juzga por la imagen entera). 0 es desactivado | 0,00 |
| **Enfocar** | Anchura del suavizado que recorta esta capa de la imagen. Cuanto mayor, más estructura finísima, y ruido, queda en esta capa. 0 no suaviza nada: la capa está vacía y su control deslizante no hace nada. El campo se detiene en 0,5 con el filtro Gaussiano y en 0,16 con Predeterminado; un valor mayor ya no cambiaría nada. La intensidad la fija solo el control deslizante | 0,100 |
| **Espaciado de capas** | Cómo crecen las capas en tamaño: Lineal (de manera uniforme) o Diádico (2^n: se duplica de una capa a otra) | Lineal |
| **Filtro Wavelet** | El suavizado con el que se construyen las capas: Predeterminado (spline B3) o Gaussiano | Gaussiano |
| **Tamaño de la primera capa**, **Incremento de tamaño** | Tamaño de la capa más fina y cuánto crece cada capa siguiente | 1 y 0 |
| **Restablecer Wavelets** | Un enlace junto al encabezado de las capas. Devuelve todo a los valores iniciales | |

Los valores fuera del rango de los controles deslizantes se recortan a ese rango. Reducir ruido admite de 0 a 100. Enfocar admite de 0 hasta el límite del filtro indicado arriba; un proyecto o un esquema con un valor mayor se recorta a ese límite al abrirlo. Cambiar el filtro de Gaussiano a Predeterminado recorta los valores de Enfocar por encima de 0,16 a 0,16; al volver a Gaussiano se quedan en 0,16.

## Quitar el ruido con la capa 1

El ruido más fino está sobre todo en la capa 1. Para quitar más, sube **Enfocar** de la capa 1 de 0,10 a 0,15 y luego a 0,20 (con Predeterminado el campo termina en 0,16), y baja el control deslizante de la capa 1; en 0 la capa se elimina por completo. Cuanto mayor es Enfocar, más ruido queda en la capa 1 y se va con ella, pero también más detalle finísimo. Comprueba el resultado en la vista previa.

## Una imagen algo más oscura

Incluso con todos los controles deslizantes en 1,0, **Aplicar todo** oscurece un poco la imagen, en torno a un uno por ciento en los tonos medios: el resultado pasa por una curva de tono fija. La vista previa también muestra la curva, y también la imagen guardada. **Antes** (en el interruptor **Antes/Después**) muestra el Stack sin ella.

## Color y Enfocar solo el brillo

Las dos casillas **Color** y **Enfocar solo el brillo** deciden cómo se trata el color, en la vista previa y en **Aplicar todo**. Están en la parte superior del paso Wavelets, encima de las capas:

| Color | Enfocar solo el brillo | Resultado |
|---|---|---|
| Activado | Desactivado | El rojo, el verde y el azul se enfocan cada uno por su cuenta |
| Activado | Activado | Solo se enfoca el brillo. El tono y la saturación se quedan como en el Stack, lo que evita que el ruido de color crezca con el detalle |
| Desactivado | | La imagen se reduce primero a grises y el resultado está en escala de grises |

*Enfocar solo el brillo* solo cuenta junto con Color. Ambos están atenuados para grabaciones en escala de grises, donde nada cambia.

## Actualizar vista previa y Aplicar todo

Al mover un control deslizante, la vista previa se actualiza al instante. Solo se calcula el *Preview Area*, un cuadrado de 512×512 píxeles por defecto que puedes cambiar en Ajustes ▸ Preview Area y mostrar con **Mostrar Preview Area**. La barra de estado indica cuánto tardó la última vista previa, por ejemplo *Vista previa calculada en 85 ms*. La vista previa solo se ejecuta en el paso Wavelets: cuando abres Guardar, o vuelves a Wavelets tras **Aplicar todo** con los mismos valores, la imagen de **Aplicar todo** se queda como está. Eso mantiene la vista previa rápida, incluso con imágenes grandes. El área se calcula junto con un pequeño borde a su alrededor, así que lo que ves coincide con el aspecto que tendrá la imagen completa.

**Actualizar vista previa** calcula el Preview Area una vez más con los ajustes actuales. **Aplicar todo**, el botón de la parte inferior del paso, aplica los ajustes a toda la imagen y abre el paso Guardar (puedes cancelarlo o pausarlo, consulta [Progreso, Cancelar y Pausar](progress-cancel-pause)); después, al mover un control deslizante se vuelve a mostrar la vista previa del área sobre la imagen apilada. **Antes** en el interruptor **Antes/Después** muestra la imagen apilada sin ningún cambio, para comparar.

> Con Reducir ruido, la vista previa y **Aplicar todo** usan el mismo valor de ruido, así que la vista previa muestra lo que da **Aplicar todo**.

## Ejecutar Aplicar todo automáticamente, Conservar valores de capa y Mover todos los controles juntos

Estas tres casillas están bajo **Avanzado**, en el grupo *Ajustes de Wavelets*:

| Casilla | Qué hace |
|---|---|
| Ejecutar Aplicar todo automáticamente | Cuando dejas de mover los controles deslizantes durante medio segundo aproximadamente, **Aplicar todo** se ejecuta solo |
| Conservar valores de capa en un Stack nuevo | Conserva los valores de las capas cuando llega una imagen apilada nueva. Sin ella, las capas vuelven a sus valores iniciales. Los valores de capa que vienen de un archivo de proyecto se conservan en cualquier caso para la primera imagen apilada tras **Abrir proyecto…** |
| Mover todos los controles juntos | Al mover un control deslizante se mueven los seis en la misma cantidad |

## Esquemas de Wavelets

**Guardar esquema…** y **Cargar esquema…** piden un archivo y guardan o leen los ajustes del panel. Un esquema de Wavelets es un pequeño archivo `.rwv`, así que los esquemas que hiciste una vez se pueden volver a usar en cualquier sesión posterior. La barra de estado dice entonces *Esquema guardado* o *Esquema cargado* con el nombre del archivo, o el error si el archivo no se pudo escribir o leer. Tras **Cargar esquema…**, la vista previa se calcula con los valores nuevos y el mensaje se mantiene. La lista *Esquemas guardados* está **Aún no disponible**.

## Qué funciona hoy

| Parte | Estado |
|---|---|
| Seis capas con intensidad, Reducir ruido y Enfocar, Espaciado de capas Lineal y Diádico, ambos filtros | Funciona |
| Vista previa del Preview Area, **Actualizar vista previa**, **Aplicar todo** y **Antes/Después** | Funciona |
| **Color** y **Enfocar solo el brillo** en la vista previa y en **Aplicar todo** | Funciona |
| **Guardar esquema…** y **Cargar esquema…** | Funciona |
| Lista **Esquemas guardados** | **Aún no disponible** |
| Botón **Vista previa** de una capa | Atenuado: **Aún no disponible** |
| **Realinear con procesado** | Atenuado: **Aún no disponible** |
| **Stack de nuevo** | Atenuado: **Aún no disponible** |
