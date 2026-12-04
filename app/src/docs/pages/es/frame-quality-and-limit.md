---
title: Calidad de los frames y Mejores frames
group: Usar la ventana
order: 5.2
---
# Calidad de los frames y Mejores frames

No todos los frames son igual de buenos. Tras [Align](align-your-frames), cada frame tiene una calidad, y el paso **Mejores frames** conserva solo los mejores para el Stack. Su botón es **Conservar mejores frames**. ¿Algún término nuevo? Consulta el [Glosario](glossary).

## Calidad

La calidad de un frame indica lo nítido que es. Se mide dentro de las cajas alrededor de los Alignpoints, donde el planeta tiene detalle: cuanto más nítidos son allí los bordes y las marcas, mayor es el valor. Está relacionada con el brillo del frame, así que un frame expuesto durante más tiempo no gana solo por ser más brillante. La imagen se suaviza muy ligeramente antes de medirla, para que el grano de una grabación ruidosa no cuente como detalle.

Solo importan el orden y las proporciones entre frames. El valor no es un porcentaje de nada y no se puede comparar entre dos grabaciones.

Los frames de nitidez casi igual cambian de puesto con facilidad en la clasificación.

## Lista de frames y Gráfico de calidad

Los dos están en el menú **Mostrar ▾**, arriba a la derecha de la imagen (pasos Alignpoints, Align y Mejores frames).

Marca **Mostrar lista de frames** para ver todos los frames, cada uno con una casilla. Tras Align, el mejor frame va primero, con su calidad en porcentaje de la del mejor frame. Quita una marca para dejar un frame fuera del Stack. **Marcar todos** y **Desmarcar todos** cambian todos los frames a la vez.

Marca **Mostrar gráfico de calidad** para ver **Calidad** y **Diferencia** como dos líneas a lo largo de todos los frames, en el orden de la grabación. Una caída de Calidad es un momento borroso. Una Diferencia alta significa que la imagen se deformó, no solo se desplazó. Antes de Align, la tarjeta te pide que ejecutes Align primero.

## Mejores frames

En el paso *Mejores frames* elige qué conservar y pulsa **Conservar mejores frames**. Siempre queda al menos un frame. Mientras se ejecuta, la barra de estado dice, por ejemplo, *Se conservan 8 de 10 frames*.

Bajo los ajustes, el paso muestra la calidad de todos los frames como barras: el frame más nítido a la izquierda y el más borroso a la derecha. Los frames conservados son naranja, los descartados grises, y una línea discontinua marca el límite: horizontal en la calidad elegida para Al menos el % de la mejor calidad, vertical tras el último frame conservado en los demás modos. El gráfico sigue cada cambio del valor al instante, así que puedes ver cuántos frames quedan antes de pulsar **Conservar mejores frames**.

| Modo | Qué se conserva | Campo |
|---|---|---|
| Al menos el % de la mejor calidad | Los frames cuya calidad es al menos esta proporción de la del mejor frame. Con 80, un frame se conserva si es al menos un 80 % tan nítido como el mejor | Valor en porcentaje, predeterminado 80 |
| Mejor % de frames | Esta proporción de todos los frames, los más nítidos, redondeada hacia arriba. Con 10 frames y un 30 %, se conservan tres frames | Valor en porcentaje |
| Mejores frames por punto | Cada Alignpoint conserva sus propios frames más nítidos, esta cantidad: los frames en los que ese punto es más nítido. Un frame se conserva si al menos un punto lo conserva | Número de frames |
| Mejor número de frames | Esta cantidad de frames, los más nítidos | Número de frames, predeterminado 200 |

El número de frames solo se puede indicar en los dos modos que cuentan frames, **Mejores frames por punto** y **Mejor número de frames**. Si el número es mayor que la cantidad de frames, se conservan todos.

**Mejores frames por punto** es adecuado para un planeta cuyas partes son nítidas en frames distintos: el lado izquierdo puede ser mejor en un frame y el derecho en otro. Cada punto juzga solo su propia caja. El paso Stack toma los frames que quedan para toda la imagen.

## Usar el mejor frame como referencia

Definir Alignpoints y Align usan como referencia para todos los demás el frame que se muestra cuando pulsas **Definir Alignpoints**. Una referencia nítida da mejores puntos, y Align acaba de decirte cuál es el frame más nítido. Pulsa **Ir al mejor frame** para usarlo:

1. Ejecuta Align. **Ir al mejor frame** está atenuado hasta entonces.
2. Pulsa **Ir al mejor frame**, bajo el gráfico de calidad en el paso *Mejores frames* o en la tarjeta Lista de frames. El mejor frame, el primero de la clasificación, aparece en la imagen y en la barra de frames, y se abre el paso *Alignpoints*.
3. El panel nombra el frame, por ejemplo *Mejor frame: 295. Vuelve a ejecutar Definir Alignpoints y Align para alinear todos los frames con este.* El número es el que muestra la barra de frames.
4. Pulsa **Definir Alignpoints de nuevo** y después **Align de nuevo**, y ejecuta otra vez **Conservar mejores frames** y **Stack**.

El salto no descarta nada: la valoración, la elección de frames y el Stack se quedan como están hasta que ejecutes **Definir Alignpoints** de nuevo. La nueva alineación los sustituye entonces, consulta [Alinear los frames](align-your-frames). Si pasas a otro frame antes de pulsar **Definir Alignpoints**, ese frame pasa a ser la referencia.

## Tras Conservar mejores frames

La barra de estado indica cuántos frames se apilarán y lo bueno que es el más débil, por ejemplo *Se apilarán 8 frames · el más débil conservado: 72 %* (la calidad del frame más débil que se conserva, en porcentaje del mejor). Se abre el paso *Stack*. Los Alignpoints se muestran ahora como anillos amarillos. El trazo verde de cada anillo muestra a qué distancia está ese punto de donde lo coloca el movimiento de todo el frame, en promedio sobre los frames que quedan, ampliado cuatro veces para que se vea. Un trazo corto indica una imagen estable, uno largo una imagen deformada en ese punto. Puedes hacer clic de nuevo en el paso *Mejores frames*, cambiar el modo y pulsar **Conservar mejores frames de nuevo**; eso descarta un Stack existente. También puedes ejecutar de nuevo **Definir Alignpoints** o **Align**, lo que descarta también la elección de frames, consulta [Alinear los frames](align-your-frames).
