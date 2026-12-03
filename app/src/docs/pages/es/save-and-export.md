---
title: Guardar y exportar
group: Resultados
order: 8
---
# Guardar y exportar

Pulsa **Guardar imagen** para escribir un resultado en un archivo. Es el botón del paso *Guardar* (la imagen enfocada). Para la imagen apilada, haz clic en el paso *Stack* de la barra de pasos una vez hecho el Stack: **Guardar imagen** está entonces bajo el resultado. El diálogo de archivo es el de tu sistema operativo. **⌘S** (Windows y Linux: **Ctrl+S**) hace lo mismo sin la lista: guarda en el último tipo de archivo que elegiste, *TIFF (16 bit)* al principio.

En el paso *Guardar*, el archivo se parece a la imagen de la ventana: los valores de RGB Align, Mezcla de color, RGB Balance, Histogram, Gamma y Contraste/Brillo se aplican a la imagen enfocada antes de escribirla, con precisión completa (no a partir de la imagen de 8 bits de la pantalla). Con todos ellos en sus valores iniciales, la imagen enfocada se escribe sin cambios. El paso *Stack* guarda el Stack sin estos valores. La imagen enfocada es el resultado de **Aplicar todo**. No tienes que ejecutarlo antes de guardar: consulta más abajo.

## Elegir el formato

Al pulsar **Guardar imagen** se abre primero una lista corta de tipos de archivo, como *TIFF (16 bit) · .tif…*: siete para la imagen apilada (paso Stack), cinco para la imagen enfocada (paso Guardar). Elige uno y se abre el diálogo de archivo de tu sistema operativo para ese tipo. El tipo de archivo decide el formato, no la terminación que escribas: si la terminación no encaja, Siderea Planets la sustituye. El diálogo propone el nombre de tu grabación y se abre en su carpeta.

La lista muestra los tipos en este orden:

| Tipo de archivo | Terminación | Qué escribe | Paso Stack | Paso Guardar |
|---|---|---|---|---|
| BMP (8 bit) | .bmp | 8 bits por canal | Ofrecido | Ofrecido |
| JPEG (8 bit) | .jpg | 8 bits por canal, con pérdida | Ofrecido | Ofrecido |
| FITS (16 bit) | .fit | Entero de 16 bits | Ofrecido | Ofrecido |
| FITS (32 bit) | .fit | Entero de 32 bits | Ofrecido | No ofrecido |
| TIFF (16 bit) | .tif | 16 bits por canal, sin comprimir | Ofrecido | Ofrecido |
| PNG (16 bit) | .png | 16 bits por canal | Ofrecido | Ofrecido |
| FITS (32 bit float) | .fit | Coma flotante de 32 bits | Ofrecido | No ofrecido |

- **Para seguir procesando** en otros programas, elige TIFF o PNG (16 bit), o FITS si el programa espera archivos de astronomía. Conservan los pasos tonales finos que produce el enfoque.
- **Para compartir**, elige JPEG. Es más pequeño, pero pierde algo de detalle.
- El negro es el valor más bajo y el blanco el valor más alto del formato, así que un archivo de 16 bits usa todo el rango de 0 a 65535.
- **Guardar imagen** en el paso Guardar escribe lo que producen los ajustes actuales. El paso se puede abrir en cuanto existe el Stack. Si moviste un control deslizante, cambiaste un valor de una capa, activaste o desactivaste **Color** o **Enfocar solo el brillo**, hiciste un **Stack** nuevo o todavía no has pulsado **Aplicar todo**, Siderea Planets ejecuta primero **Aplicar todo** con los valores actuales y después guarda. Esa ejecución muestra el progreso como cualquier otra y se puede cancelar con **Cancelar**; si la cancelas, o falla, no se guarda nada y la barra de estado lo dice. Si no ha cambiado nada desde el último **Aplicar todo**, el archivo se escribe al instante. Cambiar el Preview Area no inicia un nuevo **Aplicar todo**, porque solo decide lo que muestra la vista previa. Las tarjetas de color y tono (RGB Align, Mezcla de color, RGB Balance, Histogram, Gamma, Contraste/Brillo) se aplican al escribir el archivo, así que nunca necesitan un nuevo **Aplicar todo**. **Actualizar vista previa** solo cambia el Preview Area y no se guarda.
- Una imagen en color se escribe con sus tres canales en un solo archivo. Un archivo FITS los guarda como tres planos (rojo, verde, azul). Las imágenes en blanco y negro siguen con un solo canal.

