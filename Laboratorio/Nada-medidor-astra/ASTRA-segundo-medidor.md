# Nāda · Revisión adversaria de `segunda.rs`

**Dictamen.** Conservaría el segundo medidor. Es una adaptación razonable de Hermes, computacionalmente autónoma y prometedora. Sin embargo, todavía no consideraría demostrada su superioridad frente a Praat ni interpretaría la coincidencia entre ambos medidores de Nāda como una confirmación independiente.

He revisado el código actual, que **ya incorpora los umbrales de 50 cents y 0,03**.

## 1. Fidelidad a Hermes

**Hechos documentados.** Hermes propone sumar espectros de amplitud desplazados sobre un eje logarítmico, con pesos decrecientes. Su formulación es:

\[
H(f)=\sum_{n=1}^{15}0{,}84^{n-1}P(nf)
\]

Fuentes primarias: [Hermes, JASA 1988, pp. 257–264](https://doi.org/10.1121/1.396427), [texto del autor](https://www.researchgate.net/publication/19813760_Measurement_of_pitch_by_subharmonic_summation) y [descripción técnica de 1986, pp. 23–30](https://alexandria.tue.nl/tijdschrift/IPO%2021.pdf#page=23).

| Elemento | Hermes | Nāda |
|---|---|---|
| Subarmónicos y pesos | 15, 0,84 | Fiel |
| Entorno de picos | ±19,53 Hz | Fiel, ±5 bins |
| Resolución por octava | 48 | 96 |
| Interpolación | Spline cúbico | Lineal |
| Suavizado espectral | Hann tras seleccionar picos | Omitido |
| Ventana temporal | 40 ms | 32, 48 y 64 ms |
| Techo espectral | 1250 Hz | Máximo entre 1250 y 5,33 Sa |
| Selección | Máximo local de cada cuadro | Camino temporal optimizado |
| Periodicidad | Correlación entre períodos | Consenso y fuerza espectral |

**Inferencia.** El núcleo matemático es fiel. La decisión de cuándo emitir altura es una adaptación sustancial. Hermes ensayó habla y toleró errores relativos del 20 %, aproximadamente 316 cents hacia arriba. Su artículo no valida precisión microtonal ni separación de melodía y acompañamiento.

## 2. Auditoría del código

Fuente local: [segunda.rs](<Nada - app/src/segunda.rs>). Distingo defectos demostrables de riesgos algorítmicos.

| Líneas | Hallazgo y caso desencadenante |
|---|---|
| 30, 41 | **Discrepancia con la definición de fuerza.** Devuelve `masa[t] * r[j]`, equivalente a la suma del candidato elegido dividida por el espectro. Si el máximo da 0,04 y el camino elige un candidato de intensidad relativa 0,7, devuelve 0,028 y calla. |
| 41 | **Error de borde.** `j.clamp(1,m-2)` desplaza los candidatos extremos hacia dentro antes de interpolar. Una elección del índice cero acaba centrada en el índice uno. Sesgo potencial de 6,25–18,75 cents. |
| 30–41 | **Silencios.** El cero exacto se gestiona correctamente. El umbral absoluto `1e-6` depende de la ganancia. Además, los cuadros mudos siguen participando en el camino y transmiten preferencias entre notas separadas por silencio. |
| 35–38 | El coste efectivo es `min(0,006 × distancia, 0,25)`. Desde unos 525 cents, saltar una quinta o dos octavas cuesta lo mismo. Riesgo de cambios de octava. La renormalización acumulativa es correcta. |
| 51–54 | Los índices del solapamiento son correctos. Los dos segundos de contexto no garantizan continuidad del camino óptimo. Dos alturas competidoras casi empatadas durante cinco segundos alrededor del segundo 30 pueden producir una costura artificial. |
| 16–29 | Con Sa=440 Hz, techo efectivo ≈2326 Hz. Cerca de 1760 Hz solo contribuye la fundamental. Una fundamental ausente deja al medidor sin evidencia armónica útil. |
| 16–26 | Sin validación interna de Sa. Con 1600 Hz utiliza espectro reflejado sobre Nyquist y con 3100 Hz intenta leer 4197 elementos de 4096. La interfaz habitual limita este riesgo (`biblio.rs:110`). |
| 51 | Menos de 160 muestras devuelve vacío correctamente. Con 160 muestras analiza un único cuadro parcialmente rellenado con ceros. No hay garantía de fiabilidad. |

**Memoria.** Las matrices principales ocupan unos 4,77 MiB por hilo, hasta 57,2 MiB con doce hilos. Las ventanas se procesan sucesivamente. El audio completo ocupa aproximadamente 220 MiB por hora y `concat()` duplica temporalmente la salida. No encuentro una fuga evidente.

## 3. Independencia real

**Hecho.** La ecuación de Hermes también es una suma armónica. Ambos medidores comparten representación espectral, referencia Sa y continuidad temporal. Además, `medidor.rs:133–134` puede duplicar Sa antes de llamar al segundo.

**Inferencia.** Pueden confirmar conjuntamente una octava equivocada, el bordón, un acompañante dominante, una fundamental virtual o una trayectoria suavizada que pierde un gamak.

Mediría, con verdad conocida:

- Probabilidad de que el segundo confirme al principal cuando este se equivoca.
- Frecuencia de acuerdos ≤35 cents en los que ambos fallan ≥50 cents.
- Duración de esos errores conjuntos, distinguiendo octavas, bordón y silencios.

## 4. Comparación con Praat

**Hay sesgos y problemas de reproducibilidad.**

- `segunda.rs:11` reconoce ajuste sobre los diez vídeos. Evaluarlos nuevamente introduce optimismo.
- `pruebas/segunda.py:19–20` recalibra AUTRIM empleando los cuadros firmes de cada variante. La referencia puede cambiar entre competidores.
- `segunda.py:15` y `banco_rs.py:9` todavía pasan `Praat.exe` donde `main.rs:60` espera Sa. El ejecutable actual pierde el Sa suministrado.
- `contra_autrim.py:16` busca `praat_cents10`, mientras `doc.rs:10` exporta `contraste_cents10`. Con resultados nuevos, `segunda.py:23` puede fallar.

Las cifras proporcionadas son prometedoras, pero no reproducidas aquí. En el banco sintético, Nāda gana cobertura y pierde ligeramente precisión condicional.

**Prueba decisiva pendiente:** comparación pareada sobre grabaciones inéditas, referencia congelada, idéntico medidor principal, mismo Sa y cobertura igualada. Calcular intervalos de confianza mediante remuestreo por grabación.

## 5. Tres mejoras prioritarias

1. **Añadir verificación temporal de periodicidad**, siguiendo la idea publicada de Hermes. Probar ruido, bordón aislado, ataques y fundamentales ausentes. Exigir menos confirmaciones falsas a igual cobertura.
2. **Corregir los extremos y revisar el techo y la fuerza.** Comparar fuerza máxima frente a fuerza del camino, ampliando experimentalmente el techo dentro de Nyquist. Ensayar Sa de 90–500 Hz, ganancias variables y armónicos ausentes.
3. **Introducir un estado explícito sin altura y comprobar la continuidad entre trozos.** Comparar contra el camino global y desplazar artificialmente los cortes 5, 10 y 15 segundos. Medir discrepancias y errores de octava.

Mi prioridad sería la primera. Es la que más puede reducir los errores compartidos que actualmente pasan por firmes.

Revisión estática y cálculos numéricos en memoria. No ejecuté el banco, escribí archivos, descargué música ni consulté código de Praat.