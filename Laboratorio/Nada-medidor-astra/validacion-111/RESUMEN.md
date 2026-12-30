# Nāda frente a AUTRIM

**Conservaría la versión actual.** En lectura segura gana cobertura y reconoce más notas. Al dibujar todo recupera más notas, aunque pierde precisión.

## Medido

111 vídeos únicos, 3.973.818 cuadros con referencia en `valido`. Por SHA-256 excluí 054 y conservé 061 (Kambhoji). Agrupé como una persona cada variante Chakravarty/Chakrabarty, Saharabuddhe/Sahasrabuddhe y Mashkoor Khan/Mashkoor Ali Khan. Quedan 11 cantantes.

Comparé Nāda(t) con AUTRIM(t+k) sobre uno de cada tres cuadros seguros actuales. En cada vídeo minimicé la mediana del error absoluto entre −150 y +150 ms en pasos de 10 ms. **Siempre ganó cero**. Ambos signos del desfase declarado, interpolando fracciones, empeoraron los 110 casos no nulos. Parece ya aplicado. Convertí ambas versiones al Sa de referencia sumando 1200 log₂(Sa_app/Sa_ref). Corrección máxima 0,38 cents, mediana del residuo firmado entre −0,9 y +0,9 cents por vídeo. Sin reajustes locales.

### Cuadros

Porcentajes e IC95 percentiles de 10.000 remuestreos pareados de cantantes completos, sumando recuentos. Segura exige e=1, todo e=1–3, ambos con c válida. Cobertura sobre referencia con altura. Acuerdos sobre cuadros comunes, sin plegar octavas. Octava significa distancia estrictamente entre 1150 y 1250 cents, incluida entre los desacuerdos.

|Versión|Cobertura|<50|<20|Octava|
|---|---:|---:|---:|---:|
|Actual segura|83,20 [78,58–87,16]|99,40 [99,17–99,65]|97,22 [96,65–97,78]|0,175 [0,025–0,414]|
|Praat segura|79,77 [73,91–84,22]|99,22 [98,86–99,61]|97,06 [96,51–97,55]|0,256 [0,031–0,618]|
|Actual todo|93,51 [90,62–95,71]|98,25 [97,52–98,95]|95,47 [94,90–96,05]|0,547 [0,109–1,188]|
|Praat todo|92,73 [89,71–95,06]|98,41 [97,82–99,02]|95,67 [95,06–96,23]|0,490 [0,092–1,092]|

Sobre toda la referencia, los aciertos <50 aumentan 3,56 puntos [1,99–5,46] en segura y 0,62 [0,42–0,88] en todo.

### Notas

En ambas curvas exigí ≥12 cuadros consecutivos del mismo semitono redondeado desde Sa, sin salvar huecos. Emparejé cronológicamente uno a uno por grado y octava con inicio a ±100 ms. Hay 60.683 notas de referencia. La mediana absoluta solo incluye pares y tiene resolución de 10 ms.

|Versión|Pares|Precisión %|Exhaustividad %|Mediana|
|---|---:|---:|---:|---:|
|Actual segura|47.249|81,64|77,86|0 ms|
|Praat segura|37.686|67,91|62,10|10 ms|
|Actual todo|53.530|86,79|88,21|0 ms|
|Praat todo|53.134|87,97|87,56|0 ms|

### Audio

Autocorrelación normalizada en 60 ms, primer pico ≥0,70, interpolación parabólica. Con ruido añadido acertó a <25 cents en 500/500 senos, 500/500 tonos armónicos y 498/500 mezclas con acompañamiento de amplitud relativa 0,4. A igualdad de amplitudes solo 19/500. En controles reales estables con acuerdo <20, quedó a <25 de Nāda en 114.306/133.218.

## Inferido

En 26 fragmentos exigí estabilidad con ambos vecinos (<35 cents), distancia <25 a una curva y ≥50 a la otra. Atribuí el posible error a la más distante. Cada episodio consecutivo requiere mayoría absoluta.

|Desacuerdos seguros actuales ≥50|Nāda|AUTRIM|Indecidibles|
|---|---:|---:|---:|
|421 cuadros|9|83|329|
|243 episodios|4|33|206|

El estimador puede seguir otra fuente. No extrapolar al corpus. Ninguno de los diez peores por tasa de desacuerdo seguro tiene WAV. En 085, 076 y 090 destaca movimiento rápido (≥100 cents en 100 ms), compatible con taan. La cercanía a Sa en 070 sugiere posible bordón. No puedo identificar instrumentos ni confirmar voz grave.

## Prioridades y techos ideales

1. Revisar octavas antes de cambiar el detector. Bhawalkar concentra 4.750/5.783 seguras. Resolver todas las octavas del corpus aportaría hasta 0,175 puntos de acuerdo seguro y 0,547 en todo.
2. Auditar 073 entre 120–180 s. Diferencia mediana +98,8 cents frente a −1,0 y −1,3 en minutos adyacentes. Resolver los 3.604 desacuerdos aportaría hasta 0,109 puntos seguros. Evitar retocar Sa globalmente.
3. Probar selección de la altura alternativa `a` solo en discrepancias. Un selector perfecto rescataría 5.442 cuadros, hasta 0,146 puntos en todo. Los techos pueden solaparse.

Ejecutar `python evaluar.py` y `python audio_f0.py` con NumPy. Desgloses en videos.csv, cantantes.csv, total.csv, diferencias.csv, sincronia.csv y peores.csv.

