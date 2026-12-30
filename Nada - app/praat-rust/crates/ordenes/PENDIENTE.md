# praat-ordenes: qué hay, qué falta y en qué se aparta de Praat 7.0.04

## Codificación de texto, 30 de diciembre de 2026

Las preferencias de texto antes devolvían éxito sin cambiar el estado. La lectura común de Melder distingue siete modos, con UTF-8 y reserva Windows Latin-1 de forma predeterminada en Windows. Se conserva la validación de UTF-8 de Rust, más estricta con algunas secuencias mal formadas. Cambiar la preferencia no sustituye la detección de UTF-16 por marca de bytes.

Los guardados de objetos de texto, Strings, tablas, OTGrammar y TextGrid cronológico que consultan la preferencia distinguen UTF-8, UTF-16 y las dos alternativas de ASCII o ISO Latin-1 con reserva UTF-16. Se probaron en memoria el cambio de ajuste, los bytes para Strings y objetos y la independencia de los formatos binarios y de matriz. No se guardó ningún objeto con el Praat original ni se verificaron los bytes de todas las órdenes SAVE.

## Avisos al inspector, 29 de diciembre de 2026

El generador envuelve las modificaciones del primer objeto en `Ctx::modifica_primero`. La consulta o conversión débil también notifica al salir con error. Las órdenes que recorren la selección llaman a `modifica_cada` y paran en el primer error. El aviso se entrega después de soltar los préstamos de Rust para que el editor pueda volver a leer el objeto. En el aprendizaje con historial se reproduce el aviso adicional de `praatM.h` si falla.

En el fichero generado hay 71 modificaciones de varios objetos, cinco consultas débiles y ocho conversiones débiles cubiertas por este cambio. Algunas rutas tienen una implementación manual que prevalece al registrar las órdenes. No sumar esas cifras al recuento de órdenes comparadas. También se revisaron las implementaciones manuales de EEG, DTW, redes, gramáticas, archivos en memoria y TextGrid con Sound o LongSound.

`tests/avisos_manuales.rs` pasó 14 casos con objetos sintéticos. Comprueba datos visibles al recibir el aviso, cambios parciales y selección múltiple. No se ha probado cada combinación de objeto y ventana.

Comprobación: `cargo build --release --offline` y `python pruebas/genera.py [regex]` comparan cada orden traducida con Praat.exe (argumentos corrientes y extremos, objetos sintéticos) y escriben `pruebas/resultados.tsv` y `hecho.tsv`.
Un pase completo: `python pruebas/genera.py -n 60 --parte k/3 --desde n` (k de 1 a 3, a la vez; al acabar dice por dónde seguir) y, tras cada tanda, `python pruebas/genera.py --junta`.
Los guiones oficiales: `PRAAT_SCRIPT=…/praat-rust.exe python ../interprete/pruebas/comparar.py`.
`python generar/registro.py` hace `src/registro.txt` y `python generar/ordenes.py` hace `src/ordenes_generadas.rs` y `src/dibujos_generados.rs` a partir de las fuentes de Praat; las que no se pueden generar quedan en `generar/faltan.tsv` con el motivo.
Otras comprobaciones:
- `pruebas/guardar.py`: praat-rust guarda y Praat lee lo guardado. `--guion CARPETA [desde]` hace el guion para que Praat guarde los mismos archivos (pide --FULL-TRUST: lo decide y lo corre quien coordina) y `--bytes CARPETA` los compara byte a byte. `NO_VUELVE` son las clases que ni Praat puede volver a leer iguales, con archivo y línea.
- `sin_comparacion.tsv`: cada orden que no está en `hecho.tsv` porque no se puede comparar, con la causa (b: Praat se cierra o usa memoria ajena; c: ventana o sonido; d: espera a otro crate; e: falta el pase de los bytes).
- `pruebas/guardar_dibujo.py`: guardar la imagen (EPS, PNG de 300 y 600, praat picture) y el manual en HTML; sin --FULL-TRUST se rechaza y no queda archivo. Praat lee nuestro praat picture. Escribe `hecho_guardar_dibujo.tsv`.
- Reconocimiento de voz con modelos de verdad (ggml-base y ggml-base-q5_1, fuera de git): 2 guiones con crear, consultar, «Transcribe» y «Transcribe interval» con hablantes, 162 líneas iguales a las de Praat. En `genera.py` se usa un modelo inventado.
- `pruebas/robusto.py`: ajuste «Robust slow» con la semilla fija, cuadro a cuadro: 7405 de 7410 líneas iguales (las otras 5, en ../algoritmos/PENDIENTE.md).
- `pruebas/trozos_manual.py`: los 341 guiones de las páginas del manual, con Praat y con esto.
- `../graficos/pruebas/dibuja.py`: estado de la ventana tras cada orden de dibujo; escribe `hecho_dibujo.tsv`. Los trazos los compara `../graficos/pruebas/trazos.py` con `PRAAT_PRAPIC=archivo`, que hace que praat-rust.exe guarde la grabación al acabar. `PRAAT_PNG` guarda la imagen.
`CARGO_EXTRA` y `ALGORITMOS` sirven para compilar contra una copia de ../algoritmos mientras se trabaja en ella.

