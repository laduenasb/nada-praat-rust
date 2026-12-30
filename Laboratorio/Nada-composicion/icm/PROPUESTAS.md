# Ocho mejoras a partir de IndianClassicalMusic.com

25-12-2026. El número es el orden de utilidad [opinión]. Ninguna está aplicada. Notación de `ragas.js`.

No repito lo descartado: afinación más alta al subir, familias de taans con alankar y bandish persistente.

**Ensayo previo.** Probé en memoria los cambios de 2, 3, 4 y 6, con 24 piezas de 20 min por raga (khayal, dhrupad, instrumental). **0 fallos del auditor** antes y después. Eso dice que caben en el sistema, no que suenen mejor.

| Cambio | Antes | Después |
|---|---|---|
| Yaman: Pa → Dha subiendo | 38 % | 14 % |
| Yaman: Sa → Re subiendo | 41 % | 21 % |
| Kamod: frases que cierran en Re | 0,4 % | 7,7 % (demasiado: ver 6) |
| Multani: notas con roce escrito | 0 % | 3,9 % |
| Jaunpuri: notas osciladas | 0 % | 1,6 % |

(Incluye taans y tres formas; por eso difiere algo de `comparacion-ragas.md`.)

## (b) Enseñanza

### 1. «Mismas notas, otro raga»
- **Fuente:** [Bhoopali y Deshkar](https://www.indianclassicalmusic.com/bhoop-deshkar-shuddhkalyan), [Marwa y Puriya](https://www.indianclassicalmusic.com/puriya-marwa-sohni), [Todi y Multani](https://www.indianclassicalmusic.com/multani-todi). Los seis ya están en Nāda.
- **Por qué primero:** hay prueba publicada de que funciona con principiantes. Rohrmeier y Widdess (2017, [DOI 10.1111/cogs.12404](https://doi.org/10.1111/cogs.12404)) hallaron que occidentales sin experiencia aprendieron rasgos de **Todi y Multani**, justo ese par, tras muy poca escucha. Solo pude leer fragmentos del resumen.
- **Cambio:** una pantalla con tres pasos. (1) Dos fragmentos cortos, uno de cada raga, con la nota de reposo iluminada. (2) Una frase: «Bhoopali descansa en Ga; Deshkar, en Dha y Pa». (3) Un fragmento nuevo y la pregunta «¿cuál es?», con la respuesta explicada.
- **Trampa que evitar:** mismo Sa, instrumento, forma y afinación de tanpura. Hoy Deshkar usa Sa 146,8 y Bhoopali 138,6; Marwa lleva la tanpura en Dha y Puriya en Ni. Sin igualarlos se acierta por el bordón.
- **Medida:** 20 fragmentos inéditos por par. Acertar 15 o más por azar ocurre el 2 % de las veces. Tiene respuesta correcta, así que no pide opinión de oído. Repetir a los pocos días.
- **La refutaría:** seguir cerca de 10 de 20 tras tres sesiones, o acertar igual con la melodía quitada.

### 5. Ficha del raga que se oye
- **Fuente:** [marco del raga](https://www.indianclassicalmusic.com/raag-framework).
- **Cambio:** hoy la app dice cuántas notas hay y cuáles pesan (`app.js`, función `rasgo`). Añadir cuatro renglones con botón de escucha: cómo sube, cómo baja, dónde descansa, su giro firma. Subida y bajada como datos nuevos por raga, no deducidos del léxico. Marcar cada reposo en la curva.
- **Texto honesto:** «la tradición le atribuye más peso», no «es la que más suena»: solo es la primera en 13 de 32 ragas medidos. En la hora: «costumbre; las fuentes no coinciden» donde sea así (Puriya, Multani).
- **Medida:** tras leer la ficha, preguntar en qué nota descansará la próxima frase, con tres opciones. Azar: 33 %.
- **La refutaría:** el mismo acierto con ficha que sin ella.

### 7. La palabra cuando suena
- **Fuente:** [glosario](https://www.indianclassicalmusic.com/glossary) y [cuatro clases de peso](https://www.indianclassicalmusic.com/alpatva-bahutva).
- **Cambio:** `edicion.js:76` (`cuenta`) ya nombra taan, tihai y sam. Añadir andolan, meend, kan y «nota de paso», **solo si la partitura los lleva** (`n.an`, `n.gl`, `n.kan`, `alpaG`). Pulsar la palabra abre su línea en Conceptos y repite la frase. Una palabra nueva cada vez, no todas.
- **Medida:** 0 avisos sin su marca en la partitura, en 21 ragas por 4 formas. Después, reconocer el adorno en 10 fragmentos nuevos.
- **La refutaría:** que el texto cambie tan rápido que no dé tiempo a leerlo (menos de 2 s) o que se ignore.

## (a) Música que compone

### 2. Multani con su roce
- **Fuente:** [web](https://www.indianclassicalmusic.com/multani), [Parrikar](https://www.parrikar.org/hindustani/multani/), [Tanarang](https://tanarang.com/raag-multani/). Es el hueco mejor respaldado.
- **Cambio:** en `ragas.js:136-138`, al bajar, `g r` pasa a `g (S)r`; en la llegada a ga desde abajo, `(m)g` en parte de los giros. No tocar la afinación: las fuentes se contradicen.
- **Medida:** en la curva, parte de los re precedidos de un toque a Sa, comparada con los vídeos de Multani sin reserva. Auditor a 0 y parecido con Todi sin subir.
- **La refutaría:** que los vídeos no muestren ese toque, o que aumente el vaivén, ya excesivo según el juez.

### 3. Yaman: subir evitando Sa y Pa
- **Fuente:** [web](https://www.indianclassicalmusic.com/yaman), como tendencia; [ragajunglism](https://ragajunglism.org/ragas/yaman/). Parrikar impide hacerlo prohibición.
- **Cambio:** en `ragas.js:59`, sustituir cuatro giros: `.P .D .N` por `.P .m .D .N`; `.P .D .N S` por `.P .m .D .N S`; `P D N` por `P m D N`; `S^ R^ G^ m^ G^ R^` por `N R^ G^ m^ G^ R^`. Nada en `prohibe`.
- **Razón nueva** frente a `correcciones.js`: aquel paquete también alargaba Ma tivra. Este es más pequeño y permite saber qué causa qué.
- **Medida:** los dos porcentajes de la tabla, pasando audio de Nāda y vídeos por el mismo medidor. Juez con semillas emparejadas.
- **La refutaría:** que con el mismo medidor la diferencia ya fuera pequeña, o que baje la variedad de frases.

### 4. Jaunpuri: dha con oscilación leve
- **Fuente:** [web](https://www.indianclassicalmusic.com/jaunpuri) y [Tanarang](https://tanarang.com/raag-jaunpuri/). Parrikar no la menciona: apoyo medio.
- **Cambio:** `(n)~d` solo cuando dha baja hacia Pa (`ragas.js:160-161`). Más corta que en Darbari. `interprete.js:78` da a ambas la misma hondura, así que hace falta un factor por raga.
- **Medida:** excursión de dha en vídeos de Jaunpuri frente a los de Darbari, sin reserva: debe salir menor y mayor que la de Pa.
- **La refutaría:** que en los vídeos dha esté tan quieta como Pa.

### 6. Kamod: algún reposo en Re
- **Fuente:** [web](https://www.indianclassicalmusic.com/kamod), [Tanarang](https://tanarang.com/raag-kamod/) y [Parrikar](https://www.parrikar.org/hindustani/kamod/), este solo al bajar.
- **Cambio:** añadir en `ragas.js:73` **un** giro, `G M P G M (S)R`. No añadir Re a `metas`. Mi ensayo con tres giros dio 7,7 %, casi el doble de lo medido.
- **Medida:** cierres en Re entre 2 y 5 %; en la única grabación, 4 %. Pa y Sa deben seguir mandando.
- **La refutaría:** una segunda grabación sin cierres en Re.

### 8. Carácter del movimiento por raga
- **Fuente:** [web](https://www.indianclassicalmusic.com/what-is-raag): Bhairav lento, Deshkar de notas ligeras. **Es la más incierta.**
- **Situación:** [código] los 21 ragas llevan casi el mismo paso. En la parte lenta van de 68 a 88 notas por minuto (variación del 6 %); en la rápida, de 149 a 168 (3 %). Deshkar, «rápido» según la web, está entre los más lentos.
- **Primero medir, luego decidir:** notas por minuto en vídeos con el **mismo cantante** en dos ragas de carácter opuesto. Solo si la diferencia se repite en varios cantantes, añadir un factor por raga de ±10–15 % en `libre()` (`compositor.js:76`).
- **La refutaría:** que la diferencia entre cantantes sea mayor que entre ragas. En ese caso, dejarlo como está y no enseñarlo como regla.

## Por dónde empezar

[opinión] La 1, porque es la única con prueba publicada en principiantes y no toca el compositor. Después 2 y 3 juntas pero medidas por separado: son cambios de datos, reversibles y pequeños.

## Lo que no propongo

- Afinación «ati-komal»: choca con T2 y las fuentes se contradicen.
- Mezclar ragas (tirobhaav) o notas ajenas (vivadi): quien empieza no distinguiría recurso de error.
- Asignar horas con la regla de la vadi: ordena la tradición, no la explica.
- Cambiar la hora de Puriya: las fuentes se reparten.
