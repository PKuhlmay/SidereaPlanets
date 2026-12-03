---
title: Wavelets y Guardar
group: Usar la ventana
order: 7
---
# Wavelets y Guardar

Pasos 6 y 7: resalta el detalle fino de la imagen apilada y después escribe el resultado en un archivo. El paso Wavelets se abre tras **Stack**. ¿Algún término nuevo? Consulta el [Glosario](glossary).

## Botones

| Botón | Dónde | Qué hace | Estado |
|---|---|---|---|
| Aplicar todo | Wavelets, parte inferior del panel | Aplica los ajustes a toda la imagen. Después se abre el paso Guardar | Funciona, con progreso; **Cancelar** y **Pausar** funcionan, consulta [Progreso, Cancelar y Pausar](progress-cancel-pause) |
| Actualizar vista previa | Wavelets, a la izquierda de Aplicar todo | Calcula el Preview Area con los ajustes actuales. Solo actualiza la vista previa: lo que escribe **Guardar imagen** es el resultado de **Aplicar todo** con los mismos ajustes | Funciona. **Cancelar** descarta el resultado |
| Guardar imagen | Guardar, parte inferior del panel | Guarda la imagen enfocada con los ajustes actuales, con los valores de color y tono aplicados; ejecuta primero **Aplicar todo** si los ajustes cambiaron desde el último (consulta [Guardar y exportar](save-and-export)) | Funciona |
| Realinear con procesado | Wavelets, bajo Avanzado | Vuelve a alinear con la imagen enfocada | Atenuado: Aún no disponible |
| Stack de nuevo | Wavelets, bajo Avanzado | Vuelve a apilar | Atenuado: Aún no disponible |
| Ajustar › | Parte superior del área de imagen | Muestra u oculta el panel de ajustes de la derecha | Funciona |
| Voltear y girar | Panel de ajustes | Abre una tarjeta que refleja la imagen y la gira 90° o cualquier ángulo, consulta [Color y tonos](color-and-tones) | Funciona |
| Cambiar tamaño de imagen | Panel de ajustes | Abre una tarjeta que escala la imagen guardada según un porcentaje o a un tamaño en píxeles, consulta [Color y tonos](color-and-tones) | Funciona |
| Recortar | Panel de ajustes | Abre la herramienta de recorte: elige la parte de la imagen que se guarda, consulta [Recortar antes de guardar](save-and-export) | Funciona |
| Recortar… | Guardar, en el panel | La misma herramienta de recorte | Funciona |

Se puede guardar en cuanto existe el Stack: si **Aplicar todo** no se ha ejecutado con los valores actuales, **Guardar imagen** lo ejecuta primero. Los ajustes del paso Wavelets se guardan en el archivo de proyecto, consulta [Guardar y exportar](save-and-export).

## Ajustes del paso Wavelets

Lo primero que ves son las casillas **Color** y **Enfocar solo el brillo** y las seis capas; el resto está en **Avanzado**.

Seis capas, cada una con una casilla, **Reducir ruido** (0,00), **Enfocar** (0,100) y un control deslizante; Reducir ruido admite de 0 a 100 y Enfocar de 0 hasta el límite del filtro (0,5 Gaussiano, 0,16 Predeterminado), y un valor fuera de ese rango se recorta; el valor del control deslizante aparece como texto a su derecha. El control deslizante va de −5,0 a 100,0 y empieza en 1,0. El botón **Vista previa** de una capa (un ojo) está atenuado: **Aún no disponible**. **Restablecer Wavelets**, un enlace junto al encabezado, devuelve todas las capas a estos valores.

**Color** y **Enfocar solo el brillo** deciden cómo se trata el color, consulta [Enfoque con Wavelets](wavelet-sharpening). Ambos están bloqueados para grabaciones en escala de grises, y *Enfocar solo el brillo* también sin Color.

| Ajuste bajo Avanzado (grupo *Ajustes de Wavelets*) | Predeterminado |
|---|---|
| Ejecutar Aplicar todo automáticamente, Conservar valores de capa en un Stack nuevo, Mover todos los controles juntos | desactivado (consulta [Enfoque con Wavelets](wavelet-sharpening)) |
| Espaciado de capas | Lineal (o Diádico (2^n)) |
| Tamaño de la primera capa | 1 |
| Incremento de tamaño | 0 |
| Filtro Wavelet | Gaussiano (o Predeterminado) |

La vista previa se actualiza mientras mueves un control deslizante; cómo funciona y qué hace cada ajuste está en la página [Enfoque con Wavelets](wavelet-sharpening). **Cargar esquema…** y **Guardar esquema…** (bajo Avanzado) abren y guardan archivos de esquema de Wavelets (`.rwv`). La lista *Esquemas guardados* está **Aún no disponible**.

## Casillas del menú Mostrar

En los pasos Wavelets y Guardar, **Mostrar ▾**, arriba a la derecha de la imagen, contiene: Mostrar imagen completa · Mostrar Alignpoints · Mostrar Preview Area. **Mostrar imagen completa** está **Aún no disponible**. **Antes/Después** en la barra de zoom compara con el Stack sin enfocar, consulta [El área de imagen](image-area).

## Ajustes de imagen (derecha)

Quince botones en tres columnas, de Histogram a Recortar. Histogram, Gamma, Mezcla de color, RGB Align, RGB Balance, Reducción de ruido/anillos, Enmascarado, Voltear y girar y Cambiar tamaño de imagen funcionan: cada uno es un interruptor para su propia tarjeta sobre la imagen, consulta [Color y tonos](color-and-tones). **Ver comparación** es un interruptor para la vista dividida de Stack y resultado. **Recortar** abre la herramienta de recorte, consulta [Recortar antes de guardar](save-and-export). RGB Align y RGB Balance necesitan una imagen en color y están atenuados para una grabación en escala de grises. Los otros cuatro (Ver ampliado, Ver tamaño del Stack, Filtro Wavelet y Mostrar gráfico de líneas) están atenuados y no se pueden pulsar: **Aún no disponible**.

**Contraste/Brillo** tiene dos controles deslizantes, cada uno con su etiqueta y un campo encima. Contraste empieza en 100 y Brillo en 0. **Restablecer** devuelve ambos. **Mantener** está **Aún no disponible**. **Recordar**, **Restaurar** y **Diferencia** conservan y comparan imágenes, consulta [Color y tonos](color-and-tones); *Imagen recordada* está bloqueada hasta que se recuerde algo.

## Guardar

El paso Guardar guarda el Stack enfocado con tus ajustes de color y tono. Encima de **Guardar imagen** está el grupo **Recorte** con **Recortar…**: recorta la imagen a un rectángulo al guardarla, consulta [Recortar antes de guardar](save-and-export). El grupo **Tamaño** indica el tamaño del archivo y si la imagen está volteada o girada; los valores se fijan con **Voltear y girar** y **Cambiar tamaño de imagen** en el paso Wavelets. **Guardar imagen** abre la lista de tipos de archivo, consulta [Guardar y exportar](save-and-export). Si el resultado de **Aplicar todo** no coincide con los valores actuales, el panel dice que tus últimos cambios se aplican primero a toda la imagen (Aplicar todo). Tras guardar, el paso muestra el nombre del archivo; **Guardar imagen** sigue disponible, para otro tipo de archivo u otro lugar, y **Seleccionar otra grabación…** funciona como **Seleccionar grabación**. Con **Enviar a Siderea al guardar** activado (solo Mac), el grupo **Siderea** envía cada imagen guardada a Siderea Viewer, consulta [Guardar y exportar](save-and-export).