## Diferencias deliberadas
- **Protección**: escribir, borrar o ejecutar programas desde un guion se rechaza salvo que quien llama diga que es de confianza, también en algunos caminos que Praat deja pasar.
- **Memoria sin iniciar o fuera de los datos**: donde Praat la lee, aquí hay un error, ceros o el resultado natural. No se comparan esos casos (`EVITA` en `pruebas/objetos.py`): canales que no existen en «Get standard deviation» y «To PointProcess (zeroes)», puntos de FormantTier con menos formantes que el máximo, «Formant: To Matrix» con 0 o -1.
- **Casos en que Praat se cierra** (`Crashing bug` o final sin mensaje): se cuentan aparte en la última columna de `resultados.tsv`, nunca como iguales.
- **Memoria enorme**: aquí se comprueba el tamaño antes de reservar; Praat reserva y a veces se cierra (tono puro o complejo con 1e6 canales).
- «To Harmonicity (gne)» con más de 100 bandas: Praat escribe fuera de una tabla; aquí, error.
- Los resultados que en Praat dependen del número de procesadores (hilos con el coprocesador a 53 bits) se reproducen para el número de procesadores de esta máquina.
- «To Formant (keep all/willems)» escribe avisos desde varios hilos, en orden cambiante: se compara todo menos ese texto.
- **Dibujo**: las órdenes usan la Picture de ../graficos. En `hecho.tsv`, las que solo tienen comparado el estado de la ventana llevan la nota «trazos sin comparar» y no cuentan como comparadas del todo.
- **Ayuda** (HELP): por lotes Praat escribe «Don’t know how to find help on “X”.» y sigue; aquí igual. «Search Praat manual...» cierra Praat por lotes (Ui.cpp:1872); aquí, el aviso.
- Órdenes que dependen del reloj («Praat test» de velocidad, fecha en Info): no se comparan o se tapa la fecha.
- `src/etiquetas.rs`: el corpus de CGN con una frase antes de la oración cierra Praat; aquí, error. «Create Corpus» con un sonido sin extensión, un hablante desconocido en «Extract speaker education regions» y «Extract Sound» de un Corpus corriente también lo cierran; aquí, error.

### Órdenes y casos apartados (nunca cuentan como iguales)
En `pruebas/objetos.py`: `APARTE` son órdenes enteras, `APARTE_CASOS` son casos sueltos y `APARTE_SI` los que solo leen memoria sin iniciar con ciertos argumentos. Se ejecutan y salen en la última columna de `resultados.tsv`. Cada uno se miró en la fuente y se repitió con Praat. En `casos.txt`, `@SINT` son MP3 sintéticos hechos al vuelo y `@AQUI` la carpeta de trabajo.
- **FFNet: Learn slow** (dos órdenes): `SteepestDescentMinimizer` empieza con `dpp = raw_VEC`. Con inercia 0 se compara; con otra, no.
- **Sound: To Pitch (SPINET)** y **To SPINET**: `aex` y `ain` son `raw_VEC` y se acumulan con `+=`. En 8 ejecuciones salen 4 resultados distintos.
- **TableOfReal: To GaussianMixture**: con matriz diagonal e iteraciones, 8 ejecuciones y 8 resultados. Los demás casos se comparan.
- **Cepstrumc: To Matrix**: lee `c[0]`, que está fuera del vector. 8 ejecuciones, 8 resultados (valores del orden de 1e-231). Aquí, 0.
- **FFNet: Apply to input / output** con la fila 1000: lee `thy z[1000]`, fuera de la matriz.
- **Confusion: Insert row / column** en la posición 1: `Confusion_getFractionCorrect` vuelve sin escribir `frac`.
- **Formant: Formula (frequencies)** con «0.0, 0.0, 1000, 5»: deja `numberOfFormants = 999` en marcos que tienen 5.
- **OTGrammar: List obligatory rankings** con rankings fijos contradictorios: Praat no acaba (más de 100 s); aquí se detecta. Se compara con una gramática sin rankings fijos propios.
- **Read Sound with adjacent annotation files (Kiel)**: Praat se cierra si las dos primeras etiquetas no empiezan en la misma muestra (TextGrid_files.cpp:1115). Se compara un caso en que sí.
- **Label & Sound: To TextGrid**: Praat se cierra si el Label tiene alguna grada (TextGrid.cpp:574). Se compara el vacío.
- **FormantTier: Add point** deja 10 formantes reservados y dice tener menos: guardar o copiar ese objeto cierra Praat (praat_Tiers.cpp:562).
- «LPC (robust)» y el techo de formantes con 1e6 (Praat agota la memoria), «Change gender» con 1e6, «EEG: Set channel name» 1000 (escribe fuera): Praat se cierra; aquí, error.
- «To HMM» con más símbolos que estados, splines I con nudos -1, «Tabulate all correct rankings» de OTGrammar: leen o escriben fuera de los datos o en memoria vieja.

