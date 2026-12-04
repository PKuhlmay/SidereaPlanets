---
title: Menús y ajustes
group: Usar la ventana
order: 8
---
# Menús y ajustes

Un menú se cierra con Esc o con un clic fuera de él. Una entrada con una flecha abre un submenú a su derecha.

## Grabaciones recientes

Las grabaciones que abriste por última vez, la más reciente primero (hasta diez). Un clic vuelve a abrir el archivo. En la barra de menús del Mac (**Archivo ▸ Abrir recientes**), cada entrada nombra la carpeta después del nombre del archivo, por ejemplo *JUPITER.SER — /Users/me/Astro/2026-11-27*, porque un menú nativo no puede mostrar un tooltip; una carpeta larga se acorta por el medio. En el menú de la barra de herramientas, la carpeta está en el tooltip. Cuando todavía no hay ninguna, el menú dice *Sin grabaciones recientes*. La lista se conserva entre sesiones. **Borrar recientes** al final del menú (y bajo la lista en el paso *Abrir*) la vacía; los archivos siguen donde están y la grabación que está abierta sigue abierta. Para quitar una sola entrada, haz clic en la **×** de su extremo o haz clic derecho sobre ella y elige **Quitar de la lista**; el archivo permanece donde está y no se abre nada.

## Ajustes

En Windows y Linux, la barra de herramientas tiene un menú **Ajustes** con las entradas de abajo (**Ctrl+,** lo abre). En el Mac no existe ese menú: **Siderea Planets ▸ Ajustes… (⌘,)** abre una **ventana Ajustes** propia con **CPU**, **Preview Area**, **Idioma**, **Luz roja**, **Mostrar controles avanzados**, **Mostrar uso de CPU y memoria** y **Buscar actualizaciones automáticamente**; un cambio surte efecto al instante y se conserva como se describe abajo. Esc cierra la ventana.

| Entrada | Opciones | Predeterminado |
|---|---|---|
| Preview Area | 2048 × 2048 px · 1024 × 1024 px · 512 × 512 px · 256 × 256 px · 128 × 128 px | 512 × 512 px; el tamaño que elijas se conserva entre sesiones |
| Tema | Oscuro · Claro · Luz roja. En el Mac la ventana sigue a macOS, y *Luz roja* es una casilla en la ventana Ajustes | Oscuro; tu elección se conserva entre ejecuciones |
| Idioma | English · Deutsch · Français · Italiano · Español, cada uno con su propio nombre; consulta *Idioma* más abajo | el idioma del ordenador si la app lo tiene, si no English; tu elección se conserva entre sesiones |
| Mostrar controles avanzados | casilla: abre la sección *Avanzado* de cada panel de paso cuando la marcas. Después puedes cerrar y abrir cada sección por separado; al desmarcarla, quedan como están | desactivado; tu elección se conserva entre sesiones |
| Mostrar uso de CPU y memoria | casilla: la carga de CPU de la app como porcentaje de todos los núcleos y la memoria que ocupa, en el extremo izquierdo de la barra de estado. Se mide una vez por segundo mientras la ventana está visible; si la desmarcas, el campo desaparece y no se mide nada | activado |
| Buscar actualizaciones automáticamente | casilla: busca una versión nueva al iniciar la app, como máximo una vez al día, consulta [Actualizaciones](updates) | activado |
| Buscar actualizaciones… | (Windows y Linux; en el Mac está en el menú *Siderea Planets*) busca una versión nueva al instante | |

**Luz roja** es para la noche en el telescopio: toda la ventana pasa a rojo sobre negro, para que los ojos sigan adaptados a la oscuridad. La imagen misma conserva sus colores, porque en ella juzgas la nitidez y el color; un planeta brillante sigue brillando. Las líneas de un gráfico que de otro modo solo se distinguen por el color se reconocen en luz roja por sus guiones.

Debajo, bajo *Aún no disponible*, el menú muestra entradas atenuadas que todavía no usa ningún paso: Procesamiento automático, Detectar color/B/N automáticamente, Ajuste de luminancia, Estirar FIT/TIFF, Reproducir sonidos, Intercambiar canal rojo/azul, Esperar al cargar una sola imagen, Maximizar durante los mensajes, Guardar en subcarpeta y Restar bias. Las casillas que activan y desactivan cosas sobre la imagen no están en un menú de la barra de herramientas, sino en **Mostrar ▾**, arriba a la derecha de la imagen, consulta [El área de imagen](image-area). El **Preview Area** es la parte de la imagen que calcula la vista previa de Wavelets, consulta [Enfoque con Wavelets](wavelet-sharpening).

