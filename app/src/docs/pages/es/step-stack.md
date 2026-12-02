---
title: El paso Stack
group: Usar la ventana
order: 6
---
# El paso Stack

Paso 5: suma los mejores frames en una sola imagen más nítida. El paso se abre tras **Conservar mejores frames**. ¿Algún término nuevo? Consulta el [Glosario](glossary).

## Botón

| Botón | Qué hace | Estado |
|---|---|---|
| Stack | Suma los frames que quedan tras Mejores frames. Después se abre el paso Wavelets | Funciona |
| Guardar imagen | Guarda la imagen apilada. Aparece bajo el resultado cuando vuelves a abrir el paso terminado (consulta [Guardar y exportar](save-and-export)) | Funciona |

## Cómo se hace el Stack

1. Cada frame marcado en la Lista de frames se desplaza de vuelta sobre el frame de referencia, el frame en el que definiste los Alignpoints. Con **Derrotar imágenes** activado, cada frame se gira antes de vuelta según la rotación del planeta (consulta más abajo).
2. El desplazamiento no es igual en todas partes. Un planeta que ondula por el seeing se mueve un poco distinto en cada parte de la imagen, así que Siderea Planets toma el movimiento de los Alignpoints **más cercanos** a cada píxel y lo combina. Eso endereza el frame localmente antes de sumarlo. Los movimientos de los puntos solo se siguen mientras los puntos vecinos coinciden entre sí; en frames blandos y borrosos, donde los puntos se dispersan, todo el frame se mueve con un único valor.
3. Los frames desplazados se promedian. El brillo se mantiene como el de los frames, no se suma más allá del rango.

Solo se usan los Alignpoints con una marca en la tarjeta *Alignpoints usados para el Stack* (consulta *Mostrar Alignpoints*).

La suma se guarda con precisión de coma flotante, así que incluso miles de frames de 16 bits se suman sin desbordamiento ni redondeo visible. Los frames se leen y se suman uno tras otro, así que un vídeo largo no tiene que caber en la memoria.

Mientras se ejecuta **Stack**, la barra de estado muestra el progreso y el tiempo. **Cancelar** lo detiene, **Pausar** lo retiene. Cuando termina, la barra de estado dice, por ejemplo, *10 frames apilados · 1024×680*, el rango de valores del resultado se muestra como *Rango de valores 0–255*, y se abre el paso Wavelets.

En el borde de la imagen hay frames que no llegan, porque se desplazaron. Allí cada píxel es el promedio de los frames que sí lo cubren, así que el brillo se mantiene correcto y solo el ruido es un poco mayor.

## Ajustes en el panel del paso

Lo primero que ves: Usar puntos más cercanos y Corregir geometría. Todo lo demás está en **Avanzado**: las otras opciones de apilado y el grupo *Crear AVI*.

| Ajuste | Predeterminado | Estado |
|---|---|---|
| Usar puntos más cercanos | 3 | Funciona. Cuántos de los Alignpoints más cercanos deciden el desplazamiento de un píxel: más da una corrección más suave, menos sigue más de cerca el movimiento local |
| Corregir geometría | activado | Funciona. Desplaza cada parte de la imagen según su propio movimiento; desactivado, todo el frame se mueve con un único valor |
| Igualar el brillo de los frames | desactivado | Funciona. Aclara u oscurece cada frame hasta el brillo del frame de referencia antes de sumar, útil cuando pasan nubes |
| Estirar Histogram tras apilar | desactivado | Funciona. Reparte el Stack por todo el rango una vez hecho (consulta más abajo) |
| Derrotar imágenes | desactivado | Funciona. Gira cada frame de vuelta al punto medio de la grabación (consulta *Derrotar imágenes* más abajo) |
| Ignorar píxeles del borde (px) | 0 | Funciona. Deja fuera del Stack este borde de cada frame |

El Stack siempre tiene el tamaño de los frames.

### Estirar Histogram tras apilar

Un Stack de un planeta es tan brillante como sus frames: el cielo es oscuro y la parte más brillante del planeta suele quedar bastante por debajo del blanco. Con esta casilla, el Stack se estira justo después de hacerlo: su valor más oscuro pasa a ser negro y su valor más claro pasa a ser blanco, y todo lo que hay en medio se reparte de manera uniforme. Se usa el mismo estiramiento para rojo, verde y azul, así que los colores mantienen su equilibrio. Un Stack que no tiene rango (un solo valor de gris en todas partes) se queda como está, y también el que ya llega de negro a blanco.

El Stack estirado es la imagen que enfoca el paso Wavelets y que guarda el paso Stack. Es una forma rápida de ver el detalle tenue; también puedes fijar tú mismo los puntos negro y blanco más tarde con **Histogram** en el paso Wavelets, consulta [Color y tonos](color-and-tones). La casilla se guarda en el archivo de proyecto.

## Derrotar imágenes

Un planeta gira mientras lo grabas: Júpiter una vez cada 9 horas 56 minutos aproximadamente, es decir, 36° por hora, Saturno una vez cada 10 horas 34 minutos, Marte una vez cada 24 horas 37 minutos. En unos pocos minutos, los detalles hacia el borde del disco se mueven varios píxeles y se difuminan en el Stack, y los Alignpoints solo pueden seguir los pequeños desplazamientos de todo el frame. **Derrotar imágenes** gira cada frame de vuelta a un único instante, el punto medio de la grabación, antes de apilarlo. Los detalles del borde del disco se mantienen entonces nítidos. No necesitas datos del telescopio.

