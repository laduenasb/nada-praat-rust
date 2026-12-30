# Pendiente en praat-interprete

Los diálogos de archivo y carpeta se conectaron a GuiFileSelect. Sin interfaz devuelven una cadena vacía como al cancelar. Las pruebas de tests/seleccion.rs usan un anfitrión simulado. Queda comparar los diálogos nativos con Praat.

## Necesita ventanas
- `form` sin argumentos: Praat abre el formulario; aquí, como `praat --run`, da «Found 0 arguments but expected more.» (Interpreter_createForm y Interpreter_getArgumentsFromDialog, sin traducir).
- `beginPause` … `endPause`, `pauseScript` y `pause`: hechos aquí (`src/pausa.rs`), conectados en `ventanas/src/sys/conector.rs` mediante `Anfitrion::pausas()`. Praat no espera en un bucle de eventos: detiene todos los niveles (`haltAll`), el guion se deshace, y al pulsar un botón se repite la línea detenida de cada nivel (`resumeFromTop`).
  - La ventana implementa `VentanaDePausa` (`empieza`, `campo`, `fin`, `pauseScript`) y guarda el `Pausa` que recibe. `fin` y `pauseScript` enseñan el formulario, llaman a `Pausa::haltAll` y vuelven enseguida.
  - Al pulsar: `Pausa::addVariables` y `Praat::resumeFromTop(&pausa)`, con el `Praat` ya libre. Al cerrar sin botón de cancelar: `Interpreter_stop`.
  - Sin ventana (`PorLotes`), igual que Praat por lotes: el formulario no se ve, `endPause` detiene el guion y este acaba sin error; comparado en `pruebas/casos.txt`. La reanudación se ha probado con una ventana de mentira (`tests/pausas.rs`: guiones anidados, bucles, procedimientos y errores tras la pausa), no contra Praat.exe con ventana.
- Demo ya usa Anfitrion y la ventana de editores para las 14 funciones y el prefijo de dibujo. La consola carece de superficie de dibujo interactiva.
- Se implementaron `editor … endeditor` y `editor()` con dueño y destino dinámico por intérprete. Queda comparar con Praat la ejecución de guiones anidados y el cierre del editor, cubiertos con anfitrión simulado.
- Revisar `askForTrust` (el anfitrión decide; el de consola da error).
- `runScriptWithForm` cuando el guion tiene formulario (sin él se ejecuta), y la ventana de `runNotebook`: el archivo, las inclusiones y los parámetros se leen aquí; lo demás es `Anfitrion::abre_cuaderno`. Con un cuaderno válido, Praat por lotes se cierra (HyperPage.cpp:997); solo se comparan sus errores.

## Necesita otras partes de Praat
- Las órdenes de menú y de objetos: el intérprete las pide al anfitrión (`Anfitrion::praat_doAction` y `praat_doMenuCommand`). El de consola solo conoce Read from file, Remove, Rename, Copy, Formula y Create simple Matrix (estas dos, para probar fórmulas sobre objetos).
- Read from file en consola: lo que lee praat-objetos. Faltan los reconocedores de WAV, FLAC, tablas sin cabecera, etc.
- Atributos y celdas de clases que praat-objetos no tiene.

## Sin traducir por no hacer falta
- Formula_print (volcado para depurar), `asynchronous` (se acepta y se ejecuta en primer plano), las formas de UiForm, praat_executeCommandFromStandardInput (en el original no funciona en Windows).
- `unicode$` con valores fuera de Unicode (error «Pendiente»); Praat deja un carácter no válido.

## Traducido pero sin comparar con Praat.exe
Exige --FULL-TRUST, que no se usa en las pruebas: `writeFile`, `appendFile`, `deleteFile`, `createFolder`, `moveAndOrRenameFile`, `tryToWriteFile` y `tryToAppendFile` con confianza, `runSystem`, `runSubprocess`. Sin confianza, el rechazo sí está comparado. Escribir y anexar tienen pruebas propias en `src/anfitrion.rs`.

## Diferencias queridas
1. `unix`, `system`, `filedelete`, `fileappend`, `fappendinfo` y `x$ > archivo`, `x$ >> archivo` exigen confianza. Praat 7.0.04 las ejecuta sin pedirla.
2. Donde Praat se cierra aquí hay un error normal: tamaños negativos en `to#`, `randomUniform#` y parecidas; `self (…)` sin objeto y con argumento no numérico; `incompleteBeta` fuera de rango.
3. `setWorkingDirectory` con `..`, con rutas cortas (USUAR~1) o con una carpeta que no existe cierra Praat por un Melder_assert; aquí las dos primeras funcionan y la última da error.
4. `v# *= w#` y `v# /= w#` conservan la comprobación al revés de Praat (falla con tamaños iguales); con tamaños distintos Praat se saldría del vector, aquí es también error.
5. `inner` de vectores de distinto tamaño: Praat lee memoria ajena; aquí se usa el tamaño menor.
6. `a [1]` sin nada detrás: Praat evalúa restos de memoria; aquí, «Missing expression after variable a[1].».
7. Praat descarta los trozos de un mensaje de error que pasan de 2000 caracteres; aquí el mensaje sale entero (pruebas/infinito.praat).
8. La carpeta actual es un campo del intérprete, no la del proceso.
9. La confianza de un guion se recuerda mientras está en marcha, no durante toda la sesión: es más estricto.
10. Permisos (gui_trust): si no se confía en el guion se pregunta a `Anfitrion::pide_permiso`; sin ventana se niega. Una orden de ventana va sin intérprete (`Praat::sin_interprete`) y, como en Praat, no pregunta; la fórmula que lleve dentro, sí. Un `runScript` escrito en una de esas fórmulas no hereda confianza.

## Repaso contra el original
- Tabla de instrucciones: los 508 símbolos existen y los 384 casos de ejecución de Formula.cpp tienen su brazo.
- Interpreter_resume y praat_executeCommand: están todas las órdenes que reconocen, salvo lo dicho arriba.
- Con FMA, comprobado cifra a cifra con Praat.exe: `mod`, `x` e `y` de cada celda, e interpolación de Vector y Matrix.
- Sin prueba contra Praat.exe: `askForTrust ()`, las pausas con ventana y las llamadas bien hechas a funciones con ventana.
