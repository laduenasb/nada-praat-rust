# Nāda · Praat en Rust

Abre **Nada - Estudio/Nada-Praat.exe**. También puedes abrir **Nada-Laboratorio.exe**, entrar en Laboratorio y pulsar **Praat en Rust ↗**. El módulo tiene ventana y selector propios. La aplicación original y la biblioteca se conservaron. El instalador anterior no incluye esta edición.

## Una escucha con Lalit

1. Pulsa Elegir archivo y selecciona un WAV corto. Para seguir el análisis con la misma frecuencia de muestreo usa WAV PCM convencional. Un MP4 puede remuestrearse o superar el límite de memoria.
2. Pulsa Analizar. El paso 0 selecciona el paso automático de Praat. La altura mínima controla la longitud de la ventana. La línea representa intensidad en dB relativos a 20 µPa. Sin una cadena calibrada, el nivel no equivale al nivel de presión acústica de la sala.
3. Reproduce el sonido. Arrastra sobre la curva y pulsa Ampliar selección. El cursor de tiempo y la lectura numérica siguen la reproducción. El CSV incluye todos los cuadros de intensidad.
4. En Espectrograma elige la ventana y pulsa Calcular. La frecuencia está en el eje vertical. El color indica dB respecto al máximo del fragmento. Pulsa en el gráfico para desplazarte. Compara la gaussiana con la rectangular manteniendo el mismo tramo.
5. La vista admite hasta 96 MiB de PCM decodificado. El espectrograma usa como máximo diez segundos seleccionados o los primeros cinco visibles. Para el cotejo numérico de archivos grandes usa los ensayos incluidos. Los originales permanecen intactos.

## Medir altura, pulsos, formantes y calidad del sonido

1. Elige un audio y pulsa Analizar. Selecciona un tramo en la curva o deja el visible. El máximo es de 60 s.
2. En la sección Altura, pulsos, formantes y calidad del sonido elige el método y pulsa Medir el tramo.
3. El gráfico muestra altura, formantes o armonicidad, y cada curva se descarga en CSV. La tabla reúne jitter, shimmer, armonicidad, CPPS, formantes y espectro.
4. Llevar pulsos a jitter y Llevar amplitudes a shimmer copian los datos a esas secciones para cambiar los límites.

Jitter, shimmer, armonicidad y CPPS se definieron para una voz sola y sostenida. Con tanpura, tabla o un meend cambian por la música. No son un diagnóstico.

## Medir jitter

El jitter describe cuánto cambia la duración de un ciclo al siguiente. La sección Periodicidad parte de los tiempos de los pulsos. Puede recibirlos de la sección anterior o de Praat.

1. En Praat, obtén un PointProcess, por ejemplo con To PointProcess (periodic, cc), y guárdalo con Save as text file. Elige ese archivo en el módulo. También puedes escribir los tiempos en segundos, con punto decimal, separados por espacios, líneas o punto y coma.
2. Revisa los parámetros. Los valores iniciales son los de Praat: periodos de 0,0001 a 0,02 s y factor máximo 1,3. Los campos de ventana a 0 usan todo el dominio. Si la altura baja de 50 Hz, aumenta el periodo máximo.
3. Pulsa Medir jitter.

| Medida | Unidad de la rutina | En pantalla | Periodos necesarios |
|---|---|---|---|
| Local | fracción del periodo medio | % | 2 |
| Local absoluto | segundos | µs | 2 |
| RAP | fracción del periodo medio | % | 3 |
| PPQ5 | fracción del periodo medio | % | 5 |
| DDP, igual a 3 × RAP | fracción del periodo medio | % | 3 |

«Indefinido» significa que no quedan periodos suficientes tras los filtros, no que el jitter sea cero. Un vibrato, un meend o pulsos mal colocados también elevan el valor, así que no debe leerse como un juicio sobre la voz.

## Procedencia y alcance

