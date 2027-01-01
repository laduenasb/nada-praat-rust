# Gráficos de Praat 7.0.04

Traducidos los dibujos de fon, stat, dwtools, dwsys, LPC, gram, artsynth, EEG, FFNet y sensors, y lo de sys/Graphics*.cpp, Picture.cpp y praat_picture.cpp que no necesita ventana. Lo que queda, con motivo, está en «Lo que no se traduce».

Qué está comprobado: la salida de Info, los mensajes de error y, tras cada dibujo, 27 cifras que Praat da por Info (ventana, posición, conversiones a mm y anchos de texto). Los trazos (operaciones gráficas grabadas, en coma flotante de 32 bits) se comparan con `pruebas/trazos.py`. Los píxeles de las imágenes no se han comparado. hecho.tsv lista las funciones con cifras comparadas y traducido.tsv todas, con «sin comparar» en las demás. En ambas, «órdenes» significa que se ha comparado la orden que llama a la función.

## Resultado

- `comparar.py`, 14 partes: 24028 de 24028 cifras iguales.
- `pruebas/dibuja.py`, con el programa de ../ordenes: 363 órdenes, 7205 casos: 7085 iguales, 2 distintos y 118 en que Praat se cierra o pasa de 10 s y no hay con qué comparar. Detalle por orden en pruebas/resultados.tsv.
- Los 2 distintos son de `PowerCepstrum_drawTrendLine` con un margen de quefrencia sin muestras o fuera de los datos: Praat calcula la escala leyendo memoria ajena y nosotros no.
- `FFNet_Eigen_drawIntersection`: el título no lleva puntos suspensivos y por guion solo se comparan errores. Desde el botón, `../editores/pruebas/intersecciones.py` coteja tres dibujos completos con ejes automáticos y manuales.
- Sin casos: `Discriminant_drawOneConfidenceEllipse` y `DTW_drawDistancesAlongPath`, que ningún menú registra. `Electroglottogram_drawStylized` solo la usa el manual: mirada a ojo.
- `Picture::ajustes()` da los ajustes de la ventana de dibujo (letra, tamaño, línea, colores, selección y ejes); `Op::pack` y los campos de `Grid` son públicos, para ../ventanas. `Picture::deFigura` prepara las figuras del manual.

## Las órdenes

Las órdenes GRAPHICS_ de los praat_*.cpp están en ../ordenes: `generar/ordenes.py` escribe src/dibujos_generados.rs contra las firmas de este crate y src/dibujo.rs tiene las que no salen solas. Los nombres y argumentos son los de C++ salvo esto:

- Las órdenes de fórmula reciben `interpreter: &mut Praat`.
- Herencia: `SerieDibujable`, `FiltroDibujable`, `BandaDibujable` y `MultiDibujable` hacen de métodos virtuales. A las órdenes de FunctionSeries, FilterBank y BandFilterSpectrogram hay que darles el objeto con su clase verdadera (`serie_dibujable`, `filtro_dibujable`, `banda_dibujable`; tabla VIRT del generador).
- Argumentos que en C++ pueden ser nulos: `Option` en `TextGrid_Sound_draw` (Sound), `Dissimilarity_Configuration_Weight_draw*` (Weight) y los CouplingGrid de KlattGrid.
- Datos que en C++ van dentro del objeto: `FFNet_drawCostHistory` recibe el Minimizer, `FormantModelerList_drawInMatrixGrid` los `ColoresModeler`; `FFNet_PatternList_drawActivation` pide `&mut FFNet`.
- Sobrecargas de C++: `Table_boxPlots` (vector) y `Table_boxPlots_columna` (una columna); `Formant_drawSpeckles_inside_bis`.
- `PowerCepstrum_drawTrendLine` usa `alg::kCepstrum_trendType` y `alg::kCepstrum_trendFit`.
- `praat_graficos::comun::CLASE_REAL` debe apuntar a `praat_ordenes::comun::clase_real`. Los avisos salen por `praat_numeros::pon_salida_avisos` y la Info por `pon_salida_info`.
- Las órdenes de guardar la imagen (`GRAPHICS_Picture_writeTo…`) devuelven los bytes. Quien las llama escribe el archivo. Leer recibe los bytes.

