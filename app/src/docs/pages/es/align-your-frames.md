---
title: Alinear los frames
group: Usar la ventana
order: 5.1
---
# Alinear los frames

Un planeta tiembla de un frame a otro: el aire lo hace bailar y la montura se desvía. **Definir Alignpoints** y **Align** averiguan cuánto se ha movido cada frame y qué nitidez tiene. ¿Un término nuevo? Consulta el [Glosario](glossary). Las páginas siguientes lo usan para elegir los mejores frames y apilarlos.

## Paso a paso

1. [Selecciona una grabación](select-a-recording). El primer frame aparece en el área de imagen y se abre el paso *Alignpoints*.
2. Ve a un frame nítido en el que se vea bien el planeta, con **Ir al frame** o con el control deslizante de la parte inferior. Este frame es la referencia para todos los demás. Después de un primer Align, **Ir al mejor frame** te lleva al más nítido, consulta [Calidad de los frames y Mejores frames](frame-quality-and-limit). En lugar de un frame puedes cargar una **imagen de referencia**, consulta [Darkframe, Flatfield e imagen de referencia](calibration).
3. Pulsa **Definir Alignpoints**. Aparecen puntos rojos sobre el planeta y la etiqueta del control deslizante Umbral dice *Umbral · 82 puntos* o similar. Se abre el paso *Align*.
4. Opcional: abre de nuevo el paso *Alignpoints* y mueve el control deslizante **Umbral** hacia *menos puntos* para conservar menos puntos, más estables, o hacia *más puntos* para conservar más. Hay más información en *Alignpoints*, más abajo.
5. Opcional: antes de **Definir Alignpoints**, pulsa **Dibujar región** en el paso *Alignpoints* y arrastra un rectángulo sobre la imagen para alinear solo según una zona. Los puntos se colocan entonces dentro del rectángulo. Hay más información en *Región de interés*, más abajo.
6. Opcional: en **Avanzado**, dentro del paso *Align*, pulsa **Marco de escaneo** y arrastra un rectángulo alrededor del planeta si una luna, una estrella brillante o el borde del frame desvían la búsqueda. Consulta *Marco de escaneo* más abajo. Activa **Estimar rotación** si los frames giran lentamente durante la grabación, consulta *Estimar rotación* más abajo.
7. Pulsa **Align**. La barra de estado muestra *Alineando frame: n* y el progreso, y el título de la ventana también (`Siderea Planets · Align 40%`). **Cancelar** detiene el proceso, **Pausar** lo retiene y se convierte en **Reanudar**.
8. Cuando aparece *Alineación terminada*, se abre el paso *Mejores frames*: [Calidad de los frames y Mejores frames](frame-quality-and-limit).

## Alinear de nuevo

**Definir Alignpoints** y **Align** siguen disponibles después de ejecutarse, también tras Mejores frames, Stack y Wavelets. Úsalos para probar otros puntos, una región de interés u otro tamaño de caja sin volver a abrir la grabación.

Haz clic en el paso *Alignpoints* o *Align* de la barra de pasos; el panel ofrece entonces **Definir Alignpoints de nuevo** o **Align de nuevo**, con la nota *Si lo ejecutas de nuevo, se descartan los resultados de los pasos posteriores.* Al ejecutar cualquiera de los dos, la alineación empieza desde cero. Todo lo construido sobre la alineación anterior se descarta de inmediato, de modo que no queda ninguna imagen antigua en pantalla y **Guardar imagen** no puede escribir una:

- la calidad de los frames y la selección de frames de Mejores frames (se vuelven a comprobar todos los frames),
- el Stack y la imagen enfocada,
- el ajuste de color y tono que se mostraba sobre ellos,
- los pasos Mejores frames, Stack, Wavelets y Guardar se bloquean de nuevo, y se abre el siguiente paso que hay que dar (tras Definir Alignpoints es Align, tras Align es Mejores frames).

