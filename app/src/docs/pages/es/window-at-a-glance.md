---
title: La ventana de un vistazo
group: Primeros pasos
order: 3
---
# La ventana de un vistazo

La ventana te guía por el trabajo en siete pasos; dónde está un ajuste lo decide el paso al que pertenece. Si un término es nuevo para ti, búscalo en el [Glosario](glossary). De arriba abajo:

| Parte | Qué hace |
|---|---|
| Barra de herramientas | **Seleccionar grabación…** abre una grabación. Los menús Grabaciones recientes y Ajustes (no en el Mac, consulta [Menús y ajustes](menus-and-settings)) están a su lado, seguidos de **Abrir proyecto…** y **Guardar proyecto…** para los archivos de proyecto. **Cancelar** y **Pausar** están en el centro; **Ayuda**, **Acerca de** y, en Windows y Linux, el número de núcleos de CPU que usar (hilos para los cálculos, todos los núcleos por defecto) a la derecha; en el Mac ese campo está en la ventana Ajustes |
| Barra de pasos | Los siete pasos **Abrir · Alignpoints · Align · Mejores frames · Stack · Wavelets · Guardar**. A la derecha: nombre del archivo, tamaño, número de frames y códec |
| Panel del paso (izquierda) | Muestra solo el paso en el que estás: qué hace, sus ajustes y, abajo, el único botón que lo ejecuta |
| Área de imagen | La imagen. **Mostrar ▾**, arriba a la derecha, contiene las casillas que activan y desactivan cosas sobre la imagen; en el paso Wavelets, **Ajustar ›** está a su lado |
| Panel de ajustes (derecha) | Solo el paso Wavelets: los botones de ajustes, Contraste/Brillo y Recordar, Restaurar, Diferencia |
| Barra de frames | Solo Alignpoints, Align y Mejores frames: estado, **Ir al frame**, **Reproducir** con su duración y un control deslizante sobre todos los frames |
| Barra de estado | A la izquierda, la carga de CPU de la app como porcentaje de todos los núcleos (**CPU (12)** significa 12 núcleos) y la memoria que ocupa, que puedes ocultar en Ajustes; después progreso, acción actual, resultado, posición bajo el puntero y tiempo; a la derecha la versión, la compilación y cuándo se hizo, por ejemplo `0.1.0 · a4e826b · 2026-11-13 13:38` |

> La ventana se está construyendo paso a paso. Las partes que todavía no funcionan están atenuadas y marcadas como **Aún no disponible**; pasa el puntero por encima para ver la nota.

## Los siete pasos

| Paso | Qué hace | Botón de abajo | Descrito en |
|---|---|---|---|
| 1 Abrir | Elegir una grabación | **Seleccionar grabación** | [Seleccionar una grabación](select-a-recording) |
| 2 Alignpoints | Marcar los detalles sobre los que se alinean los frames | **Definir Alignpoints** | [Alignpoints, Align y Mejores frames](steps-alignpoints-align-limit) |
| 3 Align | Alinear cada frame y valorar su nitidez | **Align** | [Alignpoints, Align y Mejores frames](steps-alignpoints-align-limit) |
| 4 Mejores frames | Conservar los frames más nítidos | **Conservar mejores frames** | [Alignpoints, Align y Mejores frames](steps-alignpoints-align-limit) |
| 5 Stack | Sumar los frames conservados en una sola imagen | **Stack** | [El paso Stack](step-stack) |
| 6 Wavelets | Enfocar el Stack | **Aplicar todo** (y **Actualizar vista previa**) | [Wavelets y Guardar](step-wavelets-save) |
| 7 Guardar | Escribir la imagen terminada en un archivo | **Guardar imagen** | [Wavelets y Guardar](step-wavelets-save) |

## Antes de abrir una grabación

Solo está disponible el paso **Abrir**. Los demás pasos están atenuados, y el área de imagen te pide que selecciones una grabación o que sueltes sobre ella un vídeo o imágenes. Pasa el puntero por un paso atenuado para ver qué hay que hacer antes, por ejemplo *Ejecuta primero Align*.

## Qué muestra un panel de paso

De arriba abajo:

