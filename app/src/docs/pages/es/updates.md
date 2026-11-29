---
title: Actualizaciones
group: Usar la ventana
order: 8.5
---
# Actualizaciones

Siderea Planets puede buscar una versión nueva e instalarla por ti. Las versiones nuevas se publican como releases en GitHub; la app las encuentra allí.

## Buscar una versión nueva

- **Al iniciar.** Al iniciarse, la app busca una versión nueva, como máximo una vez al día. Lo desactivas con **Ajustes ▸ Buscar actualizaciones automáticamente**. Si el ordenador no tiene conexión, esta comprobación no dice nada; lo intenta de nuevo en el siguiente inicio de otro día.
- **A mano.** **Buscar actualizaciones…** busca al instante, cuando quieras. En el Mac está en el menú **Siderea Planets**; en Windows y Linux está en el menú **Ajustes** de la barra de herramientas. El resultado aparece en la barra de estado: *Siderea Planets está actualizado*, o un aviso de que la comprobación no funcionó (por ejemplo porque no hay conexión). Está bloqueado mientras se ejecuta un cálculo.

## El diálogo

Cuando hay una versión nueva, un diálogo muestra su número y las novedades (las notas de la versión). Tienes tres opciones:

- **Instalar y reiniciar** descarga la actualización, la instala y vuelve a iniciar Siderea Planets. El botón está bloqueado mientras se ejecuta un cálculo (Align, Stack, Wavelets …); su información emergente lo indica. Espera a que el cálculo termine, o cancélalo. El trabajo sin guardar no se guarda por ti: usa antes **Guardar proyecto…** si quieres conservar la sesión.
- **Más tarde** cierra el diálogo. La comprobación automática ofrece la misma versión de nuevo al día siguiente.
- **Omitir esta versión** cierra el diálogo y la comprobación automática no vuelve a mencionar esta versión. Una versión más reciente se sigue ofreciendo. **Buscar actualizaciones…** muestra siempre la versión más reciente, omitida o no.

La actualización se comprueba contra una firma antes de instalarse; una descarga que haya sido modificada por el camino se rechaza.

## Qué hace cada instalación

| Instalación | Se actualiza sola |
|---|---|
| App de macOS | sí |
| Instalador de Windows | sí |
| Versión portátil de Windows (el ZIP) | no |
| AppImage de Linux | sí |
| Paquete `.deb` de Linux | no |

El paquete `.deb` pertenece a tu gestor de paquetes, y la versión portátil de Windows es un único EXE que nunca se instaló, así que Siderea Planets no puede sustituir ninguno de los dos. El diálogo te avisa igualmente de la versión nueva, con la dirección de la página de la versión: descarga el nuevo `.deb` e instálalo como antes, o descomprime el nuevo ZIP sobre el antiguo. Si quieres una app que se actualice sola, usa el instalador de Windows o, en Linux, el AppImage.
