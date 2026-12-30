# Voz · Praat 7.0.04

## Estado (28-12-2026)

**Hecho.** espeak entero, traducido con máquina: 31 archivos de C, 396 funciones, en `src/espeak_ng/*.rs`. `src/espeak_ng/apoyo.rs` (biblioteca de C, archivos en memoria, GetVoices) y `src/sintesis.rs` (SpeechSynthesizer_generateSynthesisData, synthCallback) están a mano. Los módulos parciales anteriores (espeak, diccionario, reglas, acento, lista, programa, sonda, clausula, variantes, onda, espectro, tablas_onda) y sus pruebas (sonda, idiomas, onda, tablas_onda) se han quitado; siguen en git.
En ../ordenes: `src/dw/SpeechSynthesizer.rs`, `src/dw/SpeechSynthesizer_and_TextGrid.rs` (con alineación), `TextGrid_anySound_alignInterval` en `src/fon/TextGrid_Sound.rs` y el registro en `src/a_mano/voz.rs`.

**El generador.** `generar/c_a_rust.py` es un analizador de C y escritor de Rust; `generar/espeak.py` dice qué archivos, qué se salta y qué va antes. No editar `src/espeak_ng/*.rs` a mano (salvo apoyo.rs): se cambia el generador y se repite, desde voz:
- `python generar/espeak.py` → «396 funciones; 0 fallos».
- `python generar/espeak.py --huella` hace que cada función apunte su paso; compilar el ejemplo sintesis, `python pruebas/huella.py` lista las funciones pasadas; después repetir sin `--huella` y compilar.

**Fuera por los #if de Praat:** event.cpp, fifo.cpp (sin hilos), MBROLA, SpeechPlayer, pcaudiolib. De compiledict.cpp sólo las dos funciones de traza.

**Comparado con Praat.exe** (`python -B pruebas/sintesis.py GRUPO`; muestras bit a bit, TextGrid y fonemas; casos en `pruebas/sintesis_casos.py`):
- uno 4/4, frases 31/31 (en, es, fr, de, hi), ajustes 29/29, ssml 14/14, raros 90/90, fonemas 16/16, voces 104/104, idiomas 137/137: 425/425 idénticos.
- numeros 137/137 (un texto con números en cada idioma), propias 42/42 (frases en su escritura), etiquetas 22/22. Total 626/626.
- Pruebas antiguas repetidas con el motor nuevo antes de quitar los módulos, sin diferencias: comparar, eventos, salida, serie (en Male1, es Male3), marcas (80, 175, 350, 450), clausulas (175 en, 80 es, 450 fr, 350 de), remuestrear (8000 y 44100).
- Funciones pasadas por los primeros 425 casos: 307 de 396. Las otras 89 están traducidas y NO comprobadas (sobre todo API que Praat no llama y decodificadores de texto). No se ha vuelto a medir con numeros, propias y etiquetas.
- Reloj: 9 de 104 voces cambian con la hora, también en Praat (semilla time(NULL)): Alicia, Demonic, Female2, Female3, Female5, Female_whisper, Sandro, Victor, Whisper. Medido en Rust con un texto y dos semillas. No usarlas como grabación en pruebas de alineación.
- Alineación: `../ordenes/pruebas/guiones/voz_alineada.praat` (en, es, hi, fr, de) sale idéntico entero, 33,7 MB de texto. De 23 casos de error, 22 iguales en lo que hace la orden: `<mark>` hace caer a Praat y sólo se compara con «Crashing bug»; Play text no cuenta como comparada.
- `genera.py`, órdenes nuevas: 6 de 7 iguales. **`To TextGrid (align,trim)` DIFIERE en 2 de 28 casos**: Praat da «There is a conflict between the chosen slope constraint and the relative duration… Slope constraints cannot be met.» y praat-rust acaba sin error. Sin investigar. Guiones en D:/Nada-pruebas/ordenes: d99aaf377aa98e292f3f.praat y df919bdd2a61f401d0d5.praat.

## Falta

1. La diferencia de align,trim de arriba (SpeechSynthesizer_Sound_IntervalTier_align2 y el DTW que usa).
2. ../ordenes no compila ahora por ../audio, que está a medias (otra sesión): faltan ABR/CBR/VBR_new/VBR_old_iteration_loop e init_xrpow_core_init en lame/quantize.rs, y psymodel_init y L3psycho_anal_vbr en lame/psymodel.rs. Lo de voz en ordenes compiló a las 12:16 con el audio de git; después sólo se han quitado de voz los módulos parciales, así que hay que volver a compilar ordenes para confirmarlo.
3. Play text: sintetiza y da sus errores, pero no suena; avisa con un mensaje (falta melder_play).
4. Página del manual «blind source separation» (texto y PNG): sin repetir con la voz ya conectada.
5. Alineación con LongSound: sólo se llega desde el editor, sin traducir. cutPartsMatchingLabel: traducida, ningún guion llega a ella.
6. `<audio src>` en SSML no abre archivos. ipa_to_kirshenbaum está incompleta y sin uso en el original.

## Siguiente orden exacta

Desde crates/ordenes, cuando audio compile, con el tope de memoria puesto (../../tope.py), CARGO_BUILD_JOBS=3 y CARGO_TARGET_DIR=D:/Rust/obra/nada-ordenes:

    cargo build --release --offline
    python -B pruebas/genera.py -v -j 1 "CONVERT_ONE_AND_ONE_AND_ONE_TO_ONE__SpeechSynthesizer_Sound_TextGrid_align2"

Para repetir sólo la voz, desde crates/voz con CARGO_TARGET_DIR=D:/Rust/obra/nada-voz: `cargo build --release --offline --examples` y `python -B pruebas/sintesis.py frases`.

## Datos

- python pruebas/datos.py compara los cuatro bloques y el índice con external/espeak/espeak_praat_FileInMemorySet_add{Dicts,Languages,Phon,Voices}.cpp. Sólo --generar los regenera. 117 + 137 + 5 + 104 archivos. Los 363 ceros finales están fuera del tamaño lógico. generate/espeak/data difiere en el byte 776 (base cero) de Mr serious, en un comentario. Se conserva el C++, comprobado además con ast.
- cargo build --release --offline --example consulta y luego python pruebas/comparar.py. Sólo Info, procesos secuenciales. Se corrigió la sintaxis del guion inicial (opciones de texto y longitud de mid$), sin quitar casos. El residuo del búfer de get_stringAfterPrecursor_u8 explica Totontepe. v1_info informa la codificación de entrada también en salida. Se compara desde Language, sin la cabecera de Daata.
