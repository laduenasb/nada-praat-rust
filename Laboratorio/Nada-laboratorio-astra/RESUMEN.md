# Nāda · laboratorio de voz
Implementación propia en Rust con std y rustfft 6.4.1. Praat solo interviene en el comparador.
Desde esta carpeta, con CARGO_HOME=D:\Rust\cargo, RUSTUP_HOME=D:\Rust\rustup y CARGO_TARGET_DIR apuntando a target local, ejecutar `cargo test --offline -j 2` y `python comparacion.py`.
El perfil de pruebas usa una unidad de código para que el enlazador GNU admita la ruta de Windows.
El comparador genera WAV mono PCM16 de 2 s, pasa cada archivo a ambos motores y limita cada Praat --run a 20 s.
## Métodos y unidades
- Curvas cada 10 ms desde cero. NaN indica ausencia de medida. Los valores no finitos de entrada se sustituyen por cero.
- F0 monofónica por autocorrelación FFT con Hann de duración 4/F0 mínima, corregida por la autocorrelación de Hann, picos parabólicos y camino de coste mínimo con estado sordo ([Boersma 1993](https://fon.hum.uva.nl/archive/1993/1993-ifaproc17-Boersma.pdf)).
- HNR en dB, mediana de 10 log10(r/(1−r)) para la correlación de los picos elegidos, limitada a 100 dB. Praat usa la media de Harmonicity (ac).
- Intensidad en dBFS por potencia ponderada con Kaiser β=20 de duración 6,4/F0 mínima. El informe usa la potencia global sin ponderar, sin calibración física.
- Espectrograma con ventana gaussiana de soporte doble de ventana_ms, FFT, interpolación y ganancia de 6 dB/octava desde 50 Hz. Máximo visible a 255 y suelo a −70 dB. t0 centra la primera columna.
- LTAS por Welch con Hann y 50 % de solapamiento. Potencia integrada por banda en dBFS y frecuencia central en Hz.
- [Formantes](https://praat.org/manual/Sound__To_Formant__burg____.html) por remuestreo sinc hasta dos veces el techo, preénfasis desde 50 Hz, gaussiana de 50 ms, LPC Burg de orden 2N y raíces por Aberth. Ángulo y radio dan Hz y ancho a −3 dB. El informe toma medianas sonoras por posición.
- Pulsos por extremos de igual signo con ajuste parabólico y búsqueda alrededor del período previsto. Se reinician al perder la voz.
- [Jitter](https://praat.org/manual/PointProcess__Get_jitter__rap____.html) sobre períodos y [shimmer](https://praat.org/manual/Voice_3__Shimmer.html) sobre amplitud pico a pico. Local usa diferencias absolutas sucesivas, RAP y APQ3 desvío absoluto de la media de tres, divididos por la media válida. Factores máximos 1,3 y 1,6.
- Sonoro es la fracción de cuadros con F0. Cortes mide la fracción ocupada por pausas internas mayores de 1,25/F0 mínima. Desviación muestral en semitonos. Las perturbaciones también se devuelven como fracciones.
## Resultados frente a la verdad de síntesis
Entre paréntesis figura el error firmado. Frecuencias en Hz. Las cuatro últimas filas se muestran en porcentaje con errores en puntos porcentuales.

| Medida | Verdad | Nāda (error) | Praat (error) |
|---|---:|---:|---:|
| Seno F0 |220,3|220,299988 (−0,000012)|220,300254 (+0,000254)|
| Seno dBFS |−9,030900|−9,031928 (−0,001028)|−9,031928 (−0,001028)|
| Barrido 0,5 s |185|185,00626 (+0,00626)|185,002245 (+0,002245)|
| Barrido 1,5 s |335|335,00378 (+0,00378)|335,00122 (+0,00122)|
| HNR dB |20|20,02494 (+0,02494)|20,14965 (+0,14965)|
| F1 |500|500,043 (+0,043)|499,976 (−0,024)|
| F2 |1500|1500,210 (+0,210)|1500,010 (+0,010)|
| F3 |2500|2500,365 (+0,365)|2500,167 (+0,167)|
| F4 |3500|3500,303 (+0,303)|3500,203 (+0,203)|
| Jitter local |4|4 (0)|4 (0)|
| RAP |2,6667|2,6667 (0)|2,6667 (0)|
| Shimmer local |10|10,0013 (+0,0013)|10,0013 (+0,0013)|
| APQ3 |6,6667|6,6675 (+0,0009)|6,6675 (+0,0009)|

El seno tiene amplitud 0,5. El barrido sube 150 Hz/s. El ruido gaussiano se escala por energía antes de cuantizar. La vocal usa cinco pares de polos a 10 kHz de muestreo y fuente a 100 Hz. El tren alterna 204 y 196 muestras y amplitudes 0,735 y 0,665.
Praat fue más preciso en ambos puntos del barrido y en F1–F4. Nāda obtuvo menor error en F0 estable y HNR. Son casos sintéticos concretos, sin validación clínica.
## Límites
Los avisos de mezcla usan periodicidad, saltos de F0 y parciales incompatibles. Una mezcla armónica puede parecer una sola voz. El vibrato y el ruido pueden producir falsas alarmas. No se separan fuentes.
Con ataques, cambios de timbre o varios máximos por ciclo, los pulsos pueden cambiar de fase y sesgar jitter y shimmer. Los formantes dependen del techo, del orden y del espaciado armónico.
Se admiten hasta 12 formantes y 32 millones de píxeles por solicitud. El espectrograma solo evalúa las columnas pedidas. El remuestreo de formantes usa bloques de 30 s y el seguimiento guarda hasta 10 estados por cuadro.

## Rendimiento observado
Release con 12 hilos disponibles, seno de 60 s, sin E/S. A 48 kHz el informe tardó 0,238 s y todas las funciones juntas 0,451 s. A 96 kHz tardaron 0,351 s y 0,581 s respectivamente.
El total incluye repetir altura, pulsos y formantes además del informe, intensidad, LTAS de 100 Hz y espectrograma de 1200 × 512.
Prueba adicional con una hora de seno a 220 Hz y 8 kHz. El proceso alcanzó 228 MiB de memoria residente, incluidos el WAV en memoria y las muestras f32. A mayor muestreo aumenta sobre todo la memoria del audio de entrada.
