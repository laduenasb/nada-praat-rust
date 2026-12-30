# Pendiente de `ventanas`

## Estado a 28-12-2026

Compila (0 errores, como dependencia de ../editores y con los demás crates de git 8b57d56). Las 27 pruebas pasaron antes de los últimos cambios y no se han repetido. La comparación con Praat, al final de este archivo, también es de antes.

Cambios sin probar: pausas y permiso (`Pausas`, `pide_permiso`, `Ventana::ejecuta_de_ventana`), `abre_cuaderno` con `pon_abre_cuaderno`, y las órdenes de ayuda, cuaderno, botones y «Read from file...» que `conector.rs::propia` pasa a ../editores. Lo que más abajo dice que falta en el intérprete para detener y reanudar, y para preguntar el permiso, ya está hecho.

Falta: probar pausas y permiso con ventanas reales en el escritorio oculto (cancelando el permiso) y usar `Picture::ajustes()` en `praat_picture_ajusta`.

Siguiente orden, desde `crates/ventanas` y con las variables y el tope de memoria de ../editores/PENDIENTE.md, pero `CARGO_TARGET_DIR=D:/Rust/obra/nada-ventanas`:

```bash
cargo --config D:/Rust/obra/otros-git/otros.toml test --offline -- --test-threads=1
```

Traducido de Praat 7.0.04, solo las ramas de Windows (motif y GDI). Comparado con Praat.exe (la sección «Comparación» dice qué y con qué resultado).
`hecho.tsv` está medido con la cobertura del compilador: «comprobado» es que alguna prueba pasa por la función, no que se haya comprobado cada caso suyo.

## Sin probar a propósito
- **Portapapeles**: cortar, copiar y pegar de `motifEmulator.rs` y `GuiText.rs`; `Picture_copyToClipboard`.
- **Impresora**: todo `Printer.rs` y `Picture_print`. También el metarchivo de Windows (`copyToMetafile`), porque pide un DC de la impresora por omisión.
- **Cuadros modales**: `GuiFileSelect.rs` (abrir, guardar, elegir carpeta), `GuiTrust_get` y `GuiDialog_run`, y `MessageBox` de verdad (en las pruebas se sustituye).
- **Bucle principal** (`GuiNextEvent`, `GuiMainLoop`) y `src/bin/praat.rs`, que abre las ventanas a la vista: compila, no se ha ejecutado.

## Falta, por archivo
### praat.cpp
- Línea de órdenes (`praat_init`: --run, --open, --send…, `tryToSwitchToRunningPraat`), `cb_userMessage`/`sendpraat`. `cb_userMessage` se fía de lo que manda otro programa: al traducirlo hay que mantener el permiso de Praat.
- Preferencias y carpetas (`praat_setupPreferences…`), plugins (`readPlugins`), lectura de Buttons.txt. `praat_run` recibe la función que la ejecute; `praat_botones()` da el texto que se guardaría. Nada escribe en las preferencias del usuario.
- `cb_Editor_publication` (un editor que publica un objeto nuevo): basta con añadirlo a la lista del programa y llamar a `praat_updateSelection`.
- `helpProc`: el manual es de los editores; se enchufa con `pon_ayuda`.
- `praat_library`, sin ventanas.
### praat_objectMenus.cpp
- `Inspect` (DataEditor), `New Praat script`, `Open Praat script…`, los cuadernos, `Edit buttons…` (ButtonEditor) y el manual: abren editores que no son de este crate. Hoy contesta praat-ordenes que están pendientes.
### praatM.h (praat_formularios.rs)
De los 31 formularios que cambian sus valores al enseñarse:
- Hechos 10: Rename, Copy, Font size, Select inner viewport, Select outer viewport, Line width, Arrow size, Speckle size, Axes y Save manual to HTML folder.
- Contestan con un error de pendiente 2, que necesitan la lista de modelos del crate `escucha`: `CREATE_ONE__SpeechRecognizer_create`, `MODIFY_TextGrid_Sound_transcribeInterval`.
- Salen con su valor de fábrica y no con el actual 18: `MODIFY_EACH__OTGrammar_setDecisionStrategy`, `MODIFY_EACH__OTGrammar_setLeak`, `MODIFY_EACH__OTMulti_setDecisionStrategy`, `MODIFY_EACH__OTMulti_setLeak`,
  `MODIFY_EEG_editExternalElectrodeNames`, `PRAAT_ManPages_saveToHtmlFolder`, `PREFS__PowerCepstrum_CPPcompatibilitySettings`, `GRAPHICS_PostScript_settings`, `WINDOW_Art_viewAndEdit`, `WINDOW_SpeechSynthesizer_viewAndEdit`, `WINDOW_SpellingChecker_viewAndEdit`,
  `SETTINGS__CjkFontStyleSettings`, `SETTINGS__LongSoundSettings`, `SETTINGS__SoundPlayingSettings`, `SETTINGS__SoundRecordingSettings`, `SETTINGS__TextReadingSettings`, `SETTINGS__TextWritingSettings`, `SETTINGS__debug`.
