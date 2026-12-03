---
title: Color y tonos
group: Procesamiento
order: 41
---
# Color y tonos

Después de apilar, el paso Wavelets tiene un conjunto de herramientas para corregir el color y el brillo del resultado. Están en el panel **Ajustes de imagen** de la derecha (se muestra u oculta con **Ajustar ›** en la parte superior del área de imagen): cada botón abre una pequeña tarjeta sobre la imagen, y la imagen sigue cada cambio al instante. ¿Un término nuevo? Consulta el [Glosario](glossary).

| Herramienta | Qué hace |
|---|---|
| RGB Align | Desplaza los canales rojo, verde y azul unos respecto a otros |
| Mezcla de color | Construye cada canal de color a partir de una mezcla de rojo, verde y azul |
| RGB Balance | Hace un canal más fuerte o más débil, también de forma automática |
| Histogram | Fija el punto negro y el punto blanco y así estira el rango de brillo de la imagen |
| Gamma | Aclara u oscurece los tonos medios |
| Contraste/Brillo | Reparte los tonos y los desplaza hacia arriba o hacia abajo |
| Reducción de ruido/anillos | Suaviza el ruido y atenúa el anillo oscuro junto a los bordes brillantes |
| Enmascarado | Limita el enfoque al planeta, de modo que el cielo queda como está en el Stack |
| Recordar, Restaurar, Diferencia | Conservan una imagen y la comparan con aquella en la que estás trabajando |
| Ver comparación | Muestra el Stack y el resultado lado a lado en una sola imagen, con un divisor que arrastras |
| Voltear y girar | Refleja la imagen y la gira 90° o cualquier ángulo |
| Cambiar tamaño de imagen | Hace más grande o más pequeña la imagen guardada, según un porcentaje o a un tamaño en píxeles |

**Recortar** abre una herramienta propia, consulta [Recortar antes de guardar](save-and-export). Los otros cuatro botones de **Ajustes de imagen** (Ver ampliado, Ver tamaño del Stack, Filtro Wavelet y Mostrar gráfico de líneas) aparecen atenuados y no se pueden pulsar: **Aún no disponible**.

## Cómo funcionan las tarjetas

- Un botón de **Ajustes de imagen** permanece pulsado mientras su tarjeta está abierta. Púlsalo de nuevo, o pulsa la cruz de la tarjeta, para cerrarla.
- Al cerrar una tarjeta se conservan sus valores. **Restablecer** en la tarjeta devuelve los valores a su estado inicial, de modo que la imagen no cambia.
- Todos los valores se aplican a la imagen apilada (o enfocada) en este orden: Reducir anillos, Reducir ruido, Enmascarado, RGB Align, Mezcla de color, RGB Balance, Histogram, Gamma, Contraste/Brillo. **Antes** muestra la imagen sin ninguno de ellos. Voltear y girar, Recortar y Cambiar tamaño de imagen vienen después, en ese orden, y solo cuando se escribe un archivo (Voltear y girar también está en la imagen que ves en pantalla).
- Los valores cambian lo que muestra la ventana, y **Guardar imagen** en el paso Guardar escribe la imagen con ellos aplicados. **Aplicar todo** no los incluye: la imagen enfocada se queda como está y las tarjetas se aplican encima.
- RGB Align y RGB Balance necesitan una imagen en color. Con una grabación en escala de grises aparecen atenuados. Mezcla de color también funciona con imágenes en escala de grises, consulta más abajo.
- Las tarjetas actúan sobre la imagen apilada, o sobre la enfocada cuando ya hay una. Al pulsar **Actualizar vista previa** o **Aplicar todo** aparece una nueva imagen enfocada en la ventana; las tarjetas se aplican entonces a esa imagen.

## Reducción de ruido/anillos

El enfoque con Wavelets resalta el detalle, pero también refuerza el ruido y puede dejar un anillo oscuro en el cielo junto al borde brillante de un planeta. Esta tarjeta limpia ambas cosas. Necesita un Stack, porque compara la imagen enfocada con el Stack a partir del cual se hizo.

