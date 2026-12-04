---
title: Progreso, Cancelar y Pausar
group: Usar la ventana
order: 9
---
# Progreso, Cancelar y Pausar

Align, Stack y Aplicar todo pueden tardar un rato. Mientras uno de ellos se ejecuta, la ventana muestra cuánto falta y te permite detenerlo.

## Mientras se ejecuta un paso

| Dónde | Qué ves |
|---|---|
| Barra de estado, primer campo | Una barra de progreso con el porcentaje completado. Vuelve a quedar vacía cuando el paso termina, tanto si finalizó como si se canceló o falló |
| Barra de estado, segundo campo | Qué está ocurriendo, por ejemplo *Alineando frame: 4* |
| Barra de estado, último campo | *Tiempo usado* y *Tiempo restante* |
| Título de la ventana | Paso y porcentaje, por ejemplo `Siderea Planets · Align 40%` |
| Barra de pasos | No se puede abrir ningún paso |
| Botón en la parte inferior del panel del paso | Bloqueado. Solo **Cancelar** está relleno |

## Cancelar y Pausar

**Cancelar** se vuelve naranja mientras se ejecuta un paso y lo detiene (**⌘.**, en Windows y Linux **Ctrl+.**); la barra de estado dice entonces *Cancelado*. **Pausar** (**⌘P**, en Windows y Linux **Ctrl+P**) pausa el paso y dice **Reanudar** hasta que lo pulsas de nuevo; el tiempo usado no cuenta mientras está en pausa. Fuera de un paso, ambos botones están bloqueados.

## Mensajes

El tercer campo de la barra de estado muestra el resultado del último paso, por ejemplo *Alineación terminada*. Un problema también se muestra allí, con la forma *‹Paso› ha fallado: ‹motivo›*, por ejemplo *Align ha fallado: …*. Un control cuya función aún no está construida aparece atenuado y dice *Aún no disponible* en su información emergente.

Cuando una ejecución termina con éxito, el siguiente paso se abre solo. Si cancelas, el paso se queda donde está.

## Aplicar todo y Actualizar vista previa

**Aplicar todo** (paso Wavelets) se puede detener y pausar como Align y Stack. Trabaja capa por capa y comprueba entre dos capas, así que **Cancelar** y **Pausar** surten efecto después de la capa que se está calculando; en una imagen grande es un momento. La barra de progreso cuenta las capas. Un **Aplicar todo** cancelado no cambia nada: la imagen conserva el resultado de la ejecución anterior, y **Guardar imagen** sigue escribiendo ese, no un resultado a medias.

**Actualizar vista previa** calcula solo el Preview Area, lo que lleva una fracción de segundo, así que no se detiene a mitad. **Cancelar** descarta el resultado cuando llega, y la imagen se queda como estaba.