## Alcance y diferencias

### Dibujos de datos

- Fallos de Praat que se conservan: `Table_verticalErrorBarsPlot` compara números de columna con el número de filas y calcula mal la escala x; `VocalTract_drawSegments` mezcla metros y centímetros y sale diminuto; `Photo_paintCells` no pinta nada en Windows.
- `DataModeler_draw_inside` usa una variable sin valor en Praat (`x2c = x2c`, dwtools/DataModeler.cpp:1574); aquí vale x2. Por eso difieren los trazos de `DataModeler_drawEstimatedTrack` y de `FormantModeler_drawTracks`, `drawEstimatedTracks`.
- `PowerCepstrum_drawTrendLine` con un margen sin muestras: Praat lee `workspace -> y [i]` fuera de los datos (LPC/PowerCepstrum.cpp:383).
- Textos de `RectangleText_*`: `sput` (sys/GraphicsP.h:181) copia el texto y deja sin iniciar el resto del último bloque de 8 bytes; al guardar sale como cifra cualquiera. Aquí, ceros.
- `Graphics_surface` con más filas que columnas lee las columnas vecinas de la matriz completa, como Praat (sys/Graphics_surface.cpp); más allá del final de la matriz, error.
- `Graphics_setWindow` con límites iguales cierra Praat; aquí es un error.

### Motor de dibujo (sys)

kar/longchar.cpp se usa en tabla.rs y kar/ipaSerifRegularPS.cpp en ipa.ps. La salida EPS incluye el prólogo y la recodificación de fuentes de GraphicsPostscript.cpp, y la selección de fuentes y tramos de Graphics_text.cpp. Sigue pendiente comprobar todo el repertorio de caracteres y los enlaces.

Además de los 102 archivos de las dos series de gráficos indicadas debajo, `pruebas/ondas_eps.py` verificó 24 archivos con señales sintéticas y `../editores/pruebas/menus_eps.py` otros tres desde la interfaz. En total se compararon 129 archivos. La comparación admite exclusivamente el cambio de fecha. Las pruebas de señales comprueban el dibujo de ocho casos por variante, sin usar el dispositivo de sonido.

Graphics_record.cpp conserva los índices de SET_STANDARD_COLOUR (126) al guardar una grabación antigua. Al reproducirla, las ventanas y la exportación usan la misma paleta. Una nueva grabación recibe RGB (159). CLEAR_WS (167) borra en blanco el área de la pantalla. HIGHLIGHT (117) y HIGHLIGHT2 (155) aplican la máscara de Windows al rectángulo o marco. UNHIGHLIGHT (134) y UNHIGHLIGHT2 (156) sólo consumen las coordenadas al reproducir. XOR_ON (135) invierte el color solicitado y activa XOR para los píxeles opacos. XOR_OFF (136) desactiva ese modo. PostScript omite esas operaciones de pantalla. BUTTON (148) dibuja un rectángulo en EPS y usa DrawEdge con un bitmap de memoria en Windows. La exportación PNG de BUTTON requiere Windows.

pruebas/colores_antiguos.py coteja veinte archivos EPS, incluidos valores fraccionarios y fuera de la paleta. pruebas/resaltado.py compara los canales RGB a 300 ppp en Windows y omite sólo la fecha en los EPS. Falta evaluar otros temas del sistema, otros tamaños de salida y XOR con texto, transparencias y trazos suavizados. No extrapolar las coincidencias a todos los dibujos.