Compensa en grabaciones que duran más de uno o dos minutos. Cuando el planeta gira menos de 1° en los frames que conservas, el panel dice *Demasiado corto para importar*, y el resultado apenas cambia.

La casilla se queda como la pusiste cuando abres otra grabación; el planeta y la hora de inicio se vuelven a sugerir para el archivo nuevo.

Ajustes, que se muestran bajo la casilla cuando está activada:

| Ajuste | Qué es |
|---|---|
| Planeta | Júpiter, Saturno o Marte. Siderea Planets sugiere el planeta cuando su nombre está en el nombre del archivo. Decide la velocidad a la que gira el planeta y lo achatado que está |
| Hora de inicio | Cuándo se tomó el primer frame. Rellena todas las partes del campo, la fecha y la hora; el valor cuenta una vez completo. Si falta, Stack se detiene y te dice que lo introduzcas aquí. Solo se pide cuando el archivo no tiene hora para cada frame (la mayoría de los vídeos AVI; los archivos SER de la mayoría de los programas de captura sí tienen las horas y el campo no aparece). El campo muestra la hora de tu ordenador; debajo ves la misma hora en UTC. La sugerencia es la hora en que se guardó el archivo por última vez menos la duración de la grabación, y la línea lo dice: compruébala. Solo importan la fecha y la hora del día con unos pocos minutos de margen, porque deciden cómo se inclina el eje del planeta hacia la Tierra. Con varios vídeos es el inicio del primero; las pausas entre ellos cuentan solas, consulta [Seleccionar una grabación](select-a-recording). |
| Ángulo de cámara (°) | 0 cuando el norte celeste queda arriba en tu imagen (el este queda entonces a la izquierda). Si giraste la cámara, introduce cuánto, en grados en sentido antihorario en la pantalla |
| Imagen especular | Activado cuando tu imagen es un reflejo, como lo produce un único espejo en el camino de la luz: el este queda a la derecha cuando el norte está arriba. Unos ajustes erróneos giran el planeta en el sentido equivocado y empeoran el Stack, así que comprueba el contorno (más abajo) |

Bajo los ajustes, una línea indica *Duración 3 min 12 s · rotación 5,8°*: el tiempo desde el primer hasta el último frame conservado y cuánto gira el planeta en ese tiempo.

En el paso Stack, la imagen muestra el frame de referencia con un contorno naranja: el planeta tal como lo midió Siderea Planets, un contorno discontinuo para el borde exterior de los anillos de Saturno, y una **N** donde apunta el polo norte del planeta. Si el contorno no coincide con el planeta, o la **N** apunta al lado equivocado, corrige el planeta, el ángulo de cámara o el ajuste de imagen especular.

Cómo funciona: el planeta se mide en el frame de referencia (su centro y su radio, a partir del borde del disco; un Marte que no está lleno o los anillos de Saturno no importan). La inclinación y la dirección de su eje en el cielo se calculan a partir de la fecha y la hora, con una precisión de aproximadamente un grado. Cada píxel del disco se rastrea hasta la superficie de la esfera achatada, se gira según la rotación entre la hora del frame y el punto medio de la grabación, y se lee del frame allí. Los píxeles fuera del disco se quedan como están. Los anillos de Saturno no cambian cuando el planeta gira, así que donde pasan por delante del globo no se mueve nada.

Conviene saber:

- El primer y el último frame de una grabación larga son los que más se giran. Una característica que acaba de dar la vuelta al borde del disco no tiene nada que leer, y los píxeles del borde se quedan como están.
- No se tienen en cuenta las nubes que derivan respecto a la superficie (viento) ni las sombras de los anillos.
- El planeta medido tiene que quedar completamente dentro de la imagen en el frame de referencia. Usa el frame más nítido como referencia (*Ir al mejor frame*).
- **Guardar vídeo alineado…** y **Guardar vídeo promediado…** no derrotan.
- Los ajustes se guardan en el archivo de proyecto en una sección propia.

## Casillas del menú Mostrar

En este paso, **Mostrar ▾**, arriba a la derecha de la imagen, contiene: Mostrar imagen completa · Mostrar Alignpoints (muestra la tarjeta *Alignpoints usados para el Stack* con una casilla por punto) · Mostrar gráfico del Stack · Mostrar lista del Stack. Mostrar imagen completa, Mostrar gráfico del Stack y Mostrar lista del Stack figuran como **Aún no disponible**: se encuentran bajo un encabezado con ese nombre en el menú y no se pueden elegir.

## Crear AVI

Bajo **Avanzado** en el paso Stack. Guarda los frames alineados como vídeo, por ejemplo para animaciones u otro software. El vídeo siempre se escribe sin comprimir, con el tamaño del frame de referencia.

| Ajuste | Predeterminado |
|---|---|
| Frecuencia de frames (fps) | 25 |
| Ordenar por calidad (vídeo alineado) | desactivado |
| Promedio de … frames (vídeo promediado) | 5 |

**Guardar vídeo alineado…** escribe como vídeo los frames que quedan tras Mejores frames, **Guardar vídeo promediado…** un promedio móvil de varios de ellos. Los dos se describen en la página [Guardar y exportar](save-and-export). Necesitan que el paso Align esté hecho.