### Órdenes que Praat no pone en ningún menú
Tienen función en la fuente, pero no se pueden llamar ni comparar: DataModeler_setDataPointValues, Covariances_to_CovarianceList, Discriminant_getNumberOfEigenvalues, Matrix_scale, FormantGrid_formula_bandwidths, Manipulation_removeDuration, Manipulation_removeOriginalSound.


## Falta
- **LongSound** (42 órdenes, 32 de guardar): espera a ../audio. **Síntesis de espeak** (7 órdenes): espera a ../voz. **Guardar MP3**: falta el codificador external/lame.
- **Guardar**: 37 órdenes de guardar están comprobadas solo en un sentido (Praat lee bien lo que guarda Rust). A otras 14 (causa «e» de `sin_comparacion.tsv`) solo se las puede comprobar por los bytes, con `pruebas/guardar.py --bytes`; ese pase con Praat no se ha hecho.
- **Dibujo**: Windows metafile, portapapeles, imprimir, los ajustes de PostScript y Page setup. PDF no tiene menú en Windows. Las 40 figuras PICTURE del manual están en `src/figuras.rs`: miradas a ojo junto a las de docs/manual (hechas en otra máquina, con otra letra y otras flechas) y con el mismo tamaño; sin comparar trazo a trazo ni píxel a píxel.
- **Archivos**: LongSound (../audio); «Read from file» con un guion o un cuaderno da un objeto que solo sirve para abrir su editor (por lotes, Praat se cierra; aquí, error). En los xlsx mal formados, el mensaje no lleva la línea y la columna de expat.
- **Info** de CrossCorrelationTables, SpeechSynthesizer, LongSound y SpeechRecognizer (`SIN_INFO` en `src/a_mano/sistema.rs`).
- Sin casos de prueba: las que solo enseñan una ayuda (HINT) y las de LongSound.
- **Velocidad**: sumas, medias y desviaciones de sonidos larguísimos tardan de 5 a 15 veces más que en Praat, porque ../numeros hace cada suma de 80 bits por separado («Info» con 80 millones de muestras: 4,9 s frente a 0,3 s). `../interprete/src/x87.rs` ya las hace seguidas en el coprocesador; faltaría usarlo en numeros.
- Los números que se escriben como expresión en un campo se leen con `atof` (`numero`), no con la calculadora.
- Sonido, editores, ventanas y demostraciones: fuera del alcance.

## Notas para otros módulos
- **Biblioteca de C++ de Praat.exe**: está hecho con clang 21 y libc++, no con GCC. `std::sort` no es estable y el sitio de las filas empatadas sale de su algoritmo, que está en `../interprete/src/std_sort.rs` (`pruebas/empates.praat`: 120 ordenaciones con empates, hasta 1060 filas, iguales a Praat). Sirve para `sort_numberAware_STRVEC` y `sortRows_MAT` de **numeros** (src/sort.rs) y para `Table_sortRows_a` de **algoritmos** (dwtools/Table_extensions.rs), que ahora conservan el orden. `Collection::sort` es otro montículo (`Collection_sort` en `src/comun.rs`).
- **FMA**: `.cargo/config.toml` de este crate activa `target-feature=+fma`; sin eso `mul_add` llama a una función y los filtros van de 3 a 5 veces más lentos (fon/resamplingDepth: 15,6 s frente a 4,4 s). Solo vale al compilar desde esta carpeta; el programa final necesitará lo mismo.
- **numeros**: `gsl_cdf_fdist_Qinv` está en `../interprete/src/gsl_fdistinv.rs` y podría pasar allí. La aritmética de 80 bits emulada de `src/largo.rs` es unas 20 veces más lenta que el coprocesador (MDS con 1000 repeticiones: 74 s frente a 12 s; DBN: 0,30 s frente a 0,014 s).
- **ventanas**: `runNotebook` lee el archivo, las inclusiones y los parámetros; la ventana es `Anfitrion::abre_cuaderno` (en ../interprete), que por lotes da error.
  - Una orden elegida en una ventana se ejecuta con `Ventana::ejecuta_de_ventana(p, accion, funcion, titulo, args)`: por el nombre de su función (hay títulos repetidos con funciones distintas) y sin intérprete, así que guardar no pide permiso. `Conector::ejecuta` no debe crear ya un intérprete. Los guiones siguen pidiéndolo (`tests/ventana.rs`).
- **objetos**: ver `copia` y `clase_real` en `src/comun.rs`: Data_copy conserva el nombre y Thing_messageName usa la clase de verdad.
- **interprete**: `pon_carpeta` cambia también la carpeta del proceso, como Melder_setCurrentFolder.