Picture.cpp Picture_readFromPraatPictureFile reproduce la errata de buffer[16] al validar el último dígito ASCII. Picture_erase omite el refresco de ventana. Picture_writeToPngFile_300 y _600 devuelven bytes. Praat leyó seis muestras de Rust (lectura.py), sin cotejar dibujo.

Graphics_image.cpp _GraphicsScreen_cellArrayOrImage y _GraphicsPostscript_cellArrayOrImage parciales en Grid::paint. Parte photo 360/360 cifras iguales. GDI ignora transparencia en Graphics_image_colour y no rellena celdas de color en la rama de pocos rectángulos. Donde se accede al plano byte ausente (PostScript y rama grande sin interpolar) devolvemos error. Photo.cpp _Photo_cellArrayOrImage devuelve error si faltan muestras en lugar de abortar. Graphics_imageFromFile usa GDI+ y el interpolador de Grid en PNG, con error si no abre el archivo. Graphics_imageFromFile_embedded ignora errores de lectura como Praat. Falta resolver rutas relativas al guion y reproducir DrawImage de GDI+. Graphics_play sin dispositivo solo copia el estado y la grabación. GraphicsScreen.cpp Graphics_create_pngfile usa rasterizador propio. Las comparaciones EPS se detallan debajo.

Graphics_utils.cpp marks y Graphics_text.cpp drawOneCell parciales. Rotación PNG por píxel, falta rasterizado nativo a ángulos arbitrarios. No hay PENDIENTE.md en melder. Graphics_utils.cpp Graphics_marks*Every devuelve error con paso cero o más de 10 000 001 marcas.

Graphics_linesAndAreas.cpp Graphics_fillArc traza solo el contorno como en C++. Graphics_arcArrow usa scaleX para el radio y ambas escalas para las puntas como el original. Para PNG, v_arc y Graphics_roundedRectangle usan segmentos en lugar de AngleArc y RoundRect de GDI.

LPC/Cepstrum.cpp Cepstrum_draw deja el viewport interior al salir sin muestras, como en C++. EEG/ERP.cpp ERP_drawChannel_number conserva la segunda marca incondicional en cero.

Sin impresora ni ventanas. Graphics_setWsViewport aplica el reajuste sin aviso. Las aserciones de ventana y resolución se devuelven como errores.

- Graphics_create_epsfile permite elegir XIPA incluida, XIPA sin incluir o SILDoulosIPA93. `epsfile_con_ajustes` recibe también la estrategia de fuentes y los niveles de gris para fotocopia. Se compararon los archivos completos con Praat 7.0.04 de Windows, admitiendo únicamente distinta fecha de creación de formato ctime. `pruebas/comparar_eps.py` verificó 20 dibujos por variante y actualiza la cobertura. `pruebas/detalles_eps.py` verificó otros 14 por variante, incluidos rotación, texto ajustado, recuadros SILIPA, matrices, interpolación por eje, corte de 39 valores, recorte y recuperación del color. Total de 102 archivos iguales salvo fecha. No se evaluó el renderizado por una impresora, ni imágenes de color, ni la salida PostScript sin encapsular. Se comparó con Praat usando sus ajustes predeterminados.

## Notas de Astra

Graphics_utils.cpp Graphics_marks*Logarithmic devuelve error si el descenso por décadas llega a cero y el original no termina.

sys/praat_picture.cpp en modo batch. GRAPHICS_DrawFunction recibe la evaluación de la fórmula de ordenes como callback (columna, x). GRAPHICS_OneMark* y GRAPHICS_OneLogarithmicMark* dan error de intervalo sin interpolar los límites. No hay preferencias persistentes. GRAPHICS_Picture_settings_report se coteja solo en campos numéricos. Parte picture de comparar.py, 504 dibujos y 13608 cifras de estado, escalas y anchos iguales.