Después, ejecuta de nuevo Conservar mejores frames y Stack. Los valores de los controles deslizantes, los ajustes de Wavelets y la imagen recordada se mantienen. Si cancelas **Align**, la alineación anterior también desaparece: los puntos siguen definidos, pero Align tiene que ejecutarse de nuevo.

## Alignpoints

Un Alignpoint es un punto de la imagen de referencia que Siderea Planets busca en todos los demás frames. Un punto es un pequeño cuadrado (el *Tamaño de caja por punto*); el programa busca el mismo patrón a su alrededor, hasta una distancia de *Desplaz. máx. del punto*, y encuentra la posición con una precisión de una fracción de píxel. Muchos puntos repartidos por el planeta muestran además cómo ha deformado el aire la imagen, no solo cómo la ha movido.

Los puntos se colocan en zonas brillantes y con detalle. Un borde recto es un mal punto, porque el patrón puede deslizarse a lo largo de él; una esquina o una mancha es un buen punto.

| Ajuste | Qué hace | Predeterminado |
|---|---|---|
| Dist. mín. entre puntos (px) | Los puntos se mantienen a esta distancia. Siderea Planets le suma *Desplaz. máx. del punto*, para que las zonas de búsqueda de dos puntos nunca se solapen: con los valores predeterminados, 35 píxeles | 30 |
| Dist. mín. al borde (px) | Sin puntos cerca del borde del frame (o de la región) | 20 |
| Medida de brillo | Qué píxel decide si una zona es lo bastante brillante: **Predeterminado** (el centro), **Área de 3×3** (la media de 3 por 3 píxeles), **Valor de píxel más bajo** (el más oscuro de ellos) | Predeterminado |
| Brillo mín. (0–255), Brillo máx. (0–255) | Solo las zonas con un brillo entre estos valores reciben un punto. El cielo oscuro y las zonas quemadas quedan libres | 30, 230 |
| Umbral | Descarta los puntos más débiles. Muévelo a la izquierda para más puntos, a la derecha para menos. El control deslizante va de 0 al número de puntos encontrados; tras Definir Alignpoints queda en aproximadamente una décima parte | aprox. 10 % |
| Número de Alignpoints | Cuántos puntos están en uso. Solo se muestra, no se puede escribir | |
| Tamaño de caja por punto (px) | Lado del cuadrado alrededor de cada punto, en píxeles | 30 |
| Desplaz. máx. del punto (px) | Cuánto puede moverse un punto entre el frame de referencia y otro frame, en píxeles | 5 |

Umbral, Dist. mín. entre puntos y Dist. mín. al borde están en el paso *Alignpoints*; Medida de brillo, Brillo mín., Brillo máx. y Número de Alignpoints están allí mismo en **Avanzado**, dentro del grupo *Colocación de puntos*. Tamaño de caja por punto y Desplaz. máx. del punto están en el paso *Align*.

Definir Alignpoints lee estos ajustes cuando lo pulsas, y Align vuelve a leer *Tamaño de caja por punto* y *Desplaz. máx. del punto*. Si cambias un ajuste que afecta a los puntos, pulsa **Definir Alignpoints de nuevo** antes de pulsar **Align**.

> **Frames que se desvían.** Un frame puede estar hasta unos 64 píxeles lejos de la referencia. Siderea Planets encuentra primero esa desviación, sobre una imagen reducida del frame completo, y solo después busca los puntos dentro de *Desplaz. máx. del punto* a partir de ella. Así, los puntos solo necesitan moverse 5 píxeles como máximo, por mucho que se haya desviado toda la imagen.

## Alinear por centro de gravedad

Si el planeta salta más de unos 64 píxeles entre frames (mal seeing, una montura que no sigue bien), la búsqueda anterior lo pierde. **Alinear por centro de gravedad**, en **Avanzado** dentro del paso *Align*, encuentra la desviación de otra manera: a partir del centro del brillo del planeta, como el centro de una moneda brillante sobre una mesa oscura. Funciona por mucho que se mueva el planeta, siempre que quede entero en el frame. Los puntos buscan después dentro de *Desplaz. máx. del punto* alrededor de ese centro, como antes.

