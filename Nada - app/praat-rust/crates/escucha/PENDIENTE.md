# praat-escucha: qué hay, qué falta y en qué se aparta de Praat 7.0.04

Traduce external/whispercpp (whisper.cpp 1.8.3 y ggml 0.9.7, MIT; diarize.cpp, de Anastasia Shchupak), fon/SpeechRecognizer.cpp y las órdenes que lo usan: «To TextGrid (speech activity, Silero)…», «Diarize interval…», «Transcribe interval…», «Create SpeechRecognizer…» y «Transcribe».

Comprobación (con `CARGO_TARGET_DIR=D:\Rust\obra\nada-escucha` y `cargo build --release --example consulta` antes): `python pruebas/comparar.py [silero|hablantes|whisper|cuantos|intervalo|rotos] [--hilos N] [--parte k/n]`. Compara con Praat.exe el texto y los tiempos bit a bit, y en Whisper también cada símbolo con sus tres tiempos, que Praat.exe escribe en stderr. Los audios (voces de Windows y sonidos hechos) y los modelos inventados se generan solos en D:/Nada-pruebas/lead-escucha (se borra sin perder nada).

Último pase (27-12-2026), 209 casos: 165 de 165 idénticos y 34 de 34 errores con el mismo texto; en los otros 10 Praat.exe se cierra y aquí sale un error, con la causa mirada caso por caso.

| parte | idénticos | errores | se cierra Praat |
|---|---|---|---|
| silero | 50 de 50 | 1 de 1 | 0 |
| hablantes | 17 de 17 | 10 de 10 | 1 |
| whisper | 33 de 33 | 0 | 4 |
| cuantos (12 tipos de número) | 22 de 22 | 0 | 2 |
| intervalo | 42 de 42 | 7 de 7 | 3 |
| rotos (modelos estropeados) | 1 de 1 | 16 de 16 | 0 |

## Qué se usa de verdad
external/whispercpp tiene 458 131 líneas: 398 526 son datos de modelos (embedding 265 801, segmentación 58 963, Silero 73 762) y unas 59 600 son código. Sin las ramas que Praat.exe no compila quedan unas 36 900 en los 18 archivos principales. Praat se compila sin repack, OpenMP ni llamafile, y con las versiones genéricas de los productos cuantizados.

## Modelos
- **Incluidos en Praat.exe y aquí** (`datos/`, 33 MB, sacados de la fuente con `extrae_modelos.py`): Silero VAD 6.2.0 (885 098 octetos), segmentación de pyannote (5 896 200) y embedding (26 579 942).
- **Whisper no viene con Praat**: el usuario lo pone en `models/whispercpp/*.bin` de sus preferencias. En este PC no hay ninguno y no se ha bajado. **Falta comparar con un modelo de verdad** (p. ej. ggml-base.bin y uno q5). Lo comparado usa modelos inventados: el mismo formato, pesos al azar (`pruebas/modelos.py`). Eso prueba los cálculos y las decisiones, no que la transcripción sea buena.

## Diferencias a propósito
- Donde Praat.exe se cierra (abort, Melder_assert o un MelderError en un hilo de ggml), aquí sale un error:
  - modelo de Whisper entero en 32 bits: `src0->type == GGML_TYPE_F16` en la primera convolución;
  - (por lectura, sin caso) trozo final de menos de 16 cuadros (0.16 s) con texto: `filter_width < a->ne[2]`;
  - símbolos con el tiempo hacia atrás: `wordTmax >= wordTmin`; sale con un sonido que empieza en 1.5 s;
  - «Transcribe interval…» con hablantes y una frase sin palabras: acceso no válido en Praat, aquí «A sentence without words.»;
  - separar hablantes en un intervalo que no es el primero, con dos o más hablantes: en los tiers nuevos no hay frontera en ese tiempo y Praat usa el intervalo 0. **Es un fallo de Praat**: «Diarize interval…» y «Transcribe interval…» con hablantes solo van bien en el primer intervalo.