Parte rotulos, 972/972 cifras de Info. Graphics_record.cpp Graphics_writeRecordings y Graphics_readRecordings tratan bloques de texto de 169 y 170 como doubles convertidos a float, con pérdida como en C++. Prueba Rust de pérdida, sin cotejo de fichero. Graphics_text.cpp drawOneCell, charSizes, Graphics_inqTextX/Y y parseTextIntoCellsLinesRuns parciales. Falta cursor fuera del dispositivo de salida, enlaces, modo literal, estilos por palabra, sangría y ajuste por wrapWidth. Graphics_rectangleText_maximalFit y Graphics_rectangleText_wrapAndTruncate dependen de esas métricas. Graphics_colour.cpp Graphics_setColourScale guarda el estado. GDI usa gris incluso con BLUE_TO_RED.

## Lo que no se traduce

- Ventana y ratón: botones, resaltado, xor, marcas de selección, fotogramas de película, menús y preferencias de la ventana Picture, `Movie_play` y `Matrix_playMovie`.
- Impresora, portapapeles, metaarchivo de Windows y `Graphics_create_postscriptjob`/`printer`. PDF y Quartz no existen en la versión de Windows.
- Editores: VowelEditor, OTGrammarEditor, OTMultiEditor, TableEditor, ArtwordEditor, NoulliGrid y CubeGrid (Editor y Area), FormantPathArea y FormantPathEditor, ERPWindow.
- `Graphics_function16` solo la usa el editor de sonidos y se niega a grabarse.
- `GRAPHICS_EACH__PitchModeler_draw` está comentada en Praat. `Table_drawRowFromDistribution` sortea una fila, no dibuja. `WARNING__Eigen_drawEigenvalues_scree` solo da un aviso.
- Muchos nombres del inventario (`v_*`, `ps*`, `_Graphics*`, contornos de Graphics_grey) son piezas internas: su efecto está en output.rs, screen.rs o image.rs con otra forma.

## Repetición

Desde graficos. CARGO_TARGET_DIR se respeta si está puesto; si no, los guiones usan D:/Rust/obra/nada-graficos. Los archivos de prueba van a D:/Nada-pruebas/astra-graficos.

- `python comparar.py PARTE`, con ejes (2400), texto (1920), pantalla (960), polygon (320), matrix (576), sound (576), celdas (288), tiers (448), vector (960), conexion (160), patrones (480), photo (360), picture (13608) y rotulos (972).
- Con ../ordenes compilado, `python pruebas/dibuja.py -n 70 [nombre…]` compara órdenes durante unos 70 s; `--nuevas` sigue con las que faltan, `-f` con las distintas y `-v` da el detalle. Los casos están en pruebas/casos.py. Las respuestas de Praat se guardan por el texto del guion: si cambia un archivo de datos, hay que darle otro nombre.
- `python pruebas/laminas.py CARPETA [nombre…]` dibuja láminas de 16 imágenes para mirarlas.
- `cargo test --release --offline`; `cargo run --release --offline --example muestras` y `python lectura.py` comprueban que Praat lee seis grabaciones de Rust.
- `python inventario.py` rehace hecho.tsv, traducido.tsv y la lista de abajo.

## Inventario automático parcial por función pendiente