1. En el paso *Align*, abre **Avanzado** y activa **Alinear por centro de gravedad**.
2. **Umbral de brillo** (0–255, 20 para empezar): los píxeles hasta este brillo no cuentan, así el cielo oscuro y su ruido no atraen el centro hacia el medio del frame. Súbelo si una luna o un borde brillante desvía el planeta; mantenlo por debajo del borde tenue del planeta.
3. Pulsa **Align** (o **Align de nuevo**). Stack usa el mismo ajuste cuando alinea los frames.

- Úsalo para un planeta entero sobre un cielo oscuro. Para la Luna, o para el Sol en primer plano cuando la superficie llena el frame, déjalo desactivado: no hay ningún centro que seguir y la búsqueda encuentra la desviación a partir de los detalles.
- El centro se mide en el frame completo, también cuando hay una región dibujada: la región se queda donde está, mientras que el planeta puede salirse de ella.
- Si ningún píxel es más brillante que el umbral, Siderea Planets vuelve a la búsqueda sobre la imagen reducida.

## Región de interés

No todo lo que hay en el frame es el planeta: una luna en el borde, un borde oscuro, píxeles calientes. **Dibujar región** te permite dibujar un rectángulo en el que se basa la alineación. El rectángulo se llama región de interés.

1. En el paso *Alignpoints*, pulsa **Dibujar región**. El botón queda pulsado y el puntero se convierte en una cruz.
2. Arrastra un rectángulo sobre la imagen, alrededor del planeta y con un poco de aire alrededor. Un arrastre de solo unos pocos píxeles no se toma como región.
3. El rectángulo permanece en la imagen como una línea discontinua. **Mostrar región**, en el menú **Mostrar ▾**, lo muestra u oculta. Dibuja de nuevo para sustituirlo.
4. Para volver al frame completo, pulsa **Dibujar región** dos veces: una para empezar a dibujar y otra para quitar la región.
5. Pulsa **Definir Alignpoints** (o **Definir Alignpoints de nuevo**) en el paso *Alignpoints*.

- Definir Alignpoints solo coloca puntos dentro del rectángulo. *Dist. mín. al borde* se cuenta desde los bordes del rectángulo.
- La desviación entre frames se mide solo dentro del rectángulo, así que lo que queda fuera no desvía el resultado.
- La región solo se puede cambiar antes de **Align**. Si es menor que el doble de *Dist. mín. al borde*, no hay espacio para un punto y Definir Alignpoints lo indica.

Sin rectángulo, cuenta el frame completo.

## Marco de escaneo

Antes de buscar los Alignpoints, Align averigua cuánto se ha desviado el frame completo. Lo hace comparando el frame con el frame de referencia; con **Alinear por centro de gravedad** usa en su lugar el centro del brillo. Una luna o una estrella brillante junto al planeta que no se mueve con él desvía esa búsqueda. **Marco de escaneo** limita la búsqueda a un rectángulo, el *marco de escaneo*.

1. Abre el paso *Align* (es el paso siguiente a *Alignpoints*) y después **Avanzado**. En *Modo de alineación*, pulsa **Marco de escaneo**. El botón queda pulsado y el puntero se convierte en una cruz.
2. Arrastra un rectángulo sobre la imagen: alrededor del planeta, con espacio para que se mueva, pero sin la luna o la estrella. Un arrastre de solo unos pocos píxeles no se toma en cuenta.
3. El rectángulo permanece en la imagen como una línea de puntos (la región de interés es discontinua). Para quitarlo, pulsa **Marco de escaneo** de nuevo; púlsalo dos veces para dejar de dibujar.
4. Pulsa **Align**. Stack usa el mismo marco de escaneo cuando alinea los frames.

- Solo la búsqueda de la desviación del frame completo mira dentro del marco de escaneo. Los Alignpoints pueden estar en cualquier parte; se buscan alrededor del lugar que indica la desviación.
- Con un marco de escaneo, la *región de interés* ya no decide dónde se busca la desviación. La región sigue decidiendo dónde coloca los puntos **Definir Alignpoints**.
- Con **Alinear por centro de gravedad**, solo cuentan para el centro los píxeles dentro del marco de escaneo.
- El marco de escaneo solo se puede cambiar antes de **Align**, igual que la región. No se guarda en el archivo de proyecto.

