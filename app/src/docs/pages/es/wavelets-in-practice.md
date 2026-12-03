---
title: Los Wavelets en la práctica
group: Procesamiento
order: 40.5
---
# Los Wavelets en la práctica

Un recorrido por el paso Wavelets con valores de ejemplo: qué hace cada campo, cómo encontrar buenos valores para tu propio Stack y qué hacer cuando algo se ve mal. La lista completa de controles está en [Enfoque con Wavelets](wavelet-sharpening); las palabras que no conoces están en el [Glosario](glossary).

> Los valores de abajo son **puntos de partida**, no reglas. Cada grabación es distinta: el ruido, la nitidez del Stack y el tamaño del planeta cambian lo que se ve bien. Juzga a ojo en la vista previa, con zoom al 100 %.

## Qué contienen las capas

El Stack se divide en seis capas según el tamaño de las estructuras. Con los ajustes iniciales (Espaciado de capas Lineal), más o menos así:

| Capa | Qué contiene | Súbela para |
|---|---|---|
| 1 | El detalle más fino y el grano más fino de la imagen | Hacer más nítidos los detalles pequeños y los bordes |
| 2 | Detalle fino, los bordes de las marcas pequeñas | Marcas más nítidas |
| 3 | Estructuras medias: los bordes de las bandas de nubes, manchas pequeñas, cráteres | Resaltar las bandas y su contraste |
| 4 a 6 | Estructuras gruesas: bandas anchas, degradados, el resplandor cerca del borde del disco | Rara vez hace falta. Subirlas da más contraste local y puede verse duro |

La capa 1 contiene el ruido más fino. Las capas 2 a 6 contienen solo estructuras de su propio tamaño, así que puedes subir las capas 2 y 3 sin reforzar el grano.

## Qué hace cada campo

| Campo | Qué hace | Valores típicos |
|---|---|---|
| Casilla | Desactivada deja la capa como está, digan lo que digan los demás campos | Activada |
| Control deslizante (el número de debajo) | Con qué fuerza se aplica la capa. 1,0 no cambia nada, más alto es más nítido, 0 elimina la capa | Capa 1: 3 a 8. Capas 2 y 3: 1,5 a 4. Capas 4 a 6: 1,0 |
| **Reducir ruido** | Elimina el detalle débil de la capa antes de reforzarla. Lo que es débil se juzga frente al ruido sobre el planeta. 0 es desactivado | 0 a 1,0 en las capas 1 a 3. Por encima de 2 la capa queda casi vacía |
| **Enfocar** | La anchura del suavizado que recorta la capa de la imagen: más ancha capta más detalle finísimo y ruido en esta capa. No cambia la intensidad; eso lo hace el control deslizante | 0,100 (inicial). 0,15 a 0,20 en la capa 1 para captar más ruido |

Qué hacen distintos valores de Reducir ruido, medido en el Stack de prueba de Júpiter: con la capa 1 en Reducir ruido 0,25, queda el 73 % de la capa sobre el planeta; con 1,0 queda el 23 %; con 3,0 no queda nada. Duplicar Reducir ruido de 1,0 a 2,0 quita, por tanto, la mayor parte de lo que queda, así que avanza en pasos pequeños.

## Una primera pasada, paso a paso

1. Ejecuta **Stack** y abre el paso Wavelets. Deja **Color** activado. Si la imagen tiene ruido de color, activa también **Enfocar solo el brillo**: entonces solo se enfoca el brillo.
2. Mira la vista previa al 100 %. Muestra el Preview Area con **Mostrar Preview Area** si no lo ves.
3. Sube el control deslizante de la **capa 1** a unos 3. El detalle más fino se vuelve más nítido. Súbelo poco a poco hasta que el grano empiece a molestar y luego vuelve un poco atrás.
4. Sube la **capa 2** a unos 2 y luego la **capa 3** a unos 2. Vigila los bordes de las bandas de nubes: deben volverse más nítidos, no más duros.
5. Si se nota grano, quítalo en la capa 1: pon **Reducir ruido** de la capa 1 en 0,5 y súbelo hasta que el grano quede tranquilo pero las marcas finas sigan ahí.
6. Compara con **Antes** en el conmutador **Antes/Después**.
7. Pulsa **Aplicar todo**. Aplica los valores a toda la imagen y abre el paso Guardar.

