# Editores de Praat 7.0.04

Traducción de sys/, foned/ y las ventanas de fon/ sobre ../ventanas, un archivo por cada uno de la fuente (`src/sys`, `src/foned`). Sustituye a la primera versión sin ventanas de Astra; sus comparaciones siguen en `pruebas/`, adaptadas a los editores nuevos.

Estado a 30-12-2026. «Escrito» indica que compila. Solo lo marcado como «comparado» se ha cotejado con Praat.exe.

## Pruebas del menú Technical y de la interrupción

- `pruebas/hilos.py` compara los campos y las casillas de Debug multi-threading al abrir, aceptar y cancelar. El formulario conserva lo escrito al volver a abrirlo incluso tras Cancel. Para comprobar el reparto efectivo desde un guion, usar `../ordenes/pruebas/hilos.py`.
- `pruebas/progreso.py` compara la interrupción con Escape de To Pitch en el diálogo Work in progress y el análisis posterior con noprogress. El editor de sonido inhibe el diálogo al recalcular la vista, como SoundAnalysisArea.cpp. No se midieron tiempos de actualización.
- `pruebas/tecnica.py` compara 0, 2 y 1 objetos y los dos recuentos de menús en sesiones limpias. La orden Report memory use es parcial, sin historial ni contadores de asignaciones de C++.
- `pruebas/intersecciones.py` compara las operaciones gráficas de tres intersecciones FFNet y Eigen desde el botón de la ventana de objetos.

## Hecho

| Parte | Estado |
|---|---|
| sys: DataGui, Editor, EditorM, TextEditor, InfoEditor, ScriptEditor | escrito |
| foned: FunctionEditor, FunctionArea, SoundArea, SoundAnalysisArea, SoundEditor, TextGridArea, TextGridEditor | escrito; medidas comparadas |
| foned: RealTier, PitchTier, AmplitudeTier, DurationTier, IntensityTier, Spectrum, Point, Spectrogram, Pitch, FormantGrid (Area y Editor), Manipulation, Movie | escrito; comparado, incluido Movie con tres fotogramas |
| sys: HyperPage, Manual, NotebookEditor, ButtonEditor, StringsEditor, DemoEditor; foned: RunnerMFC, SoundRecorder | escrito; Manual, NotebookEditor, ButtonEditor, StringsEditor y SoundRecorder, comparados al abrir; HyperPage, por el manual; DemoEditor, comparado en la escena demo (4/4); RunnerMFC, cartel inicial y primera pregunta sin reproducción |

Las comparaciones con Praat.exe están en `CONTINUAR-ASTRA.md`, en la raíz del proyecto. Los informes de las 33 aperturas del 29 de diciembre son `pruebas/aperturas.tsv`, `pruebas/editores_combinados.tsv` y `pruebas/otros_editores.tsv`. `hecho.tsv` corresponde a la primera versión.

## Reproducción en Windows

El ejecutable de este crate instala el altavoz MME de `src/waveout.rs` salvo que exista la variable `NADA_SIN_AUDIO`. Es la rama predeterminada de melder/melder_enums.h para la salida en Windows. No se abre el dispositivo al arrancar. Las pruebas de interfaz fijan esa variable y las pruebas de Rust usan un altavoz simulado.

- Sound selecciona muestras, remuestrea cuando procede, limita los valores al intervalo de 16 bits y añade el silencio final de 0,1 segundos. Play concatena los Sound seleccionados sin solaparlos. Stop playing sound realiza la parada implícita del original.
- LongSound usa la ventana del búfer, rechaza intervalos demasiado grandes y aplica la interpolación lineal de fon/LongSound.cpp para frecuencias no admitidas. El último valor se repite si la interpolación requiere un vecino posterior al intervalo. Se evita así leer fuera del bloque. Con canales silenciados, SoundArea sigue mezclando la parte extraída.
- Se conectaron Play pulses y Hum de Pitch, las dos y Play sine de PitchTier, Play as pulse train y Hum de PointProcess y los dos métodos de Manipulation. La selección múltiple espera a cada sonido. Los guiones en segundo plano permiten interrumpir la espera con Escape. La interfaz usa una tarea de Xt para consultar la posición.
- Los avisos 1, 2 y 3 indican inicio, avance y fin. El cierre libera el dispositivo antes del aviso de fin. Si el controlador rechaza el formato multicanal o mono, se intenta estéreo. Si el controlador no devuelve la cabecera ni después de reiniciar y reintentar, se conserva la memoria del bloque para evitar que lea memoria liberada.

Se conectaron las 18 órdenes PLAY registradas. Las seis últimas incluyen un solo canal, la mezcla por matriz, el desplazamiento de frecuencia, KlattGrid normal y especial y el texto de SpeechSynthesizer. En el editor las pruebas usan un altavoz simulado. En modo de lotes Play text solo sintetiza. La entrada de duración fija y el cambio de mono a estéreo se probaron con un Microfono simulado. Falta implementar el proveedor físico.

Se probaron datos sintéticos, la ruta del intérprete, el cierre simulado, el cambio de sesión durante un aviso, errores y selección múltiple. No se compararon las muestras entregadas por Praat ni se probó el dispositivo físico. Revisar la latencia, los fallos del controlador y el cursor en condiciones reales. Siguen pendientes PortAudio y la grabación física. La edición de preferencias de reproducción, grabación y LongSound durante la sesión se comparó en pruebas/ajustes_audio.py. Seleccionar una salida no implementada devuelve un error.