- sys/Graphics.cpp — Graphics_prefs, v9_destroy
- sys/Graphics_colour.cpp — Graphics_highlight, Graphics_highlight2, Graphics_xorOff, Graphics_xorOn, _Graphics_setColour, _Graphics_setGrey, highlight, highlight2
- sys/Graphics_grey.cpp — ClosedContour_create, ClosedContour_delete, EdgeContour_create, EdgeContour_delete
- sys/Graphics_image.cpp — _GraphicsPostscript_cellArrayOrImage, _GraphicsScreen_cellArrayOrImage, _GraphicsScreen_imageFromFile, _cellArrayOrImage
- sys/Graphics_linesAndAreas.cpp — Graphics_button, Graphics_function16, psPrepareLine, psRevertLine, v_button, v_circle, v_ellipse, v_fillArea, v_fillCircle, v_fillEllipse, v_fillRectangle, v_fillRoundedRectangle, v_polyline, v_rectangle, v_roundedRectangle
- sys/Graphics_record.cpp — _Graphics_check
- sys/Graphics_text.cpp — Graphics_getLinks, _GraphicsScreen_text_init, charDraw, chooseFont, drawCells, initBuffer, isDiacritic, quartz_getFontName, quartz_getFontRef, textWidth
- sys/GraphicsPostscript.cpp — Eps_postScript_printf, Graphics_create_postscriptjob, Graphics_create_postscriptprinter, Graphics_nextSheetOfPaper, downloadPrologAndSetUp, exitPage, initPage, v9_destroy
- sys/GraphicsScreen.cpp — GraphicsScreen_init, Graphics_beginMovieFrame, Graphics_clearWs, Graphics_create_pdf, Graphics_create_pdffile, Graphics_create_screen, Graphics_create_screenPrinter, Graphics_create_xmdrawingarea, Graphics_endMovieFrame, Graphics_updateWs, v9_destroy, v_clearWs, v_updateWs
- sys/Picture.cpp — Picture_copyToClipboard, Picture_print, Picture_setSelectionChangedCallback, Picture_writeToPdfFile, Picture_writeToWindowsMetafile, appendBytes, copyToMetafile, drawMarkers, drawSelection, gui_drawingarea_cb_expose, gui_drawingarea_cb_mouse, print
- sys/praat_picture.cpp — GRAPHICS_Page_setup, GRAPHICS_PostScript_settings, GRAPHICS_Print, HELP_AboutSpecialSymbols, HELP_AboutTextStyles, HELP_PhoneticSymbols, HELP_PictureWindowHelp, HELP_PraatIntro_picture, HELP_SearchManual_Picture, menu_cb_quit, pictureRecognizer, praat_picture_exit, praat_picture_init, praat_picture_prefs, praat_picture_prefsChanged, praat_picture_resolveMenu, updateFontMenu, updatePenMenu, updateSizeMenu, updateViewportMenu
- fon/praat_Matrix.cpp — gui_drawingarea_cb_expose
- fon/praat_TextGrid_init.cpp — HINT_TextGrid_Pitch_draw, HINT_TextGrid_Sound_draw
- dwtools/praat_David_init.cpp — WARNING__Eigen_drawEigenvalues_scree, praat_Eigen_draw_init, praat_FilterBank_draw_init
- dwtools/VowelEditor.cpp — VowelEditor_drawBackground, VowelEditor_drawF1F2Trajectory, gui_drawingarea_cb_expose, gui_drawingarea_cb_mouse, gui_drawingarea_cb_resize, menu_cb_drawTrajectory
- LPC/FormantPathArea.cpp — FormantPathArea_drawCeilings, v_draw_analysis_formants
- LPC/FormantPathEditor.cpp — v_drawSelectionViewer
- stat/praat_Stat.cpp — QUERY_ONE_FOR_INTEGER__Table_drawRowFromDistribution
- stat/Table.cpp — Table_drawRowFromDistribution
- stat/TableEditor.cpp — gui_drawingarea_cb_expose, gui_drawingarea_cb_mouse, gui_drawingarea_cb_resize, v_draw
- gram/CubeGridArea.cpp — v_drawInside
- gram/CubeGridEditor.cpp — v_drawRealTimeSelectionViewer, v_drawSelectionViewer
- gram/NoulliGridArea.cpp — v_drawInside
- gram/NoulliGridEditor.cpp — v_drawRealTimeSelectionViewer, v_drawSelectionViewer
- gram/OTGrammarEditor.cpp — v_draw
- gram/OTMultiEditor.cpp — v_draw
- artsynth/ArtwordEditor.cpp — gui_drawingarea_cb_expose, gui_drawingarea_cb_mouse
- EEG/ERPWindow.cpp — v_drawSelectionViewer