**Mantener puntos dentro del marco de escaneo** está en el paso *Alignpoints*, en **Avanzado**, dentro del grupo *Colocación de puntos*. Cuando está activado, solo se siguen usando los Alignpoints dentro del marco de escaneo; los demás se descartan, como si el control deslizante **Umbral** los hubiera quitado. Surte efecto de inmediato mientras el paso *Alignpoints* es el último que se ha ejecutado: cuando dibujas o quitas el marco de escaneo, y cuando activas o desactivas la casilla. Tras **Align** los puntos quedan fijos. Si no queda ningún punto dentro, la barra de estado lo indica. Sin marco de escaneo, la casilla no cambia nada.

## Estimar rotación

En algunas monturas la imagen gira lentamente durante una grabación larga, porque la montura no sigue la rotación del cielo. Los puntos alejados del centro se mueven entonces más que *Desplaz. máx. del punto*, aunque el centro apenas se mueva, y se pierden. Con **Estimar rotación** (paso *Align*, **Avanzado**) Align busca ese giro en cada frame y lo sigue.

1. Activa **Estimar rotación**.
2. Pulsa **Align** (o **Align de nuevo**). Stack usa el mismo ajuste.

Qué hace con cada frame:

- Calcula el ángulo en que han girado los puntos en conjunto en torno a su centro, y el desplazamiento en ese centro.
- Vuelve a buscar los puntos en los lugares que da ese ángulo, de modo que los puntos del borde de la imagen se encuentran de nuevo.
- Mide *Diferencia* y los trazos verdes tras Conservar mejores frames respecto a ese giro: muestran la deformación de la imagen, no el giro en sí.
- Stack y **Guardar vídeo alineado** devuelven el frame a su posición según ese ángulo, junto con el desplazamiento.

El ángulo de cada frame está en la **Lista de frames** (**Mostrar lista de frames**), en grados, positivo en sentido horario. Cuando Align ha terminado, la barra de estado indica el intervalo: *Alineación terminada · rotación de campo de -0,40° a 1,20°*. Si los ángulos se quedan por debajo de 0,05°, dice *no se ha encontrado rotación de campo*; la grabación solo se movió. Con menos de tres puntos para determinar el ángulo, un frame no tiene ángulo.

- Es el giro de toda la imagen, no la rotación del propio planeta; para eso consulta *Derrotar imágenes* en [El paso Stack](step-stack).
- Cada frame recibe su propio ángulo; no se suavizan a lo largo de la grabación.
- Sirve para giros de unos pocos grados como máximo. Requiere más tiempo por frame, hasta unas tres veces más.
- Déjalo desactivado en una grabación que no gira; los ángulos solo muestran entonces ruido.

## Qué te da Align

Para cada frame, Align mide y muestra en la Lista de frames y en el Gráfico de calidad (**Mostrar lista de frames** y **Mostrar gráfico de calidad** en el menú **Mostrar ▾**):

- **Calidad**: qué nitidez tiene el frame, consulta [Calidad de los frames y Mejores frames](frame-quality-and-limit).
- **Diferencia**: cuánto se mueven los puntos entre sí, en píxeles. Un valor bajo significa que el frame solo se desplazó; un valor alto significa que la imagen se deformó.
- **Rotación**, con **Estimar rotación** activado: el ángulo en que ha girado el frame respecto al frame de referencia, en grados, consulta más arriba.

Detrás de ambos está el desplazamiento del frame completo. Es el valor mediano de todos los puntos, así que unos pocos puntos mal seguidos no importan.

Un punto que no se pudo encontrar en un frame (el patrón ha desaparecido o el frame es demasiado pequeño) se omite para ese frame. Los frames de un tamaño distinto al de la referencia no se siguen en absoluto.
