# Nāda y Praat más allá de la altura

**Mi recomendación es construir un analizador de timbre vocal en Rust y un sintetizador de voz con parámetros temporales en JS.** La mayor oportunidad está en conseguir que la voz cambie de vocal, color y forma de emitir el sonido dentro de cada frase.

He revisado los archivos solicitados, incluidas las rondas 16–19, el manual oficial, el repositorio y publicaciones de sus autores. No he modificado archivos, descargado música ni guardado notas persistentes.

## 1. Arquitectura de Praat

**Hechos.** El [repositorio de Praat](https://github.com/praat/praat) distribuye sus responsabilidades así.

| Capa | Responsabilidad |
|---|---|
| `melder` | Memoria, texto, archivos, errores y utilidades fundamentales. |
| `sys` | Objetos, colecciones, gráficos, interfaz, órdenes y scripts. |
| `dwsys` | Álgebra, métodos numéricos, Fourier y optimización. |
| `stat` | Tablas, distribuciones y regresiones. |
| `fon` | Señales, funciones temporales, análisis acústico y síntesis. |
| `foned` | Editores y áreas gráficas sincronizadas. |
| `LPC` | Predicción lineal, formantes, cepstrum y modelos espectrales. |
| `artsynth` | Simulación articulatoria del tracto vocal. |
| `dwtools` | Métodos especializados, incluidos KlattGrid y sus editores. |

Un sonido produce objetos independientes como `Intensity`, `Formant` o `PointProcess`. Las órdenes disponibles dependen de los objetos seleccionados. Los editores permiten relacionarlos temporalmente y los scripts automatizan operaciones. [Boersma, 2001](https://www.researchgate.net/publication/208032992_PRAAT_a_system_for_doing_phonetics_by_computer) · [Manual de órdenes](https://praat.org/manual/Dynamic_menu.html).

**Inferencia.** Esta separación favorece experimentos reproducibles y permite sustituir un análisis conservando los demás.

**Propuesta.** Nāda debería incorporar `PerfilVocal`, con curvas temporales de intensidad, inclinación espectral, formantes, periodicidad y confianza, independientes del medidor de melodía.

## 2. Cinco ideas prioritarias

Los costes son estimaciones de desarrollo. Los umbrales son criterios experimentales propuestos, todavía sin validar.

### 1. Medir el color espectral descontando el acompañamiento

**Fallo.** `solista.js:53–54` determina el brillo mediante presión y un filtro sencillo. `sinte.js:35–39,57–60` mezcla tanpura, tabla y sarangi. La ronda 19 demostró que el acompañante engaña al medidor.

**Método.** [Ltas](https://praat.org/manual/Ltas.html) y [balance espectral alfa](https://unedvoicelab.com/acoustics/).

\[
L(f)=10\log_{10}\langle|X_t(f)|^2\rangle,\quad
\alpha=10\log_{10}\frac{E_{1–5\,kHz}}{E_{0–1\,kHz}}
\]

**Cambio.** Estimar el fondo durante pausas próximas, restar potencia por frecuencia, excluir ataques de tabla y conservar armónicos atribuibles a la voz. Medir también pendiente en dB/octava, por registro e intensidad.

**Refutación.** Al añadir acompañamiento conocido a voces aisladas, descartar el método si el error mediano de α supera 2 dB.

**Coste:** 3–5 días.

### 2. Sustituir la vocal fija por formantes móviles

**Fallo.** `solista.js:15` mantiene cinco resonancias fijas en 690, 1120, 2520, 3080 y 3700 Hz. `fisica.js:20–22` ya dispone de resonadores aprovechables.

**Método.** [Burg](https://praat.org/manual/Sound__To_Formant__burg____.html) estima un modelo LPC tras remuestreo y preénfasis.

\[
H(z)=\frac{G}{1+\sum a_kz^{-k}},\qquad F_i=\frac{f_s\arg(z_i)}{2\pi}
\]

[Las raíces permiten recuperar los formantes](https://praat.org/manual/LPC__To_Formant.html).

**Cambio.** Medir F1–F3 en vocales sostenidas fiables, agrupar configuraciones y animar frecuencias y anchos de banda mediante curvas interpoladas, siguiendo [Weenink, 2009](https://www.fon.hum.uva.nl/david/ba_shs/doc/is2009_klattgrid.pdf).

**Refutación.** Exigir errores medianos inferiores a 80/150 Hz en F1/F2 con vocales conocidas mezcladas. Abstenerse en registros demasiado agudos.

**Coste:** 6–10 días.

### 3. Calibrar soplo y periodicidad con HNR y CPPS

**Fallo.** `solista.js:49–50` fija la apertura glotal en 0,62 y añade ruido mediante constantes.

**Método.** [Boersma, 1993](https://www.fon.hum.uva.nl/archive/1993/1993-ifaproc17-Boersma.pdf) y [CPPS](https://praat.org/manual/PowerCepstrogram__Get_CPPS___.html).

\[
HNR=10\log_{10}\frac r{1-r},\quad
CPPS=\langle C_s(q_p)-T_s(q_p)\rangle
\]

\(r\) es la autocorrelación normalizada corregida por ventana. CPPS mide cuánto sobresale el pico cepstral suavizado sobre su tendencia.

**Cambio.** Regular aspiración y apertura por fase de la nota. Rechazar segmentos donde domine la tanpura.

**Contraejemplo calculado.** Con potencia periódica vocal 1 y ruido 0,1, añadir otra potencia periódica coherente en período de 1 eleva el HNR de 10 a 13,01 dB sin cambiar la voz.

**Refutación.** Error mediano superior a 2 dB en mezclas controladas.

**Coste:** 4–6 días.

### 4. Separar jitter y shimmer verdaderos

**Fallo.** `solista.js:24–26,35,49–50` aplica deriva lenta y una variable `jit` que modifica amplitud, no período.

**Método.** [Pulsos por correlación](https://praat.org/manual/Sound___Pitch__To_PointProcess__cc_.html), [jitter](https://praat.org/manual/Voice_2__Jitter.html) y [shimmer](https://praat.org/manual/Voice_3__Shimmer.html).

\[
J=\frac{\langle|\Delta T|\rangle}{\bar T},\qquad S=\frac{\langle|\Delta A|\rangle}{\bar A}
\]

**Comprobación propia.** Simulé 100.000 ganancias del mecanismo actual. Su shimmer aislado resulta 3,33 %, antes de filtros y ruido.

**Cambio.** Introducir perturbaciones independientes de período y amplitud, calibradas exclusivamente sobre vocales estables.

**Refutación.** Recuperar perturbaciones conocidas con error inferior a 0,2 puntos porcentuales de jitter y 1 de shimmer.

**Coste:** 3–5 días.

### 5. Sincronizar intensidad, articulación y entrada

**Fallo.** `solista.js:35–37` suaviza la presión; `sinte.js:51` controla el ataque. La ronda 19 mide entradas de 1,37–1,47 semitonos frente a 2,62 reales.

**Método.** [Intensity](https://praat.org/manual/Sound__To_Intensity___.html) emplea una ventana Kaiser de duración efectiva \(3,2/f_{\min}\).

\[
I(t)=10\log_{10}[(w*x^2)(t)/p_0^2]
\]

**Cambio.** Aprender conjuntamente ataque, brillo y apertura, conservando los deslizamientos escritos.

**Refutación.** Exigir entradas audibles superiores a 2,2 semitonos sin empeorar pausas ni saturación.

**Coste:** 2–4 días.

## 3. Qué evitaría imitar

- [Manipulation y PSOLA](https://praat.org/manual/Manipulation.html) reutilizan fragmentos del sonido original. Resultan inconvenientes para composición independiente y mezclas polifónicas.
- [Pitch smoothing y Kill octave jumps](https://github.com/praat/praat/blob/master/fon/Pitch.cpp) pueden borrar oscilaciones o corregir saltos legítimos. La [estilización](https://praat.org/manual/PitchTier__Stylize___.html) puede eliminar adornos esenciales.
- Evitaría reproducir `artsynth` completo, la interfaz generalista y los umbrales clínicos de voz hablada.

**Decisión final.** Empezaría por las dos primeras ideas. Validaría con mezclas controladas, intérpretes reservados y escucha humana ciega. Implementación matemática propia, sin código, ejecutables ni dependencias de Praat.