## Idioma

La ventana, sus menús, los mensajes de estado, los diálogos y esta documentación están disponibles en **English**, **Deutsch**, **Français**, **Italiano** y **Español**. En el primer inicio, la app usa el idioma del ordenador, o English si no lo tiene. **Ajustes ▸ Idioma** lo cambia; cada idioma aparece con su propio nombre, así que puedes encontrarlo aunque la ventana esté en un idioma que no lees. El cambio se aplica al instante, sin reiniciar, en la ventana principal, en la ventana Ajustes, en esta Ayuda y, en el Mac, en la barra de menús, y se conserva para el siguiente inicio.

- La Ayuda muestra las páginas en el idioma que elegiste. Una página que todavía no está traducida se muestra en English.
- English es el idioma de origen; el alemán está escrito a mano. **El francés, el italiano y el español son traducciones automáticas** y pueden contener errores: el diálogo Acerca de lo indica cuando uno de ellos está activo. Las correcciones son bienvenidas, consulta la sección *Translations* de CONTRIBUTING.md en el código fuente.
- Los términos técnicos de la astrofotografía conservan su nombre en inglés cuando es el que encuentras en otros programas y foros: Alignpoints, Align, Stack, Wavelets, Preview Area, Darkframe, Flatfield y frames. El [Glosario](glossary) nombra las dos formas, la inglesa y la local.
- Los números, los tamaños y las fechas siguen el idioma: el alemán usa coma decimal (*0,50*), el inglés punto (*0.50*). En un campo numérico puedes escribir punto o coma.
- Los textos que vienen del propio motor de cálculo, como el detalle técnico de un error de archivo, y la lista de licencias de terceros se quedan en inglés.

## Barra de herramientas

**Seleccionar grabación…** abre una grabación, como el botón del paso *Abrir*; también puedes soltar un vídeo o imágenes sobre la ventana. **Nuevo proyecto**, junto a los menús, devuelve la ventana al inicio (consulta *Archivo* más abajo); está bloqueado mientras se ejecuta un cálculo y mientras no haya ninguna grabación abierta. **Nueva ventana** abre otra ventana con un proyecto aparte (consulta *Varias ventanas*); siempre está disponible. **Abrir proyecto…** y **Guardar proyecto…**, junto a los menús, abren y guardan un archivo de proyecto (consulta [Guardar y exportar](save-and-export)). **Abrir proyecto…** está bloqueado mientras se ejecuta un cálculo; **Guardar proyecto…** también está bloqueado hasta que hay una grabación abierta. El campo **CPU** (núcleos de CPU que usar; en el Mac está en la ventana Ajustes en lugar de la barra de herramientas) es el número de hilos que usan todos los cálculos: Definir Alignpoints, Align, Stack, Guardar vídeo alineado y Guardar vídeo promediado, la vista previa de Wavelets y Aplicar todo, los paneles de color y tono, y el guardado de una imagen. Empieza en el número de núcleos lógicos de tu ordenador y va de 1 hasta ese número; un valor menor o mayor se ajusta al más cercano. Así se usan todos los núcleos desde el principio; baja el número si el ordenador debe quedar libre para otro trabajo. Un cambio se aplica al siguiente cálculo; uno en curso termina con el número con el que empezó. El valor no se guarda en el archivo de proyecto, porque el número de núcleos pertenece al ordenador. **Acerca de** muestra la versión de Siderea Planets, su licencia (GPL-3.0-or-later) y un enlace al código fuente; **Licencias de terceros** en el mismo diálogo enumera las licencias de los componentes que contiene el programa. Esc cierra el diálogo.

En una ventana estrecha algunos botones de la barra de herramientas muestran solo su icono para que todo quepa; la información emergente (tooltip) sigue diciendo qué hace el botón y un lector de pantalla sigue leyendo su nombre. El campo **CPU** pierde primero su etiqueta, luego **Acerca de**, **Ayuda**, **Guardar proyecto…**, **Abrir proyecto…** y **Nuevo proyecto**, y por último **Cancelar** y **Pausar** juntos. **Acerca de** muestra entonces un círculo de información, **Cancelar** una cruz y **Pausar** un símbolo de pausa (un símbolo de reproducción mientras el cálculo está en pausa). En una ventana más ancha las etiquetas vuelven.

## Varias ventanas