- **Reducir ruido (%)** elimina el ruido conservando los bordes y las estructuras débiles, como las bandas de nubes. La intensidad se mide frente al ruido real de tu imagen sobre el planeta, de modo que el mismo porcentaje actúa de forma comparable con ruido fuerte o débil y en planetas grandes y pequeños (un planeta diminuto, por debajo de cerca del 0,1 % de la imagen, se juzga por la imagen entera). También alcanza las manchas de ruido de unos pocos píxeles, las zonas granuladas que aparecen al subir las capas 2 y 3 de los Wavelets, no solo el grano de un solo píxel. 0 es desactivado y deja la imagen exactamente como estaba; 100 elimina todo lo que parece ruido, lo que puede hacer que el detalle fino se vea liso. Empieza en torno a 40, prueba de 30 a 60 y mira el planeta con zoom al 100 %; bájalo si las marcas finas empiezan a verse lisas. El ruido que queda tras subir mucho las capas 1 a 3 se trata mejor aquí; para el grano más fino, consulta también el campo Reducir ruido de la capa 1 en las capas de Wavelets.
- **Reducir anillos (%)** busca los píxeles que el enfoque ha vuelto más oscuros que cualquier cosa que el Stack sin enfocar tuviera cerca, y los eleva de nuevo hacia ese nivel. Solo actúa junto a bordes fuertes, así que el detalle del planeta, como las bandas, se mantiene tan nítido como lo dejaste. 100 devuelve el anillo por completo al nivel del Stack; 0 es desactivado.
- **Radio (px)** (de 1 a 10, predeterminado 4) es la distancia a un borde a la que se busca el anillo. Usa aproximadamente la anchura del anillo que ves.
- **Restablecer** lo devuelve todo a desactivado.

Reducir anillos solo eleva píxeles y nunca oscurece ninguno. Si el anillo sigue ahí, sube primero el radio y después la cantidad.

## Enmascarado

Una máscara le dice al enfoque dónde puede actuar. Con la máscara activada, la imagen solo se enfoca donde el Stack sin enfocar es más claro que el **Umbral**; en el resto, normalmente el cielo, ves el Stack tal como era. Así el ruido del cielo no entra en el resultado.

1. Pulsa **Mostrar máscara**. La parte que se enfocará se tiñe de azul sobre la imagen. Esto solo cambia lo que ves en la ventana, no la imagen.
2. Mueve **Umbral** (0 es negro, 255 es blanco) hasta que el azul cubra el planeta y no el cielo.
3. **Suavizado (px)** suaviza el borde de la máscara a lo largo de algunos píxeles, para que no haya un escalón visible entre la parte enfocada y la no enfocada. 0 da un borde duro.
4. Activa **Usar máscara**. Desactiva **Mostrar máscara** para ver el resultado.
5. **Invertir** enfoca la parte oscura en lugar de la clara. **Restablecer** devuelve la tarjeta a desactivado.

Mientras **Mostrar máscara** está activado, el área de imagen muestra la máscara en lugar de la imagen. **Antes** sigue mostrando el Stack.

## RGB Align

El aire actúa como un prisma débil: bajo en el cielo, la imagen roja y la azul de un planeta no están en el mismo lugar, lo que da un borde rojo en un lado y uno azul en el otro. RGB Align vuelve a poner los canales unos sobre otros.

1. Pulsa **Auto**. Siderea Planets busca el desplazamiento del rojo y del azul que pone sus bordes sobre los bordes del verde, y rellena los campos. **Desplaz. máx. (px)** (predeterminado 5) es hasta dónde busca.
2. Revisa el limbo del planeta. Si queda un halo de color, cambia a mano los campos **X (px)** e **Y (px)** de un canal, en pasos de 0,1 píxel.
3. **Restablecer** devuelve todos los canales a su sitio.

Un valor positivo de **X (px)** mueve un canal hacia la derecha y un valor positivo de **Y (px)** lo mueve hacia abajo. Las flechas a la derecha de un campo, o las teclas arriba y abajo mientras el campo está seleccionado, cambian el valor en 0,1 píxel; también puedes escribir un valor, de −20 a 20. El desplazamiento puede tener decimales: el canal se mueve entonces con una interpolación suave que conserva su detalle fino. La imagen conserva su tamaño y en el borde se repite el último píxel. Los desplazamientos se guardan en el archivo de proyecto.

Auto compara los bordes de los canales, no su brillo, así que también funciona cuando el planeta es mucho más oscuro en azul que en rojo. Necesita un planeta u otra estructura con bordes: en una imagen plana no hay nada que encontrar y los valores quedan en 0. Si el mejor desplazamiento está justo en el extremo de **Desplaz. máx. (px)**, sube ese valor y pulsa **Auto** de nuevo.