> Un archivo existente con el mismo nombre solo se sustituye cuando el archivo nuevo se ha escrito por completo. Si el guardado falla, el archivo anterior se queda como estaba.

## Voltear, girar y cambiar el tamaño antes de guardar

**Voltear y girar** y **Cambiar tamaño de imagen** en el panel de ajustes del paso Wavelets cambian la imagen que escribe **Guardar imagen**, para todos los tipos de archivo de los pasos *Wavelets* y *Guardar*. Consulta [Color y tonos](color-and-tones) para ver las tarjetas. La imagen pasa por estos pasos en este orden:

1. **Aplicar todo** y las tarjetas de color y tono (la imagen enfocada tal como la ves)
2. **Voltear y girar** (el área de imagen muestra el resultado al instante)
3. **Recortar** (el rectángulo se define sobre la imagen volteada y girada, así que es exactamente lo que ves)
4. **Cambiar tamaño de imagen** (el último paso: escala lo que queda tras el recorte; el área de imagen no lo muestra, la tarjeta y el paso Guardar indican el tamaño)

El paso Guardar indica el tamaño del archivo antes de guardar: *La imagen se guarda a 300 × 400 px.* La imagen apilada que se guarda desde el paso *Stack* siempre se escribe tal cual.

## Recortar antes de guardar

Usa **Recortar** para guardar solo una parte de la imagen enfocada, por ejemplo un planeta en el centro de un borde oscuro, con una forma pensada para imprimir o publicar. El recorte funciona con todos los tipos de archivo de **Guardar imagen** en los pasos *Wavelets* y *Guardar*.

Abre la herramienta de recorte de una de dos maneras: pulsa **Recortar** en el panel de ajustes del paso Wavelets, o pulsa **Recortar…** en el paso Guardar, encima de **Guardar imagen**. Es la misma herramienta. Aparece un rectángulo sobre la imagen, con todo lo que queda fuera atenuado, y la tarjeta **Recortar** se muestra arriba a la derecha.

- **Formato** es **Libre**, **1:1**, **3:2** o **4:3**. Con un formato fijo, el rectángulo mantiene su forma mientras lo arrastras. Sigue siendo apaisado (más ancho que alto) o vertical (más alto que ancho), tal como está; para cambiarlo, dibuja un rectángulo nuevo arrastrando en sentido contrario. Elegir otro formato da otra forma al rectángulo alrededor de su centro.
- **Mueve** el rectángulo arrastrándolo por dentro y **cambia su tamaño** con los pequeños cuadrados de sus bordes y esquinas. No puede salirse de la imagen y no puede ser menor de 8 × 8 píxeles. Arrastrar fuera del rectángulo dibuja uno nuevo.
- Una **pequeña cruz** marca el centro del rectángulo, y unas líneas finas lo dividen en tercios, para ayudarte a alinear el planeta.
- El **tamaño** en píxeles (ancho × alto) se muestra en la esquina del rectángulo y en la tarjeta.
- **Ver comparación** se desactiva mientras la herramienta de recorte está abierta, porque el rectángulo se define sobre una sola imagen; púlsalo de nuevo después de **Hecho** o **Cancelar**.
- **Restablecer** recupera la imagen completa (el siguiente arrastre dibuja un rectángulo nuevo). **Cancelar**, o la cruz de la tarjeta, cierra la herramienta y descarta tus cambios. **Hecho** conserva el rectángulo.