**Nueva ventana** (**⇧⌘N**, en Windows y Linux **Ctrl+Mayús+N**; en la barra de herramientas junto a *Nuevo proyecto* y, en el Mac, en el menú *Archivo*) abre otra ventana en el estado inicial vacío. Cada ventana es un proyecto aparte: tiene su propia grabación, sus propios alignpoints, resultados, su propio progreso, **Cancelar** y **Pausa**. Así puedes alinear una grabación mientras miras otra, y un cálculo en una ventana no afecta a las demás. El título de una ventana nombra la grabación o el proyecto que contiene, de modo que se distinguen; en el Mac las lista el menú **Ventana**.

Todas las ventanas se ejecutan en el mismo ordenador. El número de hilos de **CPU** vale para todas; si dos ventanas calculan a la vez, se reparten los núcleos y cada cálculo tarda más. Los ajustes, la lista de *Grabaciones recientes*, los esquemas, el tema y el idioma son los mismos en todas las ventanas; un cambio en una se ve enseguida en las demás.

En el Mac, la barra de menús y los atajos actúan sobre la ventana en la que trabajaste por última vez. Un archivo que se abre desde fuera (doble clic en el Finder, **Abrir con**, un segundo inicio en Windows y Linux) se abre en esa ventana si todavía no tiene grabación, y en una ventana nueva en caso contrario.

Cerrar una ventana termina su proyecto: la grabación y los resultados se descartan, se libera la memoria y se detiene un cálculo que siga en curso. Si la ventana contiene un resultado sin guardar, se te pregunta antes (consulta [Guardar y exportar](save-and-export)). **Salir de Siderea Planets** (**⌘Q**) pregunta en cada ventana que contenga un resultado así, una tras otra, y lleva esa ventana al primer plano cada vez; **Cancelar** en cualquiera de ellas detiene la salida, y también lo hace cerrar la ventana que está preguntando. En Windows y Linux no hay Salir: cerrar la última ventana termina la app.

## En el Mac

El Mac tiene una barra de menús además de la barra de herramientas; cada elemento hace lo mismo que el botón equivalente de la ventana y está atenuado cuando el botón está bloqueado.

- **Siderea Planets ▸ Acerca de Siderea Planets** abre el mismo diálogo Acerca de que la barra de herramientas (versión, licencia, código fuente). **Buscar actualizaciones…** busca una versión nueva, consulta [Actualizaciones](updates). **Ajustes… (⌘,)** abre la ventana Ajustes (consulta *Ajustes* más arriba). **Salir de Siderea Planets (⌘Q)** pregunta antes cuando un resultado no está guardado (consulta [Guardar y exportar](save-and-export)). El tema sigue la apariencia de macOS, clara u oscura, también mientras la app se ejecuta, así que no hay entrada *Tema*; *Luz roja* en la ventana Ajustes cambia a luz roja y vuelve. La barra de herramientas del Mac no tiene ni el menú *Ajustes* ni el campo *CPU*; ambos están en la ventana Ajustes.
- **Archivo** tiene **Nuevo proyecto (⌘N)**, que devuelve la ventana al inicio: la grabación, los alignpoints, el Stack y todos los demás resultados se cierran y vuelve a verse el paso *Abrir*. Tus ajustes, los esquemas y las *Grabaciones recientes* se quedan como están. La entrada está atenuada mientras se ejecuta un cálculo y mientras no haya ninguna grabación abierta; si el Stack o la imagen enfocada no se han guardado, se te pregunta antes (consulta [Guardar y exportar](save-and-export)). El menú tiene también **Nueva ventana (⇧⌘N)** (consulta *Varias ventanas*), **Seleccionar grabación… (⌘O)**, **Abrir recientes** (la lista de *Grabaciones recientes*, con la carpeta de cada archivo; está atenuada mientras se ejecuta un cálculo, y **Borrar menú** al final la vacía), **Abrir proyecto…**, **Guardar imagen… (⌘S)** y **Guardar proyecto…**. **Guardar imagen…** escribe el Stack o la imagen enfocada en el último tipo de archivo elegido (*TIFF (16 bit)* al principio), sin volver a preguntar el tipo; está atenuado hasta que existe el Stack.
- **Edición** tiene Deshacer, Rehacer, Cortar, Copiar, Pegar y Seleccionar todo para los campos de número y de texto.
- **Visualización** tiene **Ampliar (⌘+)**, **Reducir (⌘-)**, **Ajustar a la ventana (⌘0)** y **Tamaño real (⌘1)** para la imagen; **Frame anterior (⌥⌘←)** y **Frame siguiente (⌥⌘→)**, que funcionan en los pasos con barra de frames; **Mostrar imagen**, las casillas del menú **Mostrar ▾** de la esquina superior derecha de la imagen (consulta [El área de imagen](image-area)) para el paso en el que estás, de modo que puedas activarlas sin el ratón; y pantalla completa. *Mostrar imagen* dice *Nada que mostrar* hasta que hay una grabación abierta y el paso no es *Abrir*.
- **Ejecutar** tiene **Cancelar (⌘.)**, **Pausar (⌘P)** (dice **Reanudar** mientras está en pausa) e **Ir al paso** con los siete pasos, con los nombres de la barra de pasos (*Abrir*, *Alignpoints*, *Align*, *Mejores frames*, *Stack*, *Wavelets*, *Guardar*; ⌥⌘1 a ⌥⌘7), que abren un paso como un clic en la barra de pasos.
- **Ventana** tiene Minimizar y Zoom, y después la lista de las ventanas abiertas con su título; al elegir una, pasa al primer plano. **Ayuda ▸ Ayuda de Siderea Planets (⇧⌘H)** abre esta documentación.

