# Dhrupad vocal · v7

Queda activo el ensayo 5. Mejora B en los dos estratos. No hay evidencia de mejora de A en chautal. La veena predeterminada permanece idéntica. No se tocó base (mismos SHA-256 de los cuatro JS antes y después), el juez ni la reserva. Sin análisis de copia ni escucha.

## Diagnóstico

Nueve ragas, s1–s3, 30 min. El juez reúne alap, jor y jhala en dhr-alap. dhr-tala es chautal. En cada unidad promedia ventanas y después calcula la raíz del promedio de z², con z limitado a ±5. La referencia de 12 vídeos de un cantante da dispersiones pequeñas. El 1,22 de A y 1,17 de B son referencias agregadas de Bhawalkar contra sí mismo, no dos metas por sección.

Medias de unidades en escala del juez. z medio con recorte, orden aproximado por contribución cuadrática. Los toques son eventos breves detectados en la curva, no pulsaciones físicas.

|Estrato y rasgo B|Base voz|Real|z medio|Final voz|
|---|---:|---:|---:|---:|
|Alap, fracción sonora|.720|.870|−4.96|.741|
|Toques/s|.782|.177|+4.39|0.260|
|Fracción rápida|.331|.162|+4.25|0.127|
|Movimiento interior log2|2.226|3.298|−4.05|2.294|
|Intervalo entre ataques log2 s|−1.743|−1.101|−3.52|-1.167|
|Fracción quieta|.624|.798|−3.39|.723|
|Chautal, brusquedad rítmica|.894|1.146|−4.71|.938|
|Fracción rápida|.399|.173|+4.60|.166|
|Toques/s|1.152|.364|+4.47|0.327|
|Movimiento interior log2|2.331|3.374|−4.38|2.311|
|Pausa log2 s|.044|−.545|+4.40|.034|
|Intervalo entre ataques log2 s|−1.958|−1.233|−3.95|-1.209|
|Velocidad log2|9.778|9.383|+3.80|9.411|

Muchos giros rápidos entre notas coexisten con escasa variación dentro de cada nota estable. Persisten huecos y poca variación interior. En A sobresalen repetición (.300/.260 frente a .079/.105), finales demasiado largos en alap (.359 → .453, real .286) y pocos saltos en chautal (.042 frente a .205 en base). El juez vuelve a segmentar el sonido, por eso A cambia aunque la partitura sea idéntica.

### Instrumento

La sesión usa PISO −9 en voz y −14 en veena. Solo la veena divide por tres la pausa de alap, modifica duraciones y favorece el grave. PU y pu sí se escriben en voz pero solo afectan ataques y apagados de cuerdas pulsadas. Control s1 en memoria, misma partitura antes y después de poner pu a cero. Cambiaron 0/9 interpretaciones vocales (7701 marcas) y 9/9 de veena (7731). El juez mide la curva solista, sin los golpes chik de acompañamiento.

Con instrumento propio en base, A/B de alap 1.926/2.781 y chautal 2.410/2.545. Fracción sonora .852/.801, movimiento interior .040/−.081 y repetición en chautal .416. La diferencia de B respecto a voz (−.180/−.385) mezcla composición, cuerda y medición del apagado. No identifica un efecto aislado del piso o las pausas ni mide calidad de veena contra veenas. No trasladé esas reglas a la voz.

## Ensayos y fundamento

Cada fila añade un único mecanismo al padre indicado. PF en compositor.js, pronunciación en interprete.js. Poner sobrio, gamakD y ligaD a 0 recupera base. PF.dhrupad queda en 1, sin taan. Los factores son hipótesis de diseño, no valores prescritos por las fuentes.

|Prueba|Padre|A alap|B alap|A chautal|B chautal|
|---|---|---:|---:|---:|---:|
|Base|—|1.785|2.960|2.275|2.930|
|1 sobrio|Base|1.842|2.516|2.347|2.523|
|2 gamakD|1|1.848|2.354|2.348|2.321|
|3 curvatura|2|1.847|2.274|2.343|2.301|
|4 nyas interior|2|1.919|2.294|2.291|2.291|
|5 ligaD|2|1.769|2.344|2.347|2.321|