Con --pref-dir=<carpeta existente> se leen y guardan cinco preferencias de sonido, siete gráficas y las personalizaciones de Buttons.txt. Las tres nuevas claves son Picture.font, Picture.fontSize y Picture.mouseSelectsInnerViewport. --no-pref-files omite esos archivos. Sin carpeta explícita se conserva el comportamiento temporal. Usar sólo una carpeta de pruebas aislada. Ver pruebas/preferencias.py.

## Pendiente

- Inspect ya está conectado. La escena aviso_generado comprueba Set value en Matrix, con y sin error. Revisar los avisos a editores de las órdenes modificadoras que no pasan por modifica_cada ni por un editor. Los subeditores guardan direcciones de campos que pueden quedar invalidadas si cambia la estructura.
- TableEditor, CategoriesEditor y CorpusEditor tienen escenas. Ver los límites y las demás ventanas comprobadas en CONTINUAR-ASTRA.md. SpellingChecker usa un formulario.
- ManPages View se verificó con una colección de un solo manual sintético. La prueba ver_manual.py pulsa View sobre el objeto seleccionado y compara el título, los menús y el dibujo de la primera página en ambos programas. En TextGrid con callback se comparó la apertura y la presencia del menú. Con --pref-dir se comprobó en Rust el guardado y relectura de praat_backToCaller.Data. No ejecutar ese guardado con Praat sin autorización.
- Las cinco órdenes Play movie usan una ventana compartida. En pruebas/peliculas_matriz.py coinciden el título, el tamaño y el último fotograma para Matrix, Spectrogram, Cochleagram y Artword con Speaker. No se han comparado todos los fotogramas intermedios ni la cadencia física de la pantalla. En tests/peliculas.rs se comprueba Artword con Speaker y Sound mediante un altavoz simulado que comunica los tiempos. Sigue pendiente su cotejo con el original. No usar altavoces reales en las pruebas.
- Text reading settings y Text writing settings controlan las preferencias de sesión. En perfiles explícitos se guardan TextEncoding.inputEncoding y TextEncoding.outputEncoding.2. La prueba codificacion.py comprueba la recarga, el cambio por guion, la restauración del estándar de Windows y --no-pref-files. La prueba lectura_texto.py compara veinte lecturas de objetos Strings sintéticos en cada programa.
- Demo ya recibe órdenes y funciones de guion. Se compararon el sondeo, el dibujo y dos esperas sucesivas con clics. demo_interactivo.py prueba teclado simulado y cierre durante la espera. También se comprobó cerrar primero el guion activo o uno ajeno. Se comprobó el reemplazo del guion desde la misma ventana. Las escenas entorno y entorno_pausa comprueban editor, endeditor, editor(), do y do$ con dos sonidos y una pausa. Se comprobó el cierre del editor durante la pausa.
- Picture utiliza los ajustes directos al salir de un guion. pruebas/exportar_png.py verifica el guardado por menú. La exportación PNG por lotes sigue usando otro rasterizador.
- pruebas/exportar_eps.py usa siete perfiles temporales de Rust para comprobar cuatro estrategias de fuentes, los grises de fotocopia e imprenta y la fuente y tamaño que llegan al EPS. pruebas/menus_eps.py compara los tres menús con el Praat original, usando un dibujo propio con texto fonético y una matriz. Los tres archivos coincidieron salvo la fecha. Las pruebas por lotes están en graficos/pruebas.
- En pruebas/ventanas_editores.py, aviso_pareja comprueba con dos inspectores abiertos que Scale times actualiza la rejilla y cierra sólo su subventana de niveles. La subventana de muestras del sonido sigue abierta. La comparación con Praat pasó con una señal sintética de valor cero.

## Sin probar, y no se ejecuta en las pruebas

Salida física de audio, grabación con micrófono, impresión y portapapeles.

## Diferencias conocidas

- Los dibujos de los trozos de guion del manual reciben la fuente y el tamaño de la ventana. La exportación HTML conserva Times de 12 puntos. Los trozos siguen sin permitir efectos externos, mientras que Praat solo los prohíbe en manuales leídos desde archivo.
- Los argumentos del formulario de un cuaderno no llegan a sus trozos: también en Praat.
- Tras la última respuesta de un experimento Praat mira fuera de la lista de pruebas; aquí no.

- `Paginas` no tiene `commandsWithExternalSideEffectsAreAllowed`.

Las escenas busqueda y manual comprueban la búsqueda y la navegación del manual. El informe pruebas/ayudas.tsv registra la primera vista de cada ayuda, incluidas las diferencias y las páginas ausentes. Tras corregir el área inicial y la caché, las cuatro aperturas que diferían ya coinciden. Se comprobaron 120 vistas. Quedan siete páginas ausentes en ambos y tres órdenes exclusivas de macOS.

## Por dónde seguir

Desde `crates/editores`, en Git Bash y con el tope de memoria (`. ../../herramientas/rs.sh`):

```bash
export CARGO_TARGET_DIR=D:/Rust/obra/nada-editores CARGO_BUILD_JOBS=4
cargo build --release --offline
cargo test --release --lib --test editores --test reproduccion --test letra_manual --offline -j 2 -- --test-threads=1
python -B pruebas/ventanas_editores.py manual
```