Traducción parcial del [código de Praat 7.0.04](https://github.com/praat/praat/tree/8909a1f7e79738ce815e0171ad3685bdfc9f5ef7), de Paul Boersma y David Weenink. La copia de referencia del proyecto se encuentra en Laboratorio/praat-fuente. Se conservan los avisos en el código y la licencia GPL-3.0-or-later en COPYING. Esta es una modificación independiente.

| Fuente de Praat | Traducción |
|---|---|
| fon/Sound_to_Intensity.cpp | src/lib.rs, cálculo de intensidad, ruta activa sin sobremuestreo |
| fon/Sampled.cpp, fon/Sampled.h y melder/melder_ftoi.h | Malla de tiempos e índices de muestra |
| melder/NUMspecfunc.cpp | NUMbessel_i0_f |
| fon/IntensityTier.cpp y fon/RealTier.cpp | Conversión de cuadros a puntos de IntensityTier |
| fon/Sound_and_Spectrogram.cpp | src/spectrogram.rs, Sound_to_Spectrogram_e en sentido de análisis |
| fon/praat_Sound.cpp | Parámetros del espectrograma de la interfaz |
| fon/PointProcess.cpp | src/point_process.rs: índices, ventana, isPeriod, número de periodos, media y desviación típica |
| fon/VoiceAnalysis.cpp | src/point_process.rs: jitter local, local absoluto, RAP, PPQ5 y DDP |
| fon/Function.cpp | Function_unidirectionalAutowindow |
| fon/praat_Tiers.cpp | Valores iniciales de los parámetros de jitter |
| fon/PitchTier_to_PointProcess.cpp | src/pitchtier.rs y src/pulsos.rs: conversión en los dos sentidos |
| fon/AmplitudeTier.cpp | src/shimmer.rs: shimmer local, en dB, APQ3, APQ5, APQ11 y DDA |
| fon/Sound_to_Pitch.cpp y fon/Pitch.cpp | src/pitch.rs: autocorrelación y correlación cruzada, directas y filtradas, y Pitch_pathFinder |
| fon/Sound_to_Pitch2.cpp | src/pitch2.rs: altura por suma de subarmónicos (SHS) y SPINET; aún no están en la ventana |
| fon/Sound_to_Harmonicity.cpp | src/pitch.rs: armonicidad por los dos métodos |
| fon/Sound_to_PointProcess.cpp y fon/Pitch_to_PointProcess.cpp | src/periodic.rs: pulsos por correlación cruzada y por picos, y amplitud por periodo |
| fon/Sound_to_Formant.cpp, fon/Sound.cpp y dwsys/Roots.cpp | src/formant.rs: remuestreo, preénfasis, Burg y raíces |
| fon/Spectrum.cpp | src/spectrum.rs: centro de gravedad y momentos |
| LPC/Sound_to_PowerCepstrogram.cpp, LPC/PowerCepstrogram.cpp, LPC/PowerCepstrum.cpp y dwsys/SlopeSelector.cpp | src/cepstrum.rs: cepstrograma, suavizado, recta de tendencia y CPPS |
| melder/NUMinterpol.cpp, dwsys/NUM2.cpp y fon/Sampled.cpp | src/num.rs: interpolación sinc, máximos de Brent, mallas y cuantiles |

src/voz.rs no es una traducción: encadena esas rutinas para la ventana.

En jitter se conservan dos particularidades del original. El periodo medio descarta un intervalo solo si difiere demasiado de sus dos vecinos, mientras que el jitter descarta un grupo en cuanto falla una de sus razones. Además, un periodo mínimo igual al máximo desactiva todos los filtros. Praat acumula en coma flotante de 80 bits en x86-64; aquí se usa una suma compensada con dos f64. La lectura de archivos PointProcess es propia, no una traducción del lector general de Praat: admite un solo objeto en formato de texto, largo o corto.

### Pendiente

- Formantes por otros métodos: Willems, robusto y los demás de LPC, y su seguimiento.
- Manipulation y PSOLA: cambiar altura o duración de una grabación.
- TextGrid y las demás capas de anotación.
- Síntesis de Klatt, estadística, redes y gramáticas.
- Intérprete de scripts, lista de objetos con sus órdenes y editores. Los objetos ya se leen y escriben: véase «Objetos y archivos».
- La cuenta completa está en `cobertura/RESUMEN.md`.
- CPPS con el ajuste Robust slow tal como lo devuelve Praat. Véase abajo.

### Objetos y archivos

`crates/melder` traduce los números, los errores y la lectura y escritura de texto y binario. `crates/objetos` traduce las clases de datos. `genera.py` las obtiene de los `*_def.h` y `*_enums.h` de Praat y se detiene si encuentra algo que no conoce; los métodos que Praat escribe a mano están en `src/manual.rs`. No edites `clases.rs`, `enums.rs` ni `muestras.rs`. Lo que falta está en `crates/objetos/PENDIENTE.md`. Todavía no se usa en la ventana.

| Comparación con Praat 7.0.04 | Resultado |
|---|---|
| 6011 números en 7 formas de escritura | idénticos |
| 31 archivos de prueba de Praat legibles | lo que escribe Rust es idéntico para Praat en texto y texto corto; en binario, 18, y los otros 13 (ExperimentMFC) pierden decimales igual en ambos |
| De ellos, reproducidos byte a byte salvo finales de línea | 10 |
| 24 archivos que Praat no puede leer | mismo mensaje de error |
| Un objeto de muestra por clase, 160 clases, 3 semillas, 3 formatos | 157 se comportan igual; en las otras 3 Praat se cierra y no hay con qué comparar |
| TextGrid en 9 codificaciones y finales de línea, con gzip | iguales |

La comparación usa `objectsAreIdentical` de Praat, porque sus scripts no pueden guardar archivos sin quitar una protección que aquí no se toca. Por eso, salvo en esos 10 archivos, no se ha comparado byte a byte lo que escribiría Praat. Las muestras son datos inventados, con valores normales; no prueban todas las versiones antiguas de cada formato.

Diferencias a propósito: donde Praat se sale de la memoria (clase Tier, índice de restricciones dañado), Rust lee bien o da un error.

### CPPS y el ajuste Robust slow

Praat busca la mediana de todas las pendientes con una selección aleatoria. En real01, con seis semillas, su CPPS varió entre 11,38 y 11,50 dB. Aquí se usa la mediana completa, sin azar, que da 10,80 dB. Sin suavizar, Praat da 23,10 dB si procesa todos los cuadros seguidos, pero la media de medirlos de uno en uno es 22,44195 dB, frente a 22,44199 dB del port. La explicación más probable es que Praat reutiliza el espacio de trabajo de un cuadro en el siguiente; se deduce del código y de estas cifras, y no se ha confirmado con sus autores. Los otros tres ajustes sí coinciden. Para comparar con Praat usa Robust.

La interfaz en WebView2 fue escrita con Opus 5.6 y adaptada para este módulo. La FFT se ejecuta con rustfft. Se usan acumuladores f64, operaciones fusionadas para reproducir los tiempos del ejecutable de Windows y canales separados. No hay equivalencia bit a bit garantizada. El motor original de altura, Sa y formantes de Nāda no cambia. Este módulo no llama a Praat.exe durante el uso normal.

## Comprobación reproducible

Desde esta carpeta con el entorno Rust del proyecto y CARGO_TARGET_DIR en D:/Rust/obra/nada-praat, ejecuta cargo test --release --offline --lib y cargo build --release --offline --bin nada-praat --example contraste --example jitter. Para la comparación instala localmente los requisitos de las pruebas si faltan. Los guiones usan el Praat.exe de la raíz, Python y FFmpeg. Ejecuta python pruebas/contraste.py, python pruebas/espectro.py y python pruebas/jitter.py. El último no necesita FFmpeg ni grabaciones: genera trenes de pulsos regulares, irregulares, con silencios, repetidos y en los umbrales exactos, y entrega los mismos archivos a Praat y a Rust. Exige que coincidan los indefinidos y el número de periodos, y una diferencia relativa máxima de 10⁻¹² en el resto, con un margen absoluto de 10⁻¹⁶ s para la desviación típica. pruebas/jitter.cjs comprueba la sección en la ventana. Los ensayos de interfaz usan el controlador WebView2 de la aplicación y una biblioteca temporal.

| Comparación con Praat 7.0.04 | Resultado observado |
|---|---|
| Intensidad en silencio, seno, estéreo en contrafase, componente continua, Lalit y Bibhas | 2275 cuadros. Tiempos iguales. Máxima diferencia de 4,27 × 10⁻¹⁴ dB redondeada hacia arriba |
| Espectrograma de Lalit mono y Bibhas estéreo con seis ventanas | 192581 celdas. Máxima diferencia absoluta en potencia de 1,11 × 10⁻¹⁵ aproximadamente |
| Jitter y estadísticas de periodos de PointProcess | 312 casos sobre 24 trenes de pulsos. Coincidencia de valores e indefinidos en las ocho salidas. Diferencia absoluta máxima observada de 0. Véase pruebas/resultados-jitter.txt. |

| Altura con cuatro métodos, 19 audios | 111244 cuadros sonoros. Los mismos cuadros sordos. Máxima diferencia de 0,00004 Hz |
| Formantes de Burg | 31336 cuadros con el mismo número de formantes. Máxima diferencia de 0,07 Hz en frecuencia y 0,21 Hz en anchura, en habla con silencio digital |
| Armonicidad por los dos métodos | 39110 cuadros. Máxima diferencia de 4 × 10⁻¹⁰ dB |
| Pulsos detectados en el audio | 30471 pulsos, los mismos. Máxima diferencia de 2 × 10⁻¹³ s |
| Jitter, shimmer y momentos del espectro desde el audio | Máxima diferencia relativa de 5 × 10⁻¹² |
| CPPS con Robust, mínimos cuadrados y Siegel | Máxima diferencia relativa de 3 × 10⁻⁵, en habla con silencio digital |
| Shimmer, PitchTier y pulsos a partir de archivos | Todos los casos coinciden dentro de la tolerancia de pruebas/shimmer.py, pitchtier.py y pulsos.py |

Las filas de altura a CPPS salen de pruebas/todo.py sobre 12 fragmentos de grabaciones, 4 sonidos sintéticos y 3 de habla; véase pruebas/resultados-todo.txt. Esos 19 audios están en Laboratorio/Nada-praat-rust/audios. Sin argumentos usa cuatro audios del banco sintético. En silencio digital solo queda ruido de redondeo y ahí se concentran las diferencias: al poner ruido de ±3 unidades en los tres audios de habla, los formantes se igualan hasta 5 × 10⁻⁸ Hz y el CPPS hasta 10⁻¹². pruebas/voz.cjs comprueba la sección en la ventana.

Los ensayos de intensidad y espectrograma usan PCM idéntico para los dos motores. Toman ocho segundos para intensidad y 0,2 s para espectrograma desde el segundo 45 de las dos grabaciones. Los resultados de cada caso están en pruebas/resultados.txt y pruebas/resultados-espectro.txt. Es una comparación de rutinas, sin inferencias sobre exactitud musical ni velocidad.
