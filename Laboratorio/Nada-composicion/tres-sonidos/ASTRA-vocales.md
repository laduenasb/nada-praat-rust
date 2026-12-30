**Mi recomendación para Nāda es separar tres controles independientes**: articulación (vocales y consonantes), esfuerzo glotal y resonancias del tracto vocal. La altura debe influir en los tres, pero sin determinar completamente ninguno.

He revisado `solista.js`, `fisica.js` e `interprete.js` en modo solo lectura.

## 1. Vocales y frecuencia de articulación

**Publicado.** Estos son los valores de referencia para tenor del [manual de Csound](https://csound.com/manual/misc/formants/). Son parámetros de síntesis clásica occidental, no medias poblacionales hindustani.

Cada celda indica **frecuencia/ancho de banda**, en Hz.

| Vocal | F1 | F2 | F3 | F4 |
|---|---:|---:|---:|---:|
| a | 650/80 | 1080/90 | 2650/120 | 2900/130 |
| ə* | 500/85 | 1370/110 | 2500/150 | 3200/180 |
| e | 400/70 | 1700/80 | 2600/100 | 3200/120 |
| i | 290/40 | 1870/90 | 2800/100 | 3250/120 |
| o | 400/70 | 800/80 | 2600/100 | 2800/130 |
| u | 350/40 | 600/60 | 2700/100 | 2900/120 |

\* Estimación propia para una vocal central intermedia entre ə y ʌ.

[Bor, *The Raga Guide*](https://musc102.blogs.wesleyan.edu/files/2020/02/Raga_guide_Joep_bor_ed.pdf#page=5) documenta tanto ākār como bol ālāp durante el vistār. [Clayton (2007)](https://oro.open.ac.uk/9205/2/Clayton_2007_AsianMusic_REV3.pdf#page=10) documenta alternancia con sargam y tāns. No encontré porcentajes representativos ni intervalos silábicos medidos para baṛā khayāl.

**Estimación inicial para Nāda:**

| Contexto | Tiempo en ākār | Cambio silábico durante bol |
|---|---:|---:|
| Vistār lento | 60–85 % | 0,6–2,5 s |
| Bandish/mukhṛā | 10–35 % | 0,25–0,9 s |
| Tān rápida | 65–95 % | 0,12–0,35 s |

Mantendría una vocal durante varias notas, incluso frases enteras. Generaría secuencias silábicas recurrentes para el mukhṛā. El porcentaje debe variar por cantante.

## 2. Transiciones y consonantes

**Publicado.** [Uneson, síntesis de canto sueco](https://www.uneson.se/music/burcas/pdf/uneson_burcas_print.pdf#page=17), describe nasales de aproximadamente 100 ms, reducidas a 45–50 ms en canto rápido, y oclusivas de 110–130 ms. La [fonética acústica de Oxford](https://www.phon.ox.ac.uk/jcoleman/AcousticPhonetics3.pdf) documenta las antirresonancias nasales.

**Estimación para articulación insinuada**, deliberadamente más breve que una pronunciación completa.

| Gesto | ms | Tratamiento espectral |
|---|---:|---|
| m | 70–150 | Polo 250 Hz, antirresonancia 900 Hz |
| n | 50–110 | Polo 270 Hz, antirresonancia 1700 Hz |
| ɾ | 15–30 | Caída de 6–12 dB, cierre breve |
| d dental | 35–65 | Cierre y soplo débil de 2–5 kHz |
| l | 40–90 | F1≈350, F2≈1250, F3≈2700 Hz |

Para vocal→vocal probaría **80–180 ms**, reducidos a 35–75 ms en pasajes rápidos. No encontré mediciones hindustani específicas. Anticiparía el cambio un 40 % de su duración, interpolando log-frecuencias mediante \(s(t)=3t^2-2t^3\).

En nasales conservaría la periodicidad, atenuando 12–20 dB la rama oral mediante fundido cruzado.

## 3. Agudos y formante del cantante

**Publicado.** [UNSW](https://www.phys.unsw.edu.au/jw/soprane.html) documenta ajuste R1≈f₀ en tenores agudos y otras estrategias de ajuste armónico. Con la tabla anterior, f₀ supera F1 primero en /i/ (290 Hz), después /u/ (350 Hz) y /e,o/ (400 Hz).

[Sengupta (1990)](https://doi.org/10.1016/S0892-1997(05)80137-7) estudió ocho cantantes clásicos del norte de India. Encontró una banda resonante cuyo centro y anchura aumentaban con f₀, según esta [revisión de ITC Sangeet Research Academy](https://research.edgehill.ac.uk/files/37856347/singing_power_ratio.pdf#page=4).

**Conclusión:** hay evidencia de concentración energética alta, pero imponer universalmente el agrupamiento operístico F3–F5 sería injustificado.

**Estimación:** usar un máximo suavizado entre F1 y \(1,05f_0\), con ajuste parcial por cantante. Mantener F3–F5 inicialmente próximos a los actuales y parametrizar su agrupamiento.

## 4. Esfuerzo y fuente glotal

**Publicado.** [Sundberg](https://human-voice.gr/downloads/Sundberg_Johan-Research_on_the_singing_voice_in_retrospect.pdf#page=5) recoge aumentos de 15–20 dB cerca de 3 kHz por 10 dB de SPL. Equivale a **+0,5–1 dB/dB de brillo relativo** en esas condiciones. Rd suele recorrer 0,3–2,7, de tenso a relajado ([estudio LF](https://www.frontiersin.org/journals/communication/articles/10.3389/fcomm.2022.1026222/full)).

**Estimación**, con esfuerzo suavizado \(E\in[0,1]\):

- \(Rd=1,65-0,95E\).
- Alternativamente, apertura del pulso actual \(OQ=0,72-0,22E\).
- Objetivo inicial de brillo relativo +0,6 dB/dB.

Rd y OQ no son equivalentes. `solista.js:53` ya modula el pasabajos con presión, e `interprete.js` añade 2 dB/octava. Evitaría contabilizar dos veces el brillo.

## 5. Implementación DSP

**Recomendación propia:** cascada oral de resonadores complejos, rama nasal paralela. Para cada sección:

\[
r=e^{-\pi B/f_s},\quad \theta=2\pi F/f_s
\]
\[
c=r\cos\theta,\quad s=r\sin\theta
\]
\[
u'=cu-sv+x,\qquad v'=su+cv
\]
\[
y=v'\frac{1-2c+r^2}{s}
\]

Usar ambos estados anteriores simultáneamente. La normalización da ganancia DC unitaria. Interpolar \(c,s\) y ganancia cada 32 muestras. La matriz es contractiva incluso durante interpolación lineal, porque \(\sqrt{c^2+s^2}<1\). Sin trigonometría por muestra ni reinicios de estado.

En `fisica.js:21–22`, \(b(x-x_2)\) introduce ceros en DC y Nyquist. Las ramas paralelas pueden cancelarse por fase, y el directo 0,05 rellena valles. Además, `solista.js:50` ya diferencia el flujo glotal. Recalibraría nivel y pendiente al cambiar de arquitectura.

## 6. Tres falsaciones imprescindibles

| Riesgo | Cómo refutarlo |
|---|---|
| Armónicos coincidentes de tanpura, armonio o sarangi sobreviven a la resta | Inyectar voz sintética conocida sobre acompañamiento real y medir el error recuperado. |
| F₀ alta deja formantes entre armónicos, creando desplazamientos aparentes | Barrer f₀ con tracto fijo y comprobar cuánto movimiento inventa el estimador. |
| Meend, vibrato y gamak dispersan energía hacia el fondo que restas | Comparar FFT convencional con demodulación por fase integrada de f₀ y ventanas de 4–8 ciclos. |

Restaría **potencias lineales**, conservando la incertidumbre antes de convertir a dB. Compararía por cantante, vocal, f₀ y nivel, reservando cantantes completos para validación. Así los 111 vídeos servirán para contrastar las estimaciones sin confundir diferencias de grabación con fisiología vocal.