## Valores de ejemplo

| Caso | Capa 1 | Capa 2 | Capa 3 | Capas 4 a 6 | Reducir ruido (capa 1) | Enfocar (capa 1) |
|---|---|---|---|---|---|---|
| Inicio suave, cualquier planeta | 3,0 | 2,0 | 1,5 | 1,0 | 0 | 0,100 |
| Stack nítido de un planeta grande, como Júpiter | 6,0 | 3,0 | 3,0 | 1,0 | 0 a 0,5 | 0,100 |
| Planeta pequeño, como Saturno | 6,0 | 3,0 | 3,0 | 1,0 | 0,5 a 1,0 | 0,100 |
| Stack granuloso | 6,0 | 2,5 | 2,0 | 1,0 | 1,0 | 0,200 |

Todo lo que no se nombra queda en el valor inicial (Reducir ruido 0, Enfocar 0,100, control deslizante 1,0). Con las capas 1 a 3 en 6,0, 3,0 y 3,0 el planeta se ve claramente más nítido que el Stack pero no duro en las dos grabaciones de prueba (Júpiter y Saturno); úsalo como referencia cuando pruebes otros valores.

## Quitar el ruido

Hay tres herramientas. Usa las dos primeras antes de **Aplicar todo**, la tercera después:

- **Reducir ruido de una capa.** Elimina lo que es débil en esa capa, antes de subir la capa. Lo mejor para las capas 1 y 2.
- **Enfocar de la capa 1.** Súbelo de 0,10 a 0,15 y luego a 0,20 (con Predeterminado el campo termina en 0,16) y baja un poco el control deslizante de la capa 1: ahora hay más grano en la capa 1, así que se va con ella. El precio es un poco menos de detalle finísimo.
- **Reducir ruido (%) en la tarjeta Reducción de ruido/anillos** (Ajustes de imagen, consulta [Color y tonos](color-and-tones)). Actúa sobre la imagen terminada y también alcanza el grano de pocos píxeles de ancho que subir las capas 2 y 3 puede dejar. Un valor de alrededor del 40 % es un buen inicio.

## Cuando algo se ve mal

| Lo que ves | Qué hacer |
|---|---|
| Planeta granuloso, ruidoso | Baja la capa 1, pon Reducir ruido de la capa 1 en 0,5 a 1,0, o sube Enfocar de la capa 1 a 0,15–0,20 (con Predeterminado como mucho 0,16). Luego Reducir ruido (%) en la tarjeta a alrededor del 40 % |
| Superficie moteada, con manchas | Baja la capa 3, o usa Reducir ruido (%) en la tarjeta |
| Anillo oscuro o claro alrededor del planeta | Baja las capas 1 y 2, luego usa **Reducir anillos** en la tarjeta Reducción de ruido/anillos |
| Liso como plástico, marcas finas desaparecidas | Reducir ruido es demasiado alto: bájalo, o baja Reducir ruido (%) en la tarjeta |
| No cambia nada | La casilla de la capa está desactivada, su control deslizante sigue en 1,0, o Enfocar es 0 (entonces la capa está vacía) |
| Los colores se ven ruidosos | Activa **Enfocar solo el brillo** |

## Ajustes avanzados en breve

Bajo **Avanzado** puedes cambiar cómo se recortan las capas. Los valores predeterminados son una buena elección para la mayoría de los Stacks:

- **Espaciado de capas**: Lineal (las capas crecen de forma uniforme) o Diádico (cada capa se duplica). Diádico hace las capas 5 y 6 mucho más gruesas.
- **Filtro Wavelet**: Gaussiano (predeterminado) o Predeterminado (otro suavizado). Gaussiano conserva el grano más fino en la capa 1, lo que hace eficaz allí Reducir ruido.
- **Tamaño de la primera capa** e **Incremento de tamaño**: el tamaño de la capa 1 y cuánto crece cada capa siguiente.

Los valores que te gusten se pueden guardar con **Guardar esquema…** y volver a usar con **Cargar esquema…**, consulta [Enfoque con Wavelets](wavelet-sharpening).