## Mezcla de color

Cada color del resultado se construye a partir de los colores de la imagen. La tarjeta tiene una cuadrícula de 3 × 3: para cada una de las tres salidas (**Salida Rojo**, **Salida Verde**, **Salida Azul**) hay un control deslizante y un campo por canal de entrada (**Rojo**, **Verde**, **Azul**), en porcentaje de −200 a 200. La salida es la suma de las tres entradas, cada una multiplicada por su porcentaje.

- Los valores iniciales son 100 en la diagonal (rojo en la salida roja, verde en la salida verde, azul en la salida azul) y 0 en todo lo demás. Eso deja la imagen como está.
- **Preajuste** establece los nueve valores a la vez: *Neutro* (los valores iniciales), *Intercambiar rojo y azul*, *Gris de luminancia* (las tres salidas muestran el brillo de la imagen en color) y *Rojo a todos los canales* (para datos tomados con un solo filtro, por ejemplo un filtro de paso infrarrojo).
- **Conservar brillo** escala cada píxel después de la mezcla para que conserve el brillo que tenía antes. Sin esta opción, una mezcla que suma más de 100 % hace la imagen más clara y una que suma menos la hace más oscura. Un píxel que se mezcla a negro se vuelve gris con su brillo anterior.
- La mezcla solo puede añadir o quitar luz: un resultado por debajo de 0 pasa a ser 0, y un resultado por encima del blanco se recorta. Con **Conservar brillo** activado, un píxel muy brillante que se recorta puede cambiar un poco de color.
- **Restablecer** devuelve los valores iniciales.

Usos típicos: una dominante de color igual en todos los canales (reduce la proporción del canal demasiado fuerte en las otras salidas), datos de una cámara monocroma o de un filtro de paso infrarrojo en el que un canal lleva la imagen (*Rojo a todos los canales*, y después da a cada salida su propia proporción para un tinte de falso color), o una prueba rápida de otro aspecto de color. En una grabación en escala de grises las tres entradas son iguales, así que cada salida recibe simplemente su propio porcentaje total, lo que tiñe la imagen.

## Voltear y girar

Los planetas suelen guardarse con el norte arriba, o con la orientación de una carta o de otra imagen del mismo planeta. Esta tarjeta refleja la imagen y la gira, y la imagen muestra el resultado al instante, así que ves lo que se guardará.

- **Voltear** tiene dos interruptores: **Horizontal** refleja la imagen de izquierda a derecha, **Vertical** de arriba abajo. Un interruptor permanece pulsado mientras la imagen está reflejada; púlsalo de nuevo para deshacerlo. Ambos actúan sobre lo que ves, también después de haber girado la imagen.
- **Girar** tiene **90° a la izquierda**, **90° a la derecha** y **180°**. Cada pulsación gira la imagen esa cantidad.
- **Ángulo (°)** gira la imagen cualquier ángulo de −180° a 180° en pasos de 0,1°. Un ángulo positivo gira en sentido horario y uno negativo en sentido antihorario. Los botones de arriba cambian este campo: 90° a la derecha suma 90°. Los giros de 0°, 90°, 180° y 270° solo mueven píxeles y no pierden nada; cualquier otro ángulo crea píxeles nuevos entre los antiguos.
- **Interpolación** es cómo se calculan esos píxeles nuevos. **Bicúbica** (el valor inicial) conserva más detalle; **Bilineal** es más suave y no puede añadir un tenue halo junto a un borde brillante.
- Una imagen girada un ángulo libre obtiene un lienzo más grande, para que no se corte nada, y las esquinas son negras. **Recortar al ajustar** recorta la imagen al mayor rectángulo de la misma forma que no tiene esquinas negras; no tiene efecto en giros de 90°, 180° o 270°.
- **Imagen** muestra el tamaño de la imagen después de voltear y girar. **Restablecer** devuelve la tarjeta a sin volteo y sin giro.

La imagen girada es la que está en el área de imagen, en los pasos Wavelets y Guardar, y también el lado izquierdo de **Ver comparación**. Las marcas que pertenecen al Stack (Alignpoints y el Preview Area) no se dibujan en una imagen volteada o girada. **Recordar**, **Restaurar** y **Diferencia** trabajan con la imagen tal como está antes de voltear y girar.