Tras **Hecho**, la imagen muestra el rectángulo con el exterior atenuado, y el paso Guardar dice *Solo se guarda 800 × 600 px.* **Quitar recorte** lo elimina de nuevo. **Guardar imagen** escribe entonces solo lo que hay dentro del rectángulo, con precisión completa y con los valores de color y tono aplicados; el rectángulo no se reduce ni se escala. El rectángulo se define sobre la imagen después de **Voltear y girar** (consulta arriba), así que voltear o girar la imagen lo elimina, y **Cambiar tamaño de imagen** escala lo que hay dentro. El rectángulo pertenece a la imagen apilada: un nuevo **Stack**, u otra grabación, lo elimina. No se guarda en un archivo de proyecto. La imagen apilada que se guarda desde el paso *Stack* siempre se escribe entera.

## Enviar a Siderea (Mac)

En el Mac, **Guardar imagen** puede enviar cada imagen guardada a la app Siderea, para que la veas en iPhone y iPad en **Siderea Viewer**. Actívalo con la casilla **Enviar a Siderea al guardar** del grupo **Siderea** del paso *Guardar*; la elección se recuerda. Vale para cada **Guardar imagen**, para todos los tipos de archivo y también en el paso *Stack*. El grupo solo aparece en el Mac.

Siderea Planets escribe en la carpeta *Siderea* de iCloud Drive, la que usa también Siderea Stack; iCloud Drive entrega después los archivos a tus dispositivos. Abre Siderea Stack una vez para que la carpeta exista. Mientras falte, la casilla está atenuada y el grupo lo dice.

Cada grabación obtiene en el visor su propio proyecto, con el nombre de la grabación y *· Planets* al final, para que nunca se mezcle con un proyecto de Siderea Stack del mismo nombre. En cada envío entra en el proyecto una vista previa de la imagen: la imagen exactamente como se guardó (con los valores de color y tono, volteo y giro, recorte y cambio de tamaño), de 2048 píxeles como máximo en el lado largo. En los tres tipos de archivo FITS se envía además completo el archivo FITS guardado. Si guardas de nuevo con el mismo nombre de archivo, la imagen sustituye a la anterior en el proyecto y reaparece si la habías ocultado en el visor.

Un envío que falla nunca hace fallar el guardado: el archivo se escribe primero y la barra de estado dice después *Guardado JUPITER.tif · enviado a Siderea* o *Guardado JUPITER.tif · no se pudo enviar a Siderea:* con el motivo. Siderea Planets no coordina la escritura con el visor: una imagen que quitaste en el visor puede volver si iCloud Drive aún no había entregado esa eliminación a tu Mac cuando guardas de nuevo.

## Salir con un resultado sin guardar

La imagen apilada y la imagen enfocada no forman parte de un archivo de proyecto, y cerrar la app no las escribe. Por eso, abrir otra grabación o proyecto, iniciar un proyecto nuevo (**Nuevo proyecto**), cerrar la ventana (el botón de cerrar, **Alt+F4**, o **⌘W** en el Mac) y salir preguntan *¿Descartar el resultado sin guardar?* cuando el Stack, o la imagen enfocada tras **Aplicar todo**, no se ha escrito en un archivo con **Guardar imagen**. **Cancelar** (la opción predeterminada, también Esc) deja todo como está; **Descartar y abrir**, **Descartar y empezar de nuevo**, **Descartar y cerrar** o **Descartar y salir** continúa y el resultado se pierde. No hay pregunta cuando todavía no se ha apilado nada, cuando el Stack se guardó y no se enfocó nada después, o cuando la imagen enfocada se guardó. La pregunta cuenta solo lo que se muestra en la ventana: un archivo de proyecto recupera la grabación y los ajustes, no las imágenes.

Cada ventana pregunta por su propio resultado: cerrar una ventana solo afecta a lo que contiene. **Salir** pregunta en cada ventana que contenga un resultado sin guardar, una tras otra; **Cancelar** en cualquiera de ellas detiene la salida (consulta [Menús y ajustes](menus-and-settings)).