- Paso de segmentación tan pequeño que da 0 muestras: Praat no acaba nunca; aquí, «The segmentation step is too small.».
- Con menos de 201 muestras, Praat lee más allá del final del sonido para el espectrograma; aquí son ceros (el sonido es demasiado corto y no se transcribe).
- Un carácter imposible (sustituto suelto) en el texto sale como U+FFFD.
- **Ruta con letras que no son ASCII** (p. ej. `C:\Users\Usuario\…`): Praat.exe pasa UTF-8 a ifstream, que en Windows espera la página de códigos, y da «Cannot create Whisper context… Model file not found?» aunque el modelo esté. Comprobado con una carpeta «prefñ». Aquí se abre bien.
- Modelo sin ningún tensor: Praat.exe lee `n_dims` sin iniciar y lo rechaza; aquí se rechaza siempre.
- Modelo de tipo K con un estado que no es múltiplo de 256: en Praat.exe sale un diálogo de «assert» del runtime de C que para el programa; aquí, un error. Una vez en las pruebas; se quitó el caso para no dejar el diálogo en pantalla.
- Los textos de GGML_ASSERT llevan en Praat delante el archivo y la línea («ggml.cpp:1141: »). Aquí, solo el del tipo de modelo desconocido; los demás solo salen con modelos rotos por dentro.
- Praat deja escritos en stderr los GGML_ASSERT además de lanzarlos; aquí solo se lanzan.
- Las trazas que Praat.exe escribe siempre en stderr al transcribir (se dejaron un TRACE en SpeechRecognizer_recognize) no salen; `TRAZA` guarda lo de cada símbolo para las pruebas.

## Sin traducir
- Lo que solo decide dónde y quién calcula, no el resultado: ggml-alloc, ggml-backend, gguf, el reparto entre hilos de ggml y las GPU. Aquí cada operación se calcula al pedirla.
- `flash_attn` (Praat lo apaga), gramáticas, `initial_prompt` y `tokenize`, `max_len`, tinydiarize, `whisper_full_parallel`, tiempos de depuración: Praat no los usa.
- Tipos IQ*, TQ*, BF16 y MXFP4 de ggml: dan «Pendiente de traducir». Los modelos de whisper.cpp son f16, q5_0, q5_1 y q8_0.
- La tabla para volver de la VAD al tiempo original de whisper.cpp: Praat hace la cuenta por su lado y solo la enseña en las trazas.
- La rama de los primeros modelos «distil» (2 capas) está, pero en Praat ningún nombre de modelo la alcanza: todos piden una cabeza de la capa 3 o más.

## Para conectar en `ordenes`
- `pon_carpeta_de_preferencias (Melder_preferencesFolder)`: sin ella no se encuentran modelos.
- `SpeechRecognizer` no es todavía una clase de `objetos` (Daata con d_modelName y d_languageName). Al copiar o leer de archivo, `SpeechRecognizer::sin_contexto`; al transcribir hace falta `&mut`, porque los números al azar siguen de una vez a otra.
- Si falla una creación o un reconocimiento, dejan de servir todos los SpeechRecognizer que haya, como en Praat.
- `avisos()`: los Melder_warning de la última orden. `HILOS_TRANSCRIBIR` y `HILOS_HABLANTES`: «AI settings…». `VORAZ`: Melder_debug 2002.
- Formularios: el error sin modelos es `NO_MODELS`; en «Transcribe interval…» Praat pone «subfolders» donde en «Create SpeechRecognizer…» pone «subfolder».
- `src/TextGrid.rs` es copia de lo que ya hay en `ordenes` (que depende de este crate).

## Modelos de verdad (27-12-2026)
`python pruebas/comparar.py real [--parte k/4]` con ggml-base.bin y ggml-base-q5_1.bin de huggingface.co/ggerganov/whisper.cpp (SHA-256 comprobado), guardados fuera de git en D:/Nada-modelos/whisper. 24 de 24 casos idénticos a Praat.exe en texto, símbolos y tiempos: 16 con «Transcribe» y 8 con «Transcribe interval» (4 separando hablantes). Lo dicho más arriba sobre probar solo con modelos inventados queda superado para estos dos tipos (f16 y q5_1).
Los audios son voces de Windows, no habla grabada. En sabina1 la voz lee «grabacia superíndice 3 n» porque PowerShell leyó mal la tilde de pruebas/voces.ps1: es cosa del audio y sale igual en los dos.