Voltear y girar se aplica en último lugar: después de todas las demás tarjetas, pero antes del recorte. Por eso el rectángulo de recorte se fija sobre la imagen tal como la ves. Si volteas o giras la imagen después de pulsar **Hecho** en la herramienta de recorte, el rectángulo se elimina (la barra de estado lo indica). Mientras la herramienta de recorte está abierta, la tarjeta no se puede cambiar y dice *Termina o cancela antes el recorte.* Cambiar solo la **Interpolación** conserva el recorte. Los valores se mantienen para un Stack nuevo y se guardan en el archivo de proyecto.

## Cambiar tamaño de imagen

**Cambiar tamaño de imagen** cambia el tamaño de la imagen que escribe **Guardar imagen**. No cambia lo que muestra la ventana: el área de imagen se queda con el tamaño del Stack (girado y recortado si lo hiciste), y la tarjeta indica el resultado.

- **Porcentaje** escala ambos lados en la misma proporción, de 10 % a 400 %. 100 % no cambia nada.
- **Píxeles** escala a un **Ancho (px)** y un **Alto (px)**. Con **Bloquear proporción** (el valor inicial) escribes un lado y el otro lo sigue, de modo que la imagen mantiene su forma; los campos muestran ambos. Sin el bloqueo, ambos lados son tuyos y la imagen se estira o se comprime. Un lado mide como mínimo 1 y como máximo 16384 píxeles.
- **Método** es cómo se calculan los píxeles nuevos: **Lanczos3** (el valor inicial) conserva más detalle, **Bicúbica** es algo más suave, **Bilineal** más suave aún, y **Vecino más próximo** copia píxeles, lo que sirve para ampliar píxel a píxel. Cuando la imagen se hace más pequeña, el método promedia los píxeles que sustituye, para que el resultado no quede dentado.
- **Resultado** muestra el tamaño del archivo que escribe **Guardar imagen**. **Restablecer** devuelve el tamaño completo.

Cambiar tamaño de imagen es lo último que se hace antes de escribir un archivo: **Aplicar todo** (o la vista previa) → tarjetas de color y tono → Voltear y girar → Recortar → Cambiar tamaño de imagen. Con un recorte, 50 % significa la mitad del rectángulo recortado, no la mitad de toda la imagen. Los valores se mantienen para un Stack nuevo y se guardan en el archivo de proyecto.

## RGB Balance

Un control deslizante por canal, de 0 a 200 %, 100 es sin cambios; los campos llevan el signo %. Baja el rojo para quitar una dominante roja, o súbelo para dar calidez a la imagen. Los valores que quedan más claros que el blanco se recortan.

**Auto** ajusta el rojo y el azul de modo que, en el planeta, tengan el mismo nivel medio que el verde. Siderea Planets mide solo la parte iluminada de la imagen (cada píxel con al menos una cuarta parte del brillo del extremo claro), así que el cielo negro no cuenta. El verde se queda en 100; el rojo y el azul se recortan al rango de 0 a 200 % de los controles deslizantes. Mide la imagen tal como queda después de RGB Align y Mezcla de color, así que los valores que ya hay en la tarjeta no cambian el resultado, y puedes pulsarlo de nuevo después de cambiar uno de ellos.

Auto quita una dominante de color, pero también deja neutro el propio planeta: un planeta con un color natural, como el marrón y el naranja de Júpiter, queda más gris de lo que es. Úsalo como punto de partida y devuelve los controles deslizantes a tu gusto. **Restablecer** devuelve los tres a 100. Los valores se guardan en el archivo de proyecto.

## Histogram

El gráfico muestra cuántos píxeles hay de cada brillo, del negro a la izquierda al blanco a la derecha. El rojo, el verde y el azul son las líneas de color, el área gris es el brillo de toda la imagen. La altura es logarítmica, para que los pocos píxeles brillantes de un planeta sigan siendo visibles junto al cielo negro.

- **Punto negro** y **Punto blanco** son los dos marcadores bajo el gráfico. Todo lo que es más oscuro que el punto negro pasa a negro, todo lo que es más claro que el punto blanco pasa a blanco, y el rango intermedio se reparte. Arrastra los marcadores o escribe los valores (de 0 a 255). El estiramiento es igual para todos los canales, así que los colores no se desplazan.
- **Auto** fija ambos marcadores de modo que se corte el **Recorte (%)** de los píxeles más oscuros y más claros (predeterminado 0,1). Úsalo como primer paso y afina a mano.
- **Entrada** muestra el histograma antes del estiramiento, que es la imagen sobre la que están los marcadores. **Resultado** lo muestra después de todos los pasos.

