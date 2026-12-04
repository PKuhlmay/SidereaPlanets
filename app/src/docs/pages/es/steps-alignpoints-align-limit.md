---
title: Alignpoints, Align y Mejores frames
group: Usar la ventana
order: 5
---
# Alignpoints, Align y Mejores frames

Pasos 2 a 4: encuentra el planeta en cada frame, mide cuánto tiene que moverse cada frame y conserva los más nítidos. Esta página nombra las partes de los tres pasos; cómo funcionan está en [Alinear los frames](align-your-frames) y [Calidad de los frames y Mejores frames](frame-quality-and-limit).

## Los tres pasos

| Paso | Botón | Qué hace | Después |
|---|---|---|---|
| 2 Alignpoints | Definir Alignpoints | Coloca Alignpoints en el frame mostrado | Align |
| 3 Align | Align | Alinea todos los frames con ellos y valora lo nítido que es cada frame | Mejores frames |
| 4 Mejores frames | Conservar mejores frames | Conserva los frames más nítidos | Stack |

Los pasos se suceden en este orden: **Align** es posible tras **Definir Alignpoints**, **Conservar mejores frames** tras Align. Cada botón ejecuta su paso y el siguiente se abre solo. Un paso terminado lleva una marca de verificación; haz clic en ella para ver de nuevo su resultado. Tras una ejecución, el panel muestra el resultado en una línea: *82 puntos* para Alignpoints, *10 frames valorados* para Align, *8 de 10 frames conservados* para Mejores frames. **Definir Alignpoints**, **Align** y **Conservar mejores frames** siguen disponibles una vez ejecutados, también después de Stack y Wavelets; el panel ofrece entonces **Definir Alignpoints de nuevo**, **Align de nuevo** o **Conservar mejores frames de nuevo**. Ejecutar uno de nuevo descarta lo que se construyó sobre el resultado anterior: para Definir Alignpoints y Align, la elección de frames, el Stack, la imagen enfocada y el ajuste de color; para Conservar mejores frames, el Stack. Consulta [Alinear los frames](align-your-frames).

## Ajustes en el panel del paso

| Paso | Ajustes que ves primero | Bajo Avanzado |
|---|---|---|
| Alignpoints | El control deslizante **Umbral** (*más puntos* a *menos puntos*, después *Umbral · 82 puntos* o similar), Dist. mín. entre puntos (px), Dist. mín. al borde (px), **Dibujar región** | El grupo *Colocación de puntos*: Medida de brillo con Brillo mín. (0–255) y Brillo máx. (0–255), Número de Alignpoints, Mantener puntos dentro del marco de escaneo, y el grupo *Imagen de referencia* con **Cargar…** y **Quitar** (consulta [Darkframe, Flatfield e imagen de referencia](calibration)). Consulta [Alinear los frames](align-your-frames) |
| Align | Tamaño de caja por punto (px), Desplaz. máx. del punto (px) | *Modo de alineación* con **Sin Align** y **Marco de escaneo**, y el resto de los ajustes de alineación: Mostrar alineación, Alinear por centro de gravedad, Umbral de brillo, Estimar rotación |
| Mejores frames | Los cuatro modos Al menos el % de la mejor calidad, Mejor % de frames, Mejores frames por punto y Mejor número de frames, cada uno con su campo, y el gráfico de calidad. Consulta [Calidad de los frames y Mejores frames](frame-quality-and-limit) | Nada |

**Dibujar región**, **Marco de escaneo**, *Mantener puntos dentro del marco de escaneo*, *Alinear por centro de gravedad* con su *Umbral de brillo* y *Estimar rotación* se explican en [Alinear los frames](align-your-frames). **Sin Align** está atenuado y marcado como **Aún no disponible**, y también *Mostrar alineación*.

## Gráfico de calidad

El paso Mejores frames muestra la calidad de los frames como barras, una barra por frame, el frame más nítido a la izquierda y el más borroso a la derecha. Los frames conservados son naranja, los descartados grises. Una línea discontinua marca el límite: para Al menos el % de la mejor calidad, una línea horizontal en esa calidad; para los demás modos, una línea vertical tras el último frame que queda. Con más frames que píxeles, una barra representa varios frames. El gráfico sigue cada cambio del valor al instante.