1. Una línea en verde con el resultado del paso anterior, por ejemplo *Alignpoints · 82 puntos* o *Align · 10 frames valorados*. Aparece cuando estás en el siguiente paso que toca.
2. El encabezado: *Paso 3 de 7*, el nombre del paso y una frase sobre lo que hace.
3. Los ajustes que más necesitas.
4. **Avanzado**: una línea que despliega los demás ajustes del paso. No falta nada, los ajustes poco usados solo están recogidos. La ventana recuerda para cada paso si Avanzado está abierto, también tras reiniciar.
5. Abajo, el botón que ejecuta el paso, y debajo *Después:* y el paso siguiente.

Pasa el puntero por un botón o un ajuste para ver una breve explicación. Los ajustes que todavía no hacen nada están atenuados y marcados como **Aún no disponible**, así que no puedes cambiarlos por error.

## El siguiente paso se abre solo

Fuera de un cálculo, exactamente un botón de toda la ventana está relleno de naranja: el botón de la parte inferior del panel del paso. Cuando un paso se ha ejecutado, el siguiente se abre solo y su botón es el relleno. Tras **Seleccionar grabación** es Alignpoints, tras **Aplicar todo** es Guardar. Mientras se ejecuta un cálculo, el botón está bloqueado y solo **Cancelar** está relleno.

Tras **Guardar imagen**, el paso Guardar sigue abierto y muestra el resultado; en lugar de *Después:* ofrece de nuevo **Guardar imagen** y **Seleccionar otra grabación…**.

## La barra de pasos

| Aspecto de un paso | Significado |
|---|---|
| Fondo naranja | El paso que estás viendo |
| Marca verde | Hecho. Haz clic para verlo de nuevo; pasa el puntero para ver su resultado |
| Número | Posible, aún no hecho. Haz clic para abrirlo |
| Gris | Todavía no es posible. El tooltip indica qué paso falta |

Durante un cálculo no se puede hacer clic en ningún paso. **Alt+1** a **Alt+7** (en el Mac **⌥⌘1** a **⌥⌘7**, también en el menú **Ejecutar ▸ Ir al paso**) abren los pasos desde el teclado, como un clic en ellos; un paso gris no se abre. Todos los atajos están en [Menús y ajustes](menus-and-settings).

## Volver a un paso

Haz clic en un paso con una marca para ver de nuevo su resultado y sus ajustes. El panel ofrece entonces **‹Acción› de nuevo**, por ejemplo **Align de nuevo**, y un botón **Continuar:** relleno que te lleva al siguiente paso que sigue abierto. Cuando se descartarían pasos posteriores, el panel dice *Si lo ejecutas de nuevo, se descartan los resultados de los pasos posteriores.*

**Definir Alignpoints**, **Align** y **Conservar mejores frames** se pueden ejecutar de nuevo en cualquier momento una vez ejecutados, también después de Stack y Wavelets. Una nueva ejecución descarta lo que se construyó sobre la anterior, y la barra de pasos retrocede al siguiente paso que toca. Consulta [Alinear los frames](align-your-frames).

Wavelets cuenta como hecho mientras el resultado de **Aplicar todo** coincida con los ajustes actuales. Si después cambias una capa u otro ajuste del paso, pierde su marca, y también Guardar.

## Ayuda

**Ayuda** en la barra de herramientas abre esta documentación en una ventana propia, delante de la ventana principal. Tu trabajo se queda donde está, así que puedes mantener la ayuda abierta a su lado. Pulsa Esc en la ventana de ayuda, o ciérrala, cuando termines. El atajo es **F1** (Mac: **⇧⌘H**, también en la barra de menús, en **Ayuda ▸ Ayuda de Siderea Planets**); consulta [Menús y ajustes](menus-and-settings).

## Título de la ventana

El título muestra el nombre del archivo. Mientras se ejecuta un paso, muestra el paso y el porcentaje hecho, por ejemplo `Siderea Planets · Align 40%`, para que puedas seguirlo en la barra de tareas.

## Claro y oscuro

La ventana es oscura por defecto, para que no tiña cómo juzgas los colores de una imagen. Elige **Ajustes ▸ Tema ▸ Claro** para el tema claro. La zona alrededor de la imagen sigue siendo oscura en ambos temas. La elección se recuerda. En el Mac, la ventana sigue en cambio la apariencia de macOS (Ajustes del Sistema ▸ Apariencia), y no hay entrada *Tema*.

Más sobre las partes: [El área de imagen](image-area), [Menús y ajustes](menus-and-settings), [Progreso, Cancelar y Pausar](progress-cancel-pause).