### praat_picture.cpp
- El dibujo se guarda y se deshace en praat-graficos; esta ventana lo copia entero después de cada orden, no mientras se dibuja.
- La preferencia de enseñar la ventana al arrancar: se pasa a `praat_init`.
### Picture.cpp, Printer.cpp
- `Graphics_create_postscriptprinter`: con una impresora PostScript C++ manda PostScript por omisión; aquí siempre GDI.
### Graphics_*.cpp
- `cellArray` en color (sin hacer también en C++), `Graphics_imageFromFile_embedded` (faltan los píxeles de Photo) y la rama de `polyline` sin GDI+, que C++ no usa.
### Ui.cpp, UiPause.cpp
- `UiForm_info` (solo con Praat como biblioteca) y las tablas `structUiForm::v_…` que no se usan.
- `UiPause` está completo, pero el intérprete no sabe detenerse: ver abajo.
### Gui_messages.cpp
- La ventana Info es un editor de texto (InfoEditor): `Conector::new` recibe a dónde va el texto.
- `Gui_injectMessageProcs` conecta las ventanas de progreso y monitor con melder. Se prueba el cierre por Escape en `../editores/pruebas/progreso.py` y `../editores/pruebas/monitor.py`. El intérprete respeta `noprogress`. Ya emiten progreso Sound → Pitch, Spectrogram y Formant, LPC ↔ LineSpectralFrequencies, LPC → Formant, Hillenbrand, filtros y espectrogramas por bandas, reducción de ruido, DTW, ICA, mezclas gaussianas, fase, modulación, SPINET, pulsos y LTAS. Ver los criterios de interrupción y supresión en `../ordenes/tests/progreso*.rs`.
- El monitor de síntesis articulatoria representa cada 100 muestras el área y los extremos acumulados de 78 tubos en cuatro paneles. Se probaron los datos y el ciclo de interrupción y reanudación, sin cotejar los píxeles ni la cadencia. En GNE se comprueban los avisos de Hilbert y la cancelación de Rust. Praat.exe se cerró en esta prueba de cancelación de GNE. No repetirla contra el original.
- Quedan avisos y monitores en MDS, Minimizers, OTGrammar y OTMulti. No suponer que la presencia de un botón o de una orden en la tabla de cobertura garantiza que esté conectado todo su progreso.