## Gamma

Un control deslizante y un campo, predeterminado 1,00, de 0,10 a 5,00. Un valor por encima de 1 aclara los tonos medios y un valor por debajo de 1 los oscurece. El negro y el blanco se quedan donde están, así que es la forma suave de levantar un planeta oscuro sin recortar las partes brillantes.

## Contraste/Brillo

- **Contraste** 100 es sin cambios. Los valores más altos alejan los tonos del gris medio y los más bajos los acercan.
- **Brillo** 0 es sin cambios. El control deslizante va de −512 a 512, que es todo el rango del negro al blanco.
- El campo Contraste muestra la posición del control deslizante dividida por 2,5 (250 da 100).
- **Mantener** aparece atenuado: **Aún no disponible**.

## Ver comparación

**Ver comparación** divide la imagen en dos mitades a lo largo de un **divisor** vertical. A su izquierda ves el Stack tal como era antes del enfoque (**Antes**), a su derecha la imagen con el enfoque y todas las tarjetas aplicadas (**Después**). Ambas mitades tienen el mismo zoom y la misma posición, así que el mismo detalle queda alineado a ambos lados de la línea.

- Pulsa **Ver comparación** en el panel Ajustes de imagen para activar y desactivar la división. El botón permanece pulsado mientras está activada.
- Arrastra el asa del centro del divisor a la izquierda o a la derecha. El divisor no puede salirse del área de imagen: siempre queda una franja fina de cada lado. El zoom y mover la imagen no mueven el divisor. El divisor también se puede mover como un control deslizante: con VoiceOver en el Mac, con las flechas izquierda y derecha tras hacer clic en el asa en Windows.
- Las etiquetas **Antes** y **Después** están en las esquinas inferiores. Una etiqueta se oculta cuando el divisor está demasiado cerca de su esquina.
- Funciona en el paso Wavelets. En el paso Guardar la imagen terminada se muestra completa.
- **Antes/Después** en la barra de zoom muestra una de las dos imágenes completa. Al pulsarlo se desactiva **Ver comparación**, y al pulsar **Ver comparación** mientras *Antes* está activo, el resultado vuelve a mostrarse dividido. Ambos nunca funcionan al mismo tiempo.
- El botón se guarda en el archivo de proyecto con los demás botones de Ajustes de imagen que están pulsados; la posición del divisor no.

## Recordar, Restaurar y Diferencia

Úsalos para comparar dos versiones de tu imagen, por ejemplo antes y después de un estiramiento.

1. Pulsa **Recordar** para conservar la imagen que ves ahora, con todas las tarjetas aplicadas. Se llama la *Imagen recordada*.
2. Cambia la imagen y alterna entre **Imagen actual** e **Imagen recordada** bajo *Mostrar:* para comparar.
3. **Diferencia** muestra cuánto se distinguen las dos, amplificado cuatro veces para que se vean los cambios pequeños. El negro significa sin cambios. Sigue a la imagen actual mientras se muestra.
4. **Restaurar** convierte la imagen recordada en tu imagen actual. Las tarjetas y Contraste/Brillo vuelven a sin cambios, porque su efecto ya está en la imagen recordada.

*Restaurar* y *Diferencia* necesitan primero una imagen recordada (si no, la barra de estado dice *Restaurar: aún no hay nada recordado*), y *Diferencia* necesita que ambas imágenes tengan el mismo tamaño.

## Color y Enfocar solo el brillo

**Color** (en la parte superior del paso Wavelets, encima de las capas) procesa la grabación en color; sin él, el resultado es en escala de grises. **Enfocar solo el brillo** necesita Color y enfoca solo el brillo, mientras que el tono y la saturación proceden del Stack. Eso mantiene los colores tranquilos cuando los Wavelets resaltarían de otro modo el ruido de color. Ambos actúan sobre la vista previa del paso Wavelets y sobre **Aplicar todo**, consulta [Enfoque con Wavelets](wavelet-sharpening). Ambos aparecen atenuados para grabaciones en escala de grises.

| Parte | Estado |
|---|---|
| Las dos casillas y sus reglas | Funciona |
| Su efecto en la vista previa de Wavelets y en **Aplicar todo** | Funciona |