## Guardar un proyecto

Un proyecto recuerda tu sesión: la grabación y los ajustes de los pasos (ajustes de Alignpoints, opciones de apilado, capas de Wavelets, color) y los archivos del Darkframe, el Flatfield y la imagen de referencia, consulta [Darkframe, Flatfield e imagen de referencia](calibration). Guárdalo con **Guardar proyecto…** en la barra de herramientas y ábrelo de nuevo más tarde con **Abrir proyecto…**. Ambos botones están a la derecha de los menús; **Guardar proyecto…** está bloqueado hasta que hay una grabación abierta, y ambos están bloqueados mientras se ejecuta un cálculo. Los archivos de proyecto terminan en `.sidereaplanets`. Un doble clic en un archivo de proyecto lo abre (Mac: Finder; Windows y Linux: el gestor de archivos, tras instalar con el instalador o el paquete), y también soltarlo sobre la ventana. Si Siderea Planets ya se está ejecutando en Windows o Linux, el proyecto se abre en la ventana en la que trabajaste por última vez si aún no tiene grabación, y en una ventana nueva en caso contrario.

Cuando abres un proyecto y un archivo de grabación se ha movido o borrado, Siderea Planets te dice qué archivo falta. Las imágenes en sí no se guardan en el proyecto; Align y Stack se ejecutan de nuevo sobre la grabación. Un Darkframe, Flatfield o imagen de referencia cuyo archivo se ha movido o borrado se nombra en la barra de estado y se deja fuera. El paso Wavelets sigue bloqueado hasta que se ha ejecutado Stack, así que los valores de las capas del proyecto se conservan para esa primera imagen apilada, aunque **Conservar valores de capa en un Stack nuevo** esté desactivado; los vuelves a ver en cuanto se abre el paso Wavelets. Una segunda imagen apilada devuelve las capas a sus valores iniciales como siempre.

## Esquemas de Wavelets

**Guardar esquema…** y **Cargar esquema…** en el paso Wavelets (bajo **Avanzado**) guardan los seis ajustes de capa en un pequeño archivo de esquema de Wavelets con la terminación `.rwv`. Cárgalo de nuevo para recuperar los mismos valores de capa.

## Vídeos alineados y promediados

En el paso Stack, bajo **Avanzado**, el grupo **Crear AVI** tiene dos botones, **Guardar vídeo alineado…** y **Guardar vídeo promediado…**. Ambos necesitan que el paso Align esté hecho y usan los Alignpoints y los frames que quedan tras **Conservar mejores frames** (los frames marcados de la Lista de frames). Tras pulsar uno, elige un nombre en el diálogo de archivo; el vídeo se escribe entonces con progreso, y **Cancelar** y **Pausar** funcionan como en Stack. Un vídeo cancelado o fallido no deja ningún archivo. Ambos escriben un AVI sin comprimir del tamaño del frame de referencia, así que el archivo resulta grande; no hay códec ni ajuste de calidad. El límite de tamaño es 4 GiB; un vídeo más largo se detiene con un mensaje.

| Botón | Qué contiene el vídeo |
|---|---|
| Guardar vídeo alineado… | Cada frame que queda, movido sobre el frame de referencia como lo hace Stack (cuentan *Corregir geometría*, *Igualar el brillo de los frames* y *Usar puntos más cercanos*). Las partes que un frame no cubre son negras. *Ordenar por calidad* pone primero el mejor frame. |
| Guardar vídeo promediado… | Un promedio móvil: cada frame del vídeo es la media de *Promedio de n frames* frames alineados consecutivos, y la ventana avanza de frame en frame. De N frames salen N − n + 1 frames de vídeo; con menos de n frames, un solo frame con su media. |

La velocidad del vídeo es *Frecuencia de frames (fps)* (predeterminado 25). Si hay cargado un Darkframe o un Flatfield, los frames del vídeo se corrigen con ellos, consulta [Darkframe, Flatfield e imagen de referencia](calibration).