## Casillas del menú Mostrar

En estos tres pasos, **Mostrar ▾**, arriba a la derecha de la imagen, contiene: Mostrar imagen completa · Mostrar región · Mostrar Alignpoints (activado) · Mostrar datos de Align · Mostrar lista de frames · Mostrar gráfico de calidad · Mostrar prefiltro. **Mostrar región** está bloqueada hasta que se dibuja una región. **Mostrar imagen completa**, **Mostrar datos de Align** y **Mostrar prefiltro** figuran como **Aún no disponible**: se encuentran bajo un encabezado con ese nombre en el menú y no se pueden elegir. Las demás se describen en [El área de imagen](image-area).

## Barra de frames

Abajo: el estado (*Cargado*, tras Align *Alineado*), **Ir al frame**, las flechas para el frame anterior y el siguiente, un control deslizante sobre todos los frames y la posición, por ejemplo `Frame 5 de 10`. Al mover el control deslizante se muestra ese frame en la imagen. Las flechas están bloqueadas en el primer y el último frame. En el teclado, las teclas de flecha izquierda y derecha hacen lo mismo, mientras ningún campo tenga el foco; **⌘[** y **⌘]** (Windows y Linux: **Ctrl+[** y **Ctrl+]**) lo hacen incluso en un campo; en el Mac también **⌥⌘←** y **⌥⌘→** (menú **Visualización ▸ Frame anterior** y **Frame siguiente**). La barra de frames solo está en Alignpoints, Align y Mejores frames. En el paso Alignpoints está oculta mientras hay una imagen de referencia cargada, porque entonces el área de imagen muestra esa imagen y no un frame.

**Reproducir**, junto a las flechas, muestra los frames uno tras otro, como una película; mientras se reproduce, el botón pasa a ser **Pausa**. **Duración (s)** fija cuánto dura una pasada por todos los frames: cada frame se queda la duración dividida entre el número de frames. El campo empieza con la duración real de la grabación: en un AVI el número de frames dividido entre su frecuencia, en un archivo SER el tiempo del primer al último frame, en varios vídeos las duraciones sumadas (las pausas entre ellos no cuentan). Las imágenes sueltas no tienen tiempo propio y empiezan a 25 frames por segundo. El menú de velocidad junto al control deslizante reproduce 2×, 5× o 10× más rápido que la duración (1× es la duración misma); se puede cambiar durante la reproducción y se mantiene al abrir otra grabación. Puedes cambiar la duración mientras se reproduce. La reproducción empieza en el frame mostrado y se detiene en el último; Reproducir en el último frame vuelve a empezar en el frame 1. **Pausa** se detiene en el frame mostrado y Reproducir continúa desde ahí. El control deslizante, las flechas, **Ir al frame**, un clic en otro paso o abrir otra grabación detienen la película. La **barra espaciadora** hace lo mismo que Reproducir y Pausa, mientras ningún campo ni botón tenga el foco. Nunca se salta un frame: si los frames no se cargan tan rápido como pide la duración, la película va tan rápido como se cargan y dura más de lo indicado.

## Lista de frames y Gráfico de calidad

**Mostrar lista de frames** enumera cada frame con una casilla; tras Align el mejor frame va primero, con su calidad en porcentaje de la del mejor frame y, con **Estimar rotación**, el ángulo del frame en grados. **Marcar todos** y **Desmarcar todos** funcionan, **Vaciar lista** está **Aún no disponible**. **Ir al mejor frame** en la tarjeta (y bajo el gráfico de calidad en el paso Mejores frames) muestra el mejor frame y abre el paso Alignpoints, para que puedas alinear todos los frames con él; está atenuado hasta que se ha ejecutado Align. Consulta [Calidad de los frames y Mejores frames](frame-quality-and-limit). **Mostrar gráfico de calidad** dibuja Calidad y Diferencia por frame como dos líneas; antes de Align te pide que ejecutes Align.

¿Algún término nuevo? Consulta el [Glosario](glossary).