Al hacer doble clic en un archivo de proyecto (`.sidereaplanets`) en el Finder, o al elegir **Abrir con ▸ Siderea Planets**, se abre el proyecto. **Abrir con** y soltar sobre el icono del Dock (o sobre la app en el Finder) también funcionan con grabaciones: vídeos SER y AVI, frames FITS e imágenes fijas (BMP, JPEG, TIFF, PNG). Varios archivos de imagen soltados juntos se abren como una serie. Siderea Planets es la app predeterminada solo para archivos SER; para los demás tipos se ofrece en **Abrir con** y no sustituye al programa que hayas elegido. En Windows y Linux, un doble clic en un archivo de proyecto en el gestor de archivos hace lo mismo, una vez instalada la app con su instalador o paquete; si Siderea Planets ya se está ejecutando, el proyecto se abre en la ventana en la que trabajaste por última vez si está vacía, y en una ventana nueva en caso contrario. Soltar una grabación o un archivo de proyecto sobre la ventana también la abre.

## Atajos de teclado

Los atajos usan **⌘ (Cmd)** en el Mac y **Ctrl** en Windows y Linux. Los atajos de los pasos difieren porque Alt y un dígito solo están libres en Windows.

| Qué | Mac | Windows y Linux |
|---|---|---|
| Nuevo proyecto | ⌘N | Ctrl+N |
| Nueva ventana | ⇧⌘N | Ctrl+Mayús+N |
| Seleccionar grabación… | ⌘O | Ctrl+O |
| Guardar imagen… (en el último tipo de archivo elegido) | ⌘S | Ctrl+S |
| Menú Ajustes | ⌘, | Ctrl+, |
| Cancelar un cálculo | ⌘. | Ctrl+. |
| Pausar o reanudar un cálculo | ⌘P | Ctrl+P |
| Abrir el paso 1 a 7 | ⌥⌘1 a ⌥⌘7 | Alt+1 a Alt+7 |
| Frame anterior y siguiente | ← → o ⌥⌘← y ⌥⌘→ o ⌘[ y ⌘] | ← → o Ctrl+[ y Ctrl+] |
| Abrir esta Ayuda | ⇧⌘H | F1 |
| Ampliar, reducir | ⌘+ y ⌘- | Ctrl+más y Ctrl+menos |
| Ajustar la imagen, mostrarla al 100 % | ⌘0 y ⌘1 | Ctrl+0 y Ctrl+1 |

Un atajo que no encaja con el momento no hace nada: durante un cálculo solo funciona Cancelar, y las teclas de flecha dejan que un campo de texto o de número use su cursor. Las teclas de corchete se reconocen por su posición en el teclado, así que también funcionan con un teclado alemán (las teclas a la derecha de la letra P). Allí la segunda es la tecla más, que amplía, así que usa → para el frame siguiente; ⌘ü sigue retrocediendo. El menú nombra **⌥⌘←** y **⌥⌘→** para Frame anterior y Frame siguiente porque ⌘[ sería ⌥⌘5 en un teclado alemán, el atajo del paso 5; las teclas de flecha están en el mismo sitio en todos los teclados. La Ayuda está en una letra y en F1 para que sea la misma tecla en un teclado estadounidense y en uno alemán (el habitual ⇧⌘/ sería ⇧⌘ß allí).

## Campos numéricos

Haz clic en un campo y escribe, o usa las flechitas o las teclas de arriba y abajo. Escribe el separador decimal como punto o como coma; el campo lo muestra como lo escribe tu idioma (una coma en alemán, francés, italiano y español). Reducir ruido muestra dos decimales, Enfocar tres.
