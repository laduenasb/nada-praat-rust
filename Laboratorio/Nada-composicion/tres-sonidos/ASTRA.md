# Astra · Ronda 18 — Cómo nace, vive y se disuelve el sonido

**Mi conclusión es que la intuición de los tres sonidos merece una investigación seria.** La convertiría en una teoría experimental del gesto musical. Cada sonido tiene una manera de aparecer, desarrollarse y desaparecer. Y esas tres maneras podrían depender de lo que está diciendo musicalmente.

La diferencia decisiva sería que Nāda aprendiera a comportarse como un instrumento que alguien está tocando.

## 1. Qué dice realmente la tradición

**TRADICIÓN**

| Concepto | Qué sostiene |
|---|---|
| **A-U-M** | La *Māṇḍūkya Upaniṣad*, 8–12, relaciona A con vigilia, U con sueño y M con sueño profundo. Añade un cuarto aspecto, sin medida sonora, *turīya*. [Texto y traducción](https://www.shastras.com/upanishads-atharva-veda/mandukya-upanishad/). |
| **Sṛṣṭi–sthiti–laya** | Creación, conservación y disolución. «Propagación» es una interpretación nuestra de conservación. [Śiva Purāṇa 2.1.9.49](https://vedapath.app/en/shiva-purana/rudra/srishti/9/49). |
| **Nāda** | *Āhata* es el sonido producido, golpeado. *Anāhata* pertenece a la concepción del sonido no golpeado, incluida su dimensión espiritual. [Manual de música de Kerala, p. 18](https://samagra.kite.kerala.gov.in/files/samagra-resource/uploads/tbookscmq/Class_XI/Music/Music.pdf#page=18). |
| **Graha–aṃśa–nyāsa** | Comienzo, nota prominente y conclusión. El *Nāṭyaśāstra* los incluye entre diez características de las antiguas jāti. Pueden coincidir. [Cap. XXVIII, vv. 74 y siguientes](https://www.wisdomlib.org/hinduism/book/the-natyashastra/d/doc210187.html). |
| **Sthāyī–antarā–sañcārī–ābhoga** | Cuatro partes tradicionales de la composición dhrupad. [AUTRIM/NCPA](https://autrimncpa.wordpress.com/genres/). |
| **Laya** | Musicalmente significa organización temporal y velocidad relativa. Su sentido cosmológico de disolución pertenece a otro contexto. [AUTRIM, ritmo](https://autrimncpa.wordpress.com/rhythmic-concepts/). |

**EVIDENCIA.** Hay un antecedente interesante. Ramanamurthy relaciona explícitamente A-U-M con Sa–Pa–Sa en música carnática ([artículo, p. 2](https://journal-backups.lon1.digitaloceanspaces.com/uploads/main/article/article1379170222_Ramanamurthy.pdf#page=2)). Es una afirmación doctrinal sin demostración acústica. También existen ragas experimentales de tres notas, como [Ganapati](https://en.wikipedia.org/wiki/Ganapati_%28raga%29).

No encontré una teoría comprobada que derive los ragas hindustaníes de tres sonidos universales de creación, conservación y destrucción.

**HIPÓTESIS NUESTRA.** Tres procesos, innumerables alturas. El silencio sería una condición adicional que permite percibir el final y preparar el siguiente nacimiento.

## 2. Cómo someter la idea a prueba

**EVIDENCIA.** Tenemos 112 vídeos, 111 únicos, con mediciones cada 10 ms y contraste PRAAT. Son extractos de 7–14 minutos. Tenemos además tres pistas de rudra veena. Las curvas permiten estudiar altura y fuerza. Para estudiar espectro y ruido hace falta volver al audio.

**HIPÓTESIS NUESTRA**

| Escala | Magnitudes y medición | Predicción y refutación |
|---|---|---|
| **Nota** | Tiempo de ataque 10–90 %, cents, pendiente energética en dB/s, armónicos, centroide espectral y ruido residual. Ampliar `timbre.py` y `pronunciacion/mide.cjs`. | El mismo grado cambia de ataque, estabilidad y apagado según función. Se refuta si una envolvente común predice igualmente bien grabaciones nuevas. |
| **Frase** | Distancia de entrada, velocidad hacia la meta, permanencia, energía final, pausa y dirección siguiente. Usar `forma/medir.cjs` y `leyes.py`. | El reposo condiciona simultáneamente llegada y salida. Se refuta si barajar las funciones conserva la capacidad predictiva. |
| **Sección** | Registro, densidad, intensidad, silencios y recurrencia de motivos por décimas temporales y ciclos de tala. | Cada desarrollo establece, expande y resuelve material. Se refuta si una tendencia continua explica igual los datos. |
| **Pieza** | Aparición y retorno de motivos, territorio tonal, máximos de energía y cierre en Sa. | Hay dependencia entre apertura y conclusión. Se refuta si intercambiar finales entre interpretaciones comparables resulta igualmente plausible. Exige conciertos completos. |

La prueba decisiva sería comparar tres modelos en grabaciones apartadas.

- **M0:** una envolvente escalada por duración y fuerza.
- **M1:** ataque, sostén y apagado con parámetros separados.
- **M2:** esos parámetros dependen además del grado, registro, función, dirección y gesto anterior.

Compararía error predictivo fuera de muestra, penalizando complejidad. Permitiría notas ligadas sin nuevo ataque y sonidos sin sostén estable. Si M2 pierde, abandonaría esa parte de la teoría.

## 3. Qué probablemente oye primero una persona

**EVIDENCIA.** La versión 8 mejoró dhrupad vocal y gat lento según el juez. Este último se evaluó mediante voz. El 99 % corresponde a discriminación estadística por curva y tiempo, no a oyentes. `juez.py:72–100` calcula AUC. `timbre.py` sí estudia audio, pero queda fuera de ese juez.

**HIPÓTESIS NUESTRA.** Orden de sospecha auditiva, pendiente de escucha humana.

| Prioridad | Instrumento | Delator probable y código |
|---|---|---|
| 1 | **Voz** | Vocal prácticamente inmóvil, sin articulación lingüística, fuente glótica repetitiva. `solista.js:11,44–50`. |
| 2 | **Tabla** | Reaparición de ataques idénticos, pocas articulaciones y cuatro curvas principales del bayan. `fisica.js:38–47`, `sinte.js:44–46`. |
| 3 | **Bansuri** | Ocho armónicos controlados, soplo estilizado y respiración interior con umbral de 8,5 s. `solista.js:35–43`, `interprete.js:106–107`. |
| 4 | **Sitar** | Transitorio de ruido parecido entre pulsaciones, resonancias simpáticas simplificadas y poca deriva. `solista.js:20,26–30`, `sinte.js:16–17`. |
| 5 | **Tanpura** | Dos realizaciones precalculadas por cuerda, reutilizadas. No es un bucle literal de toda la interpretación. `sinte.js:6–10,38`. |
| 6 | **Rudra veena** | Temblor insuficiente, ataque con constantes fijas de 18 y 110 ms y apagado discretizado. `solista.js:23–30`. |

Transversalmente, la sala comparte retardos fijos (`sinte.js:18–20,66–68`). La afinación ya fluctúa. Falta comprobar si esas fluctuaciones guardan relación física con esfuerzo, energía y timbre. Añadir errores independientes podría empeorar el resultado.

## 4. Plan ordenado por ganancia/coste

**HIPÓTESIS NUESTRA.** Mantendría los cambios rechazados apagados y congelaría la composición durante esta investigación.

| Orden | Trabajo | Prueba objetiva |
|---|---|---|
| 1 | Construir juez de audio | Discriminación real–real y controles negativos. |
| 2 | Acoplar fluctuaciones de veena | Covarianza altura–energía–brillo y espectro de modulación. |
| 3 | Variar físicamente tanpura y tabla en cada pulsación | Correlación entre ataques y recurrencia de formas idénticas. |
| 4 | Respiración y presión continua en bansuri | Distribución de inhalaciones, ruido y respuesta armónica. |
| 5 | Mejorar excitación y resonancias del sitar | Evolución de parciales y duración simpática. |
| 6 | Voz articulatoria propia, sin identidad copiada | Formantes móviles, transiciones fonéticas y escucha ciega. |

### El juez de audio honesto

- Comparar fragmentos equivalentes por instrumento, registro, acompañamiento y sección.
- Igualar nivel, banda, códec, ruido y condiciones de sala. Repetir también sin igualación.
- Extraer transitorios, parciales, inarmonicidad, ruido, modulaciones, decaimientos y correlaciones temporales.
- Separar grabaciones completas, intérpretes y semillas entre entrenamiento y examen.
- Medir AUC real–real y artificial–real con intervalos por grabación. Comprobar que los silencios solos no revelen la clase.
- Confirmar con pruebas ciegas aleatorizadas de músicos y oyentes comunes.

El antiguo 84 % entre veenas reales advierte del problema, pero no establece el suelo del futuro juez acústico. Tres pistas permiten explorar, difícilmente certificar indistinguibilidad.

**Mi apuesta es la rudra veena**, especialmente en alap. Después, tanpura y bansuri. La voz cantada queda muy lejos con la arquitectura actual.

## 5. Un único primer cambio programable

### La cuerda que tiembla como consecuencia de su vibración

**EVIDENCIA.** Las tres grabaciones muestran que los golpes fuertes caen antes. La dependencia respecto al intervalo anterior quedó refutada. Nāda ya incorporó la primera relación, pero sigue temblando menos.

**HIPÓTESIS NUESTRA.** Sustituir exclusivamente el temblor multiplicativo independiente de la veena (`solista.js:23,30`) por una fluctuación conjunta medida.

1. Detectar pulsaciones aisladas y analizar desde 120 ms después del ataque hasta la siguiente pulsación.
2. Cada 10 ms obtener cents, energía armónica en dB y relación de armónicos altos/bajos. Restar sus tendencias lentas.
3. Ajustar un modelo autorregresivo vectorial de primer orden a los tres residuos, separando registro y fuerza cuando haya suficientes casos.
4. Guardar únicamente matrices estadísticas, nunca audio ni trayectorias individuales.
5. En `Solista`, generar cada 10 ms `z = A·zAnterior + L·ruido`, con semilla propia, matriz estable e interpolación entre cuadros.
6. Aplicar sus componentes a `f1`, ganancia y mezcla de agudos. Sustituir la deriva equivalente existente para evitar duplicarla. Conservar ataque, partitura y mano derecha.
7. Activarlo mediante interruptor reversible. Comparar dejando fuera una grabación cada vez, controlar saturación y reproducibilidad.

**Lo descartaría si solo aumenta el temblor sin acercar las relaciones entre altura, energía y espectro.**

Esa es la primera traducción de la intuición que investigaría. Que cada sonido conserve durante su vida las consecuencias de cómo nació.

*Revisión documental y de código en solo lectura. No modifiqué archivos, no guardé memoria persistente ni ejecuté nuevos ensayos acústicos o de escucha.*