1. [AUTRIM, Genres, Dhrupad](https://autrimncpa.wordpress.com/genres/) describe una exposición lenta con pocos ornamentos. Multipliqué por .15 la propensión a gamak espontáneo y toques añadidos. Se mantienen kan, meend y andolan. El apoyo es más directo en alap. En chautal la extensión es interpretativa, para dar espacio al texto y a la layakari.
2. La misma fuente admite gamak y describe la variación de la composición mediante reagrupación silábica. Reservé las marcas gk para un 20 % de frases por sorteo independiente de semilla e id. Así se mantienen grupos expresivos enteros. No se altera la subdivisión del pakhawaj ni se equiparan notas con sílabas, distinción de [Rohit et al. 2020](https://program.ismir2020.net/static/final_papers/110.pdf). No inferí pausas ni tempos de chautal de otros talas de Clayton (a20.md). La síntesis sigue sin palabras.
3. Retirado. Activé la comba existente con parámetro 36, escala vocal .5 y límite ±28 cents (a20.md, propuesta de deriva interior). Pequeña ganancia B, sin respaldo específico para esa desviación en dhrupad. No cambié T1.
4. Retirado. Probé sumar mez(1.8,.5,e) segundos a nyas interiores del alap libre antes de los demás pesos, por la exposición pausada de [AUTRIM, Elements, Alap](https://autrimncpa.wordpress.com/elements-of-performance/). Subió el tiempo sonoro pero empeoró A. El cambio de reloj y de consumo aleatorio afecta también lo posterior, por eso no atribuyo la variación de chautal a una corrección allí.
5. Elegido antes de confirmar. Por el meend y la continuidad de las frases sin tala descritas por AUTRIM, bajé a .08 la probabilidad de corte interno opcional sin tala, incluido el regreso vocal fuera de evaluación. Se conservan respiraciones y rearticulaciones de notas largas con pulso. Recupera A de alap respecto a 2. La pequeña diferencia en chautal puede proceder del enlace con la frase previa. No se ajustó por raga.

Los tres cambios activos solo leen la frase actual y su contexto ya existente. No usan el juez, datos reales, decisiones futuras ni azar global. El generador por frase de pronunciación puede consumir sorteos distintos dentro de la misma frase.

## Medición emparejada

```
python juez/juez.py src --semillas s1,s2,s3 --contra base --ragas Bhairav,Deshkar,Todi,Bhimpalasi,Marwa,Yaman,Bhoopali,Kamod,Malkauns --formas dhrupad --sin-copia
```

El comando literal toma solo s1 por el valor predeterminado de otras. Repetí con --otras 3. Para la confirmación única llamé a rinde y evalua del juez una vez por carpeta con v5,v6,v7,v8, otras=4, las nueve ragas más Darbari,Durga, voz, 30 minutos y sin copia. Desglosé después las mismas unidades. Python con NumPy 2.3.5 y Node 24.22.3. Sin usar globales de khayal.

Cada celda muestra base → src y el IC95 de base menos src, positivo favorable. Para cada familia de DESC usé unidades(tabla_real) y unidades(tabla_nada), dist y referencia por estrato. Emparejé por clave completa (raga, forma, semilla, estrato, bloque) sin pérdidas. Dos bloques por alap y uno por chautal. ic(diferencias, np.random.default_rng(2), ragas, 10000) remuestrea ragas completas con reemplazo. No cubre incertidumbre entre cantantes ni selección de ensayos.

|Muestra|A alap|B alap|A chautal|B chautal|
|---|---|---|---|---|
|Literal s1|1.794→1.728 [.010,.123]|2.915→2.247 [.481,.823]|2.189→2.179 [−.121,.153]|2.961→2.351 [.355,.789]|
|s1–s3, 9|1.785→1.769 [−.038,.080]|2.960→2.344 [.455,.747]|2.275→2.347 [−.139,−.008]|2.930→2.321 [.319,.827]|
|v5–v8, 9|1.836→1.778 [.004,.109]|2.954→2.323 [.441,.764]|2.353→2.371 [−.086,.052]|2.940→2.303 [.328,.873]|
|v5–v8, 11|1.842→1.789 [.009,.097]|2.977→2.320 [.498,.773]|2.316→2.345 [−.086,.033]|2.987→2.303 [.423,.889]|

Darbari y Durga juntos, ocho sesiones, A 1.871→1.836 y 2.150→2.226, B 3.081→2.306 y 3.196→2.299. Solo dos ragas, mejor leer los cambios individuales. B gana .664/.727 en Darbari y .887/1.067 en Durga. A chautal pierde .036 y .117 respectivamente. Bhairav pierde .024/.349 en B, este último retroceso también en desarrollo (.307). No añadí excepciones. Raga primero en desarrollo 91→93 %, en confirmación 81/88→80/88, margen .492→.555.

## Controles

- Auditor base y src 27/27 en desarrollo y 44/44 en confirmación. Los cinco ensayos 27/27. Audita partitura, no naturalidad vocal.
- Node, carga de juez/comun.cjs, 21 ragas, 30 minutos, semilla control7, voz e instrumento propio. Comparación isDeepStrictEqual del par completo [componer(nuevaSesion(...)), interpretar(...)] entre carpetas. Khayal, contemplativa e instrumental 42/42 cada una, veena dhrupad 21/21. Partitura vocal idéntica, interpretación reproducible al repetir y exactamente igual a base con los tres PF apagados en memoria. Cero notas rap en las 42 sesiones dhrupad y auditor correcto. Revisión independiente del alcance y bloqueo de serie en chautal.
