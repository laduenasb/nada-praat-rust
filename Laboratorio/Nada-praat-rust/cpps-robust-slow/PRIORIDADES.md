# Nāda — prioridades para leer el canto

## Recomendaciones por utilidad (opinión)

Sin una salida de Nāda para auditar, propongo este orden de implementación o revisión.

1. **Seguir la voz respecto al Sa.** Permitir fijar la tónica y mostrar cents continuos, con octava visible. Contrastar la F0 con los armónicos del espectrograma. Marcar tramos ambiguos cuando compiten voz, tanpura y acompañamiento. Una coincidencia con Praat en una mezcla no identifica al cantante.
2. **Conservar el gesto.** Superponer contornos crudos y filtrados con escucha en bucle y marcas temporales. Revisar meend, andolan, ataques y cortes antes de suavizar. Permitir corregir octavas sin borrar el original.
3. **Leer la dinámica.** Sincronizar intensidad y periodicidad con la frase. Usar HNR y pulsos para investigar dudas en voz aislada. Reservar formantes para vocales sostenidas.
4. **Qué descartaría.** Cuantizar cada cuadro al svara más próximo, rellenar silencios automáticamente o puntuar la técnica vocal de una mezcla con jitter, shimmer o CPPS globales.

## Hechos medidos y documentados

- En real01.wav, Praat 7.0.04 dio primer centro/paso en ms de 20/10 para AC, 15/3,333… para CC y 35/15 para AC filtrada. Usar x1 + i·dx desde i=0. La [AC filtrada](https://praat.org/manual/pitch_analysis_by_filtered_autocorrelation.html) aplica un filtro gaussiano, ventana Hann de tres períodos máximos y paso de un cuarto de ventana. La [CC cruda](https://praat.org/manual/pitch_analysis_by_raw_cross-correlation.html) usa un período. La [CC filtrada](https://praat.org/manual/pitch_analysis_by_filtered_cross-correlation.html) comparte ajustes con AC filtrada.
- En [picos sinc70/700](https://praat.org/manual/vector_peak_interpolation.html), Brent refina el máximo con hasta 70/700 vecinos por lado. El máximo discreto puede desplazar el pico. Cada consulta tiene su propia interpolación.
- [Intensidad](https://praat.org/manual/Sound__To_Intensity___.html) con [resta de media local](https://praat.org/manual/Intro_6_2__Configuring_the_intensity_contour.html) antes del cálculo de energía, Kaiser-20 efectiva de 3,2/75 s, paso 0,8/75 s y [referencia de 20 µPa](https://praat.org/manual/Intensity.html).
- [Burg](https://praat.org/manual/Sound__To_Formant__burg____.html) con techo solicitado de 5000 Hz remuestrea a 10 kHz. Preénfasis desde 50 Hz, ventana aproximadamente gaussiana de 25 ms efectivos y 50 ms físicos, paso de 6,25 ms.
- [Espectro rápido](https://praat.org/manual/Sound__To_Spectrum___.html) añade ceros hasta una potencia de dos. Los cuatro momentos solicitados usan potencia 2.
- Con [CPPS Robust slow](https://praat.org/manual/PowerCepstrogram__Get_CPPS___.html), real01.wav varió entre ejecuciones. Con [semilla](https://praat.org/manual/_random_initializeWithSeedUnsafelyButPredictably_.html) 35 se repitió 11,496714 dB.