## Lo que hace falta de otros crates
### ordenes
1. `generar/registro.py` no mira los `#if`: las opciones de «Sound playing settings» y «Sound recording settings» son las de Linux, y rechaza `MME` y `MME via PortAudio`, que son las de Windows.
2. `DO_Quit` y `menu_cb_quit` terminan el proceso; las ventanas no los llaman.
### interprete
1. Detener y reanudar (`isHalted`, `isInSecondPass`, `resumeFromTop`) para el rasgo `Pausable`. Sin eso `beginPause` y `pauseScript` no abren ventana aunque `UiPause.rs` esté hecho.
2. Una segunda pregunta de permiso: `Melder_checkTrust` da un error y no puede preguntar. Los textos y el cuadro son `gui_trust`. `askForTrust` ya abre el suyo.
3. `runScript` con formulario (UiForm del guion en una ventana).
### graficos
Campos de `Picture` de lectura (letra, tamaño, trazo, colores, ejes, selección): hoy se leen del informe de «Picture settings report». `Op::pack` y los campos de `image::Grid` públicos evitarían rehacer el empaquetado de `anade_grabacion`.
## Rarezas de Praat que se conservan
- Tres formularios no aceptan sus propios valores: «Sound & Pitch: Change speaker» (`1.1 (male->female)`), «SVD: Get effective degrees of freedom» (0.0 en un positivo) y «Network: Get activities» (0 en un natural).
- El botón de una acción sustituida se queda en la ventana, tapado. El cuadro de confianza no destruye su ventana. Si falla `EndPage`, la ventana de objetos queda apagada. La segunda impresión de un guion falla.
- «Font size…» enseña el tamaño actual sin decimales.

## Desviaciones
- La lista de objetos se pone al día comparando, al acabar cada orden, y no en cada `praat_new` o `praat_removeObject`.
- Los editores de un objeto borrado se cierran cuando el dato ya no está en la lista, y no antes; el dato sigue vivo mientras alguien lo tenga.
- Un widget destruido no libera su memoria. Destruirlo dos veces no hace nada.
- Los búferes de 300 caracteres de los enlaces y de `&` no se desbordan; con un enlace más largo C++ no termina, aquí se corta. Igual la tabla de menús llena.
- `XtVaGetValues` son lecturas de campos. `theMessageFund` no existe. Un error en las funciones de cerrar, marcar o elegir de una lista se enseña en vez de escapar.
- Las órdenes hechas mientras otra está en marcha tienen su propio estado del lenguaje, con la misma lista de objetos.
- Un formulario sin campos no tiene Apply (C++ mira un campo que no existe). `praat_removeAction` sin acción da error y no un puntero nulo.
- `GuiText` deshacer y rehacer no hacen nada, como en Windows.

## Comparación con Praat.exe
Con el `Praat.exe` de la raíz del proyecto (97 893 744 bytes, el que usa FMA; el de `Laboratorio/Herramientas` es otra compilación), en un escritorio oculto y con sus preferencias en `D:/Nada-pruebas/lead-ventanas`. Se leen las dos ventanas igual y se comparan: `python pruebas/comparar.py`, `comparar_tipos.py [-v] [--solo=37,38]`, `comparar_dibujo.py`.
1. Menús de «Praat Objects» y «Praat Picture» (textos, orden, atajos, marcas, apagados): 386 líneas iguales.
2. Posición, tamaño, clase y texto de los controles: 436 de 439 formularios de los menús fijos y 1027 de 1027 de los botones y menús dinámicos.
3. Botones dinámicos y sus submenús: iguales con las selecciones de ejemplo y con 46 objetos de otros tipos, uno a uno (1218 apartados; 14 salieron distintos en la pasada larga por llegar tarde una ventana, y los 14 salen iguales al repetirlos con `--solo`).
4. De los tres formularios que no admiten sus valores, «Network: Get activities» da el mismo aviso. Los botones de los otros dos están ocultos en Praat y no se llega a ellos desde la ventana: siguen comparados solo con la fuente.
5. Dibujo: 8 escenas de 8 iguales píxel a píxel.

Distintos, 3: «Buttons...» y «Create Sound from VowelEditor...» abren un editor que no está en este crate; «Debug...» enseña la ruta de Tracing.txt, que depende de la carpeta de preferencias.
Sin comparar: lo de «Sin probar a propósito», los formularios de guardar y abrir archivos, y los de las órdenes que no están en el menú con esos objetos.
