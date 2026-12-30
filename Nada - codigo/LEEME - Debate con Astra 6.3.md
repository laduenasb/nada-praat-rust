# Nāda: qué se debatió y cómo quedó

La segunda versión está primero; la primera, después. La app anterior sigue en `Versiones anteriores/Nada v1`.

# Segunda versión

## El encargo, reescrito

> Rediseñar Nāda para que quien la escuche reconozca la música clásica de la India y un experto no tropiece con señales de máquina. La gramática del raga manda sobre todo lo demás. Debe recoger lo que dicen Pandit Jasraj y Sadhguru, siempre atribuido y sin promesas médicas. La persona debe conectar en el primer minuto, sin saber teoría. Cada mejora se apoya en una fuente o en una medida.

## Qué cambió

| Antes | Ahora |
| --- | --- |
| Una sola afinación para ocho ragas | Centros propios del raga, y cada nota se mueve según cómo se llega a ella |
| Notas sueltas unidas por la misma curva | Un intérprete aparte pronuncia frases enteras: roces, caídas, andolan, aire y silencios |
| Sierra filtrada y tanpura aditiva | Cuerdas simuladas que rozan el puente, flauta con soplo, tabla con parciales medidos |
| Electrónica siempre presente | Acústica por defecto; la electrónica se enciende aparte |
| Voz sintética por defecto en khayal | Bansuri o sitar. Sarangi y voz quedan como experimentos |
| Panel lleno de controles | Un botón. Lo demás está plegado |
| Solo escuchar | «Yo respondo» deja sitio para cantar tras cada frase |

## Qué aportó Astra y qué no revisó

Astra investigó, criticó las hipótesis y propuso las prioridades en la cuarta ronda. La quinta, que debía revisar el código terminado, no llegó a hacerse. Primero Codex pidió una aprobación humana que no desactivé, y después se agotaron los créditos. **La revisión final es solo de Claude.** La pregunta preparada para Astra incluía si algún adorno contradecía su raga; al comprobarlo apareció que sí: el intérprete podía rozar el ni de Bhairav, el Ni de Kamod o subir por Dha en Bhimpalasi. Está corregido y tiene su propia prueba.

## Medido

| Prueba | Resultado |
| --- | --- |
| Piezas de 30, 45 y 60 min | 288, ninguna con errores de gramática. Hay 101 avisos de repetición o poca evolución; la app prueba hasta ocho piezas y elige la que menos tiene |
| Piezas rotas a propósito | 12 de 12 detectadas |
| Adornos contra el léxico | 9 ragas sin contradicciones |
| Afinación del sonido | A menos de 1 cent de mediana en bansuri, sitar y sarangi; la voz llega a 3 |
| Exportar 30 min en WAV | Unos 40 s en este equipo, sin huecos ni saltos |

## Rondas de fraseo contra voces reales

La primera cifra de «notas quietas» (21–26 % en las voces) era errónea: el método confundía el acompañamiento con movimiento. Con un mismo extractor para ambos lados, las voces están quietas un 60 % en el alap y un 39 % en la composición.

La separación resume 17 rasgos del fraseo: 0 es indistinguible y 1, siempre distinto. Dos voces reales entre sí dan entre 0,27 y 0,35.

| | Alap | Composición |
| --- | --- | --- |
| Segunda ronda | 0,24 | 0,49 |
| Sexta ronda | 0,24 | 0,26 |
| Contra Puriya Dhanashree, que no se usó para ajustar | 0,30 | 0,27 |

Qué se corrigió: cortes breves como sílabas, notas largas rearticuladas, llegada gradual a la nota, altura y soplo menos lisos, y toques también hacia arriba, solo a vecinas que el raga recorre en ambos sentidos.

Límites: son tres voces didácticas y pocas ventanas de alap. La medida describe el fraseo, no la belleza ni el timbre.

`Prueba a ciegas.html`, en la carpeta principal, pone esto a prueba de oído. Se rehace con `bash "prueba ciega/fragmentos.sh" <carpeta>` y `node "prueba ciega/armar.cjs" <carpeta> <versión>`.

## Contra Pandit Jasraj, Bhimsen Joshi y una rudra veena

Tres grabaciones aportadas después: Bhatiyar por Pandit Jasraj; *Raga by Moonlight*, vol. 1 (Bageshri por Jasraj y Shuddh Kalyan por Bhimsen Joshi, según el catálogo de Music Today); y un alap de rudra veena con las notas de Yaman, sin título.

**Los porcentajes de esta tabla no son fiables.** En las pausas de la voz, el medidor seguía a la tanpura. Las cifras corregidas están en la sección siguiente.

| Frente a | Antes | Ahora | Referencia entre grabaciones reales |
| --- | --- | --- | --- |
| Jasraj, alap | 82 % | 57 % | 69 % con Joshi |
| Jasraj, composición | 94 % | 71 % | 67 % con Joshi |
| Joshi, no usado para ajustar, alap | 61 % | 75 % | 69 % con Jasraj |
| Joshi, no usado para ajustar, composición | 88 % | 72 % | 67 % con Jasraj |
| Rudra veena | 93 % | 61 % | 63 % entre dos tramos de la misma grabación |
| Rudra veena, tramo no usado para ajustar | sin medir | 65 % | 63 % |

- **Fraseo:** *gamak* continuo con tala, reposos largos sin adornos en el alap y más arco de fuerza en cada frase.
- **Instrumento nuevo:** rudra veena. La cuerda simulada se ajustó a los armónicos de 114 notas (`prueba ciega/timbre.py`), con unos 3 dB de error medio. Es solo síntesis: no hay audio de la grabación.
- **Forma nueva:** Dhrupad, alap, jor y jhala sin tabla. Más tarde se añadió la composición en chautal con pakhawaj.
- **Tanpura:** su color se desviaba 5 dB de cinco tramos reales. La caja se reajustó.

El timbre de bansuri, sitar y tabla sigue sin compararse con instrumentos reales.

`Prueba a ciegas 2.html` compara fraseos de Jasraj y Joshi con los de Nāda en la misma flauta, y la veena real con la de Nāda en sonido completo. A la veena se le añade el mismo soplo de cinta y se le corta el agudo por igual en ambos lados. Se rehace con `bash "prueba ciega/fragmentos2.sh" <carpeta> <jasraj.mp3> <moonlight.mp3> <veena.mp3>` y `node "prueba ciega/armar.cjs" <carpeta> ronda-2`.

## El alap, hacia Jasraj y Joshi a la vez

Cuarta grabación: *Shiv Stuti*, cantada, con la marca Saregama en la portada. Se usa desde el segundo 8, tras el anuncio. La portada no nombra al intérprete y el raga no está identificado.

`prueba ciega/extraer.py` ya descarta la tanpura en las pausas. `prueba ciega/alap.py` compara 17 rasgos del fraseo; 50 % es no poder distinguir. Las dos versiones se midieron con los mismos ragas y tramos y con semillas que no se usaron para ajustar:

| Frente a | Versión anterior | Ahora |
| --- | --- | --- |
| Alap: Jasraj, Bhatiyar | 71 % | 52 % |
| Alap: Joshi, Shuddh Kalyan | 88 % | 60 % |
| Alap: Shiv Stuti | 82 % | 67 % |
| **Alap: Jasraj, Bageshri (control)** | 61 % | 59 % |
| Con tabla: Jasraj, Bhatiyar | 77 % | 79 % |
| Con tabla: Jasraj, Bageshri | 86 % | 74 % |
| Con tabla: Joshi, Shuddh Kalyan | 77 % | 62 % |
| **Con tabla: Shiv Stuti (control)** | 90 % | 85 % |

El margen es de unos ±10 puntos. Las grabaciones reales comparadas entre sí dan entre 18 y 69 % en el alap y entre 65 y 84 % con tabla. La veena quedó en 72 y 58 % (antes 76 y 65 %), dentro del margen.

- **Entrada desde abajo:** en las tres voces de ajuste, la frase entra de mediana entre 140 y 320 cents por debajo de su nota. Nāda lo hace ahora, y solo desde notas que el raga ya recorre. En el control la entrada es mucho menor (43 cents), así que es un gesto frecuente, no una regla.
- **Menos notas:** al principio del alap las frases son muy cortas, y se pueblan poco a poco.
- **Fuerza:** la nota larga ataca y se va soltando.
- **Con tabla:** menos *gamak* y toques más variados.

Límites: la mejora está clara frente a las voces usadas para ajustar. En las dos de control baja solo 2 y 5 puntos, dentro del margen, y no se puede afirmar. Son entre 13 y 26 ventanas por grabación, muchas solapadas. El clasificador no mide belleza, emoción ni palabra.

`Prueba a ciegas 3.html` usa esta versión e incluye *Shiv Stuti*. Se rehace con `bash "prueba ciega/fragmentos3.sh" <carpeta> <jasraj.mp3> <moonlight.mp3> <veena.mp3> <shiv.mp3>` y `node "prueba ciega/armar.cjs" <carpeta> ronda-3`. La ronda 2 conserva la versión anterior.

## La forma grande y Todi

Quinta y sexta grabación: una rudra veena con las notas de Todi y *The Very Best of Pandit Jasraj*, vol. 1. El estudio y las fuentes están en [Cómo se despliega un raga](<../Investigacion hindustanica/Fundamentos - como se despliega un raga.md>).

- **Territorio:** primero se trabaja el grave. Después cada frase asoma como mucho dos notas del raga por encima de lo ya presentado. El Sa agudo llega más tarde: del 29 al 38 % en la forma contemplativa y del 32 al 41 % en khayal. En Joshi y en el Bhatiyar de Jasraj llega cerca del 45 %, y en las otras antes.
- **Una idea crece:** la frase anterior puede repetirse y seguir un giro más allá.
- **Sitio para la tabla:** la melodía calla unos tiempos y la tabla llena el hueco. En khayal suena ahora el 74 % del tiempo (antes el 79 %). Las grabaciones están entre el 58 y el 71 %.
- **Sílabas:** con tala, una nota repetida vuelve a entrar desde abajo, solo por pasos que el raga recorre.
- **Raga nuevo:** Todi, con la afinación medida en la veena.

Fraseo, con los mismos ragas y tramos y semillas nuevas. 50 % es no poder distinguir y el margen es de unos ±10 puntos:

| Frente a | Antes | Ahora |
| --- | --- | --- |
| Alap: media de las tres voces de ajuste | 60 % | 56 % |
| Alap: Bageshri | 66 % | 54 % |
| Con tabla: media de Jasraj (2) y Joshi | 73 % | 71 % |
| Con tabla: *Shiv Stuti* | 89 % | 90 % |
| Veena: primera grabación, dos tramos | 62 y 70 % | 70 y 76 % |
| Veena: grabación nueva | 96 % | 92 % |

Todos esos cambios caben en el margen: lo que ha cambiado es la forma, no el parecido medido del fraseo. La segunda versión con tabla y la veena se retocaron mirando estas mismas grabaciones, así que aquí no hay control independiente. Las dos veenas reales se distinguen entre sí un 95 %: hay más de una manera de tocar bien.

`python "prueba ciega/forma.py"` mide la forma de una grabación, `node pruebas/forma.cjs` la de Nāda. `GRAVE=1` sirve para cintas sin el armónico fundamental. `Prueba a ciegas 3.html` conserva la versión anterior a estos cambios.

## La intensidad: taans, gamak y golpes de veena

Séptima grabación (`download (4).mp3`): dos piezas de rudra veena, sin título ni intérprete en el archivo. El usuario señaló que las grabaciones se vuelven más agresivas con el tiempo. Medido, tenía razón, y Nāda hacía lo contrario. Estudio y fuentes: [Cómo crece la intensidad](<../Investigacion hindustanica/Intensidad - taans, gamak y climax.md>).

Cambios de sentido de la melodía por segundo cantado, por doceavos de la pieza:

| | Principio → final |
| --- | --- |
| Jasraj, Bhatiyar | 0,9 → 4,5 |
| *Shiv Stuti* | 2,1 → 4,5 |
| Joshi | 2,1 → 5,4 |
| Veena nueva | 1,1 → 2,9 |
| Khayal de Nāda, antes | 1,1 · 2,8 · 2,9 · 3,1 · 2,9 · 3,0 · 2,5 · 1,8 · 1,7 · 1,7 · 1,6 · 1,0 |
| Khayal de Nāda, ahora | 1,4 · 2,2 · 2,5 · 2,7 · 3,0 · 3,4 · 3,4 · 3,3 · 3,3 · 3,6 · 3,2 · 1,1 |

**Qué cambió**

- **Taans:** eran un temblor en el sitio. Ahora recorren giros del raga, en oleadas, y acaban en una nota de reposo. Los de ciclos seguidos nacen del mismo arranque y crecen. Ninguno copia entero a los cinco anteriores.
- **Gamak:** cada nota rápida la toca la voz y se quiebra hacia una vecina que el raga ya recorre. No todas: unas carreras van plenas, otras a medias y otras rectas. En Marwa mucho menos.
- **Alap:** la llamada al Sa agudo tarda, insiste, se sostiene y calla. La frase característica puede quedar interrumpida y completarse después.
- **Veena:** en jor y jhala vuelve a pulsar en cada pulso y el dedo apaga la cuerda entre golpes.

**El debate con Astra** (tres rondas con el código delante)

| Tema | Astra | Quedó |
| --- | --- | --- |
| Notas ajenas | Los quiebros podían girar sobre alturas que el raga no tiene | Cierto y grave: entre el 5,9 y el 19 % de los giros. Ahora entre el 0,1 y el 0,3 % |
| Clímax | No uno solo, ni subir el volumen | Oleadas que se retiran y vuelven más lejos |
| Quiebro en cada nota | No sistematizarlo | A medias: las voces medidas lo hacen en casi todos los pasajes rápidos |
| Laggi | No es propio del khayal | Fuera |
| Enlaces vetados | La voz podía cruzar de Pa a Ni en Todi | Corregido: vuelve antes a su nota, o se apoya en la de en medio |
| Gestos | Podían cambiar lo ya oído | Protegido 1,1 s; 540 de 540 pruebas con el pasado intacto |
| Tihai final | Desaparecía con pulso rápido | Prueba otras subdivisiones hasta que cabe |

**Resultado.** 50 % es no poder distinguir; el margen es de unos ±10 puntos. Semillas que no se usaron para ajustar, salvo `v`:

| Frente a | Antes | Ahora |
| --- | --- | --- |
| Último tercio del khayal, mismas tres semillas | 91 % | 83 % |
| Alap, cuatro voces | 57 % | 58 % |
| Con tabla, cuatro voces | 78 % | 76 % |
| Jor de veena, tres tramos reales | 99 % | 89 % |

Una cuarta semilla dio un 77 % en el último tercio. Durante el ajuste llegó a salir 76–78 %, pero con semillas nuevas no se sostuvo: la cifra buena es la de la tabla. Las grabaciones de comparación son las mismas que sirvieron para ajustar.

**Lo que falta en la parte rápida:** Nāda todavía sostiene más notas quietas y hace menos giros que las voces (2,2–2,8 por segundo frente a 3,1–4,5). La veena da de 2 a 3 golpes por segundo y la real, de 5 a 7.

Pruebas nuevas: `pruebas/intensidad.cjs` (la agitación crece), `pruebas/extremos.cjs` (notas ajenas y enlaces vetados en la curva que suena) y `pruebas/rapida.cjs` (gramática de todas las formas). `Prueba a ciegas 3.html` es anterior a estos cambios.

## Física y matemática de la melodía

La nota completa, con fuentes, está en `Investigacion hindustanica/Fisica y matematica de la melodia.md`.

**Qué se cambió**

- La mukhda deja de ocupar más de la mitad del tiempo cantado. En ektaal entra 2 matras antes del sam, no 4; con tala ligero vuelve cada 1 a 4 ciclos.
- La mayoría de las frases y carreras viven cerca de la nota-meta (`zona`), y esa nota se alarga dentro de la frase (`foco`). El Sa agudo recibe más tiempo.
- En la cuerda pulsada la cima de la frase llega tarde, y los vaivenes de la veena son más lentos.
- Un gesto melódico que llega tarde se retrasa; ya no se comprime en milisegundos (`llega`).
- En voz y flauta, el agudo suena 2 dB más fuerte por octava.

**Qué encontró Astra.** Tres errores: en un ciclo sin mukhda, un gesto del usuario podía cambiar hasta 1,3 s ya sonados; la nota-meta se quedaba puesta en frases ajenas; y la zona admitía giros inalcanzables. Los tres están corregidos. `pruebas/causal.cjs` vigila el primero: fallaban 63 de 658 gestos en dos ragas y ahora ninguno.

**Resultado.** 50 % es no poder distinguir. Mismas semillas para las dos versiones.

| Tramo | Antes | Ahora | Semillas |
| --- | --- | --- | --- |
| Último tercio del khayal | 82 % | 73 % | 5 (80, 80, 80, 85, 84 → 73, 73, 66, 82, 71) |
| Parte con tabla | 76 % | 75 % | 2 |
| Alap | 61 % | 58 % | 2 |
| Jor de la veena | 90 % | 89 % | 4 |

Solo el último tercio mejora con claridad; lo demás cabe en el margen. El medidor descarta muchas ventanas agudas; al incluirlas la ventaja se mantuvo (82 → 75 %, con semillas distintas y antes del último retoque). Las reglas se ajustaron mirando estas mismas grabaciones: no hay un control independiente.

## La forma del golpe y la mano derecha

La nota completa está en `Investigacion hindustanica/La forma del golpe y la mano derecha.md`.

**La pieza que faltaba: el ritmo de la mano derecha.** Nāda pulsaba la veena rápida casi a intervalos iguales y dejaba vacíos entre notas. Las reales alternan figuras desiguales y llenan los huecos con la cuerda del pulso (jod) y las agudas (chikari).

**Qué se cambió**

- Figuras de la mano derecha, jod y chikari en el jor y en el chautal, con pequeñas variaciones de tiempo.
- El golpe cambia de forma con la fuerza: fuerte es más brillante y cae antes.
- El dhrupad ya no acaba en el jhala: sigue con pakhawaj y una composición en chautal, con el tema dicho al doble, al triple y al cuádruple.
- La tanpura baja en las partes rápidas, porque tapaba los silencios entre golpes.
- **Fallo antiguo corregido en todas las formas:** el adorno de la nota anterior podía invadir el sam. La melodía tardaba más de 100 ms en alcanzar su nota en 125 de 1.100 llegadas del khayal; ahora en 1 de 1.085.

**Qué encontró Astra.** El pakhawaj parecía tener tres manos, el tihai llegaba a tiempo pero desafinado, el chikari del jhala chocaba con la melodía y el chautal se parecía demasiado a un khayal. Todo está corregido y medido en 27 dhrupads: 0 choques entre 27.583 golpes, 0 de 488 llegadas tarde y carreras del 12 % del tiempo cantado.

**Resultado de la veena**

| Medida | Antes | Jor ahora | Chautal ahora | Reales |
| --- | --- | --- | --- | --- |
| Regularidad del pulso, solo golpes claros | 0,44–0,48 | 0,15–0,20 | 0,24–0,28 | 0,10–0,26 |
| Rasgos fuera del rango real, de 32 | 6–7 | 1–2 | 3–4 | 2 en el trozo reservado |
| Medidor antiguo de altura, distinguible | 83–92 % | 89–93 % | 92–97 % | 79–90 % entre dos reales |

El medidor antiguo **no mejora**. Tampoco puede hacerlo mucho: distingue dos veenas reales entre sí un 84 % de media, así que el 50 % era una meta equivocada. El suelo entre reales es 74 % con tabla, 70 % en el final del khayal y 47 % en el alap; Nāda está en 76, 71 y 62 %. Además, dos de los tres tramos «rápidos» de referencia contienen un tambor.

**Lo que queda.** La sonoridad tiembla menos que en las reales y el chautal es la parte menos lograda. El auditor marca un error en 1 de 216 piezas de prueba (Malkauns contemplativa, Ma pesa menos que Dha). También aparece con el código anterior y la misma semilla. La app prueba hasta ocho piezas y se queda con la mejor.

## Lo que todavía la delata

- **Sarangi y voz** son poco creíbles.
- **Nadie la ha escuchado.** Ningún modelo puede oírla y ningún músico la ha evaluado, así que no se puede afirmar que pase por una grabación.

Lo mejor sería que también hiciera la prueba a ciegas alguien que conozca el raga.

Fuentes y medidas: [Como suena de verdad](<../Investigacion hindustanica/Como suena de verdad - medidas y fuentes.md>).

# Primera versión

24 de diciembre de 2026. Claude propuso y construyó; Astra 6.3 (`gpt-6.3-astra`, desde Codex) criticó el diseño en dos rondas y revisó el código en una tercera.

## Dónde chocamos

| Tema | Claude proponía | Astra objetó | Quedó |
| --- | --- | --- | --- |
| Forma | Una estructura única: alap, jor, jhala, gat | Mezcla tradiciones distintas | Tres formas: contemplativa, instrumental y khayal |
| Melodía | Grafo de notas permitidas | No distingue Bhoopali de Deshkar, que comparten notas | Giros con función y memoria por capítulos |
| Electrónica | Pad en Sa, Pa y Ma | Ma es ajena a Yaman y Pa a Malkauns | Sin acordes: resuena la tanpura, la melodía y cuerdas simpáticas del raga |
| Ragas | Añadir Marwa | No lo había incluido; lo aceptó | Ocho ragas. En Marwa la tanpura lleva Dha |
| Cierre de frase | Volver siempre a Sa | Arruina Marwa | Cada capítulo reposa en su propia nota |
| Validador | Porcentajes por nota | Inventar cuotas es peligroso | Solo órdenes de peso, y umbrales de escucha como avisos |
| Cuerpo | Guiar con A, U y M | No convertirlos en efectos fisiológicos | Modos Escuchar y Cantar, atribuidos y sin promesas |

## Lo que Astra encontró al revisar

Señaló ocho puntos. Se corrigieron siete: reposo descendente en Pa en Bhoopali, gracias perdidas al unir giros, enlaces entre frases sin auditar, tihais comparados solo por duración, khali de ektaal sin revisar, el texto de «Silencio» y la receta sin timbre ni mezcla. El octavo, que el MIDI escriba Sa como Do, es deliberado.

## Qué sale de una fuente y qué es nuestro

- **De fuentes:** notas, reposos, notas débiles y frases características, sobre todo de [Parrikar](https://www.parrikar.org/hindustani/) y [Rāga Junglism](https://ragajunglism.org/), y tu investigación de la carpeta.
- **Nuestro:** muchos giros cortos, duraciones, velocidad del andolan, proporción de las partes, sonido electrónico y umbrales de los avisos.
- **Sin comprobar:** ningún músico lo ha evaluado, y ninguno de los dos modelos puede oírlo.

## Para modificarla

Los ragas están en `src/ragas.js`; la pronunciación, en `src/interprete.js`; los instrumentos, en `src/fisica.js` y `src/solista.js`. Tras cambiar algo:

- `node construir.cjs` genera de nuevo el HTML de la carpeta principal.
- `bash pruebas/todo.sh` compone, audita e interpreta 432 piezas.
- `node pruebas/causal.cjs` comprueba que un gesto antes de un sam sin mukhda no cambia lo ya sonado.
- `prueba ciega/forma/` guarda los guiones de la forma del golpe, el pulso y las manos del pakhawaj.
- `prueba ciega/leyes/` guarda los guiones de medida física y matemática.
- `node pruebas/negativas.cjs` rompe piezas a propósito y comprueba que el auditor lo nota.
- `node pruebas/adornos.cjs` comprueba que ningún adorno contradice su raga.
- `node pruebas/capas.cjs sitar` mide niveles y afinación de un instrumento.
- `node pruebas/numerica.cjs Marwa,Yaman` busca fallos numéricos en todas las formas.
- `node pruebas/app.cjs <carpeta> a` prueba la app en Chrome (partes `a`, `b`, `c` y `wav`); necesita Playwright.

## Ronda 15: de página web a app de Windows (25 de diciembre de 2026)

Astra y Claude acordaron:

- Maestros pasa a ser la pantalla principal y Componer, la segunda. «Conversa con la música» se quita; las recetas antiguas siguen sonando igual.
- La grabación original es lo primero. El instrumento suena en su lugar, en el mismo instante, y nunca a la vez.
- La altura no se ajusta a la escala. Lo dudoso se dibuja con puntos y se puede corregir a mano, sin perder la medida.
- El material de AUTRIM se enlaza, no se copia.

La app y sus medidas están en `../Nada - app/LEEME.md`.

## Ronda 16: componer con el corpus (versión 7, 25 de diciembre de 2026)

Seis agentes y Astra trabajaron sobre 88 vídeos de canto de AUTRIM. Otros 23, de Jayateerth Mevundi, Mashkoor Ali Khan y Veena Sahasrabuddhe, quedaron reservados para el examen final. Todo está en `Laboratorio/Nada-composicion`.

### Qué cambió

- **Pantalla.** Melodía dibujada, explicación en vivo, cambios por frase o por parte, bloqueo, deshacer, versiones y piezas desde 5 minutos.
- **Ragas.** De 9 a 21. Marwa y Bhairav corregidos. Kamod pasa a primera hora de la noche. La afinación especial de Marwa se quitó: salía de una grabación de Puriya.
- **Forma.** Pulso que nunca frena, silencios más cortos, menos carreras, alap breve que ya sube, drut que empieza abajo. En chautal se quitaron las carreras escritas.
- **Alap.** La nota-meta manda menos. Cuando no cabe ninguna frase, se elige la menos alejada del registro y no una al azar (lo encontró Astra).
- **Pronunciación.** Subidas más rápidas, notas quietas más largas, más notas ligadas. El centro de cada nota sale de medir a ocho intérpretes.
- **Recetas antiguas.** `src/v6.js` guarda el compositor anterior, congelado. 72 recetas dieron la misma partitura y la misma interpretación.

### Resultado

Distancia a lo humano: menos es mejor. Semillas nuevas, los nueve ragas con historia, khayal.

| | Versión 6 | Versión 7 | Humanos entre sí |
|---|---|---|---|
| Melodía (A) | 1,84 | 1,41 | 1,12 |
| Curva y tiempo (B) | 1,87 | 1,61 | 1,20 |
| Raga reconocido el primero (C) | 81 % | 90 % | 89 % |
| Copias de grabaciones | 0 | 0 | |

- Frente a los tres intérpretes reservados salen las mismas distancias (humanos entre sí: 1,10 y 1,19). La mejora emparejada es 0,43 [0,30, 0,54] en A y 0,26 [0,17, 0,33] en B.
- **La reserva no era del todo ciega.** Dos agentes vieron medianas que la incluían antes de saber que estaba apartada. Rehicieron las tablas sin ella y apenas cambiaron.
- **Un clasificador todavía separa a Nāda de lo real 99 de cada 100 veces** por la curva y el tiempo, y 78 de cada 100 por la melodía. No se confunde con una grabación.
- En los 12 ragas nuevos el raga sale el primero el 89 % de las veces. Los más flojos son Bageshri (50 %, se confunde con Abhogi) y Darbari (58 %).

### Qué se probó y quedó fuera

- **Familias de taans con alankar y katav (Astra, cuatro intentos).** La repetición de motivos no subió: 10,1 → 9,2 %.
- **Bandish persistente.** Neutra o algo peor en melodía. Está en `integra/bandish.py`.
- **Correcciones de Todi y Yaman.** Sin mejora clara.
- **Afinar más alto al subir y más bajo al bajar.** AUTRIM lo describe, pero no se confirma en los vídeos: −2,3 y +1,6 cents, por debajo del margen. El desplazamiento se redujo de 3 a 1 cent.
- **Afinación propia de cada raga.** No se sostiene en conjunto (p = 0,23).

### Qué queda lejos

- El dhrupad: alap 1,87 / 2,96 y chautal 2,40 / 2,90. Solo hay un cantante de referencia.
- La parte lenta de la forma instrumental empeoró algo: 1,58 → 1,72 en melodía y 1,87 → 2,04 en curva.
- El movimiento dentro de la nota, la entrada de la frase desde lejos y la variedad de frases.
- En Madhuvanti, AUTRIM anota también Ni komal; nuestras fuentes, solo Ni natural.
- Nadie con oído entrenado lo ha escuchado.

### Decisiones sobre las pruebas

- `intensidad.cjs` pedía que el final del khayal creciera 1,4 veces; ahora pide 1,3. Era un umbral nuestro, y con menos carreras la app se acerca más a las grabaciones.
- `adornos.cjs` y `extremos.cjs` aceptan el roce escrito en el léxico, como el de Ma sobre ga en Darbari.
- `juez.py --contra` resta la segunda carpeta menos la primera: en A y B, positivo significa que gana la primera.

## Ronda 17: dhrupad cantado, gat lento y distinguir ragas (versión 8, 25 de diciembre de 2026)

### Qué cambió

Distancia a lo humano, menos es mejor. Son las cifras de la comprobación de Claude, con semillas que Astra no había usado.

| Tramo | Medida | Versión 7 | Versión 8 |
|---|---|---|---|
| Dhrupad cantado, alap | curva | 2,93 | 2,30 |
| Dhrupad cantado, chautal | curva | 2,94 | 2,29 |
| Instrumental, parte lenta | melodía | 1,68 | 1,54 |
| Instrumental, parte lenta | curva | 2,04 | 1,95 |

- **Dhrupad con voz (Astra).** Menos adornos automáticos, gamak solo en algunas frases y menos cortes. La melodía no cambia. En Bhairav la curva empeora. La veena suena igual. Referencia: un solo cantante.
- **Gat lento (Astra).** El estribillo dura unos segundos, no un número fijo de tiempos, y los descansos son más cortos. Se mide interpretado con voz y contra canto: no dice nada del sonido del sitar.
- **Distinguir ragas.** Pantalla nueva en Componer, `src/pares.js`: Bhoopali y Deshkar, Marwa y Puriya, Todi y Multani. Fragmentos nuevos con el mismo Sa, la misma tanpura y el mismo instrumento. La idea sale de indianclassicalmusic.com y de Rohrmeier y Widdess (2017), del que solo se leyó parte del resumen. No se ha probado con personas.
- **Recetas de la versión 7.** Suenan igual: `src/motor.js` apaga los cambios nuevos. 168 de 168 idénticas, 112 con cambios. Las de la 6, 36 de 36.

### Qué se probó y quedó fuera

- **Khayal lento con entradas desde más lejos (Astra).** La curva mejora 0,20, pero la melodía pierde 0,12. Está en `PF.entradaK` y `PF.respiraK`, apagado.
- **Cuatro cambios de ragas sacados de indianclassicalmusic.com:**
  - Yaman, subir evitando Sa y Pa: neutro en el juez (−0,03 y −0,02). Con el mismo medidor, Pa aparece en el 39 % de las llegadas a Dha en Nāda y en el 14 y 18 % en dos vídeos con muy pocos casos. El arreglo lo deja en 30 %.
  - Multani, re con roce de Sa: 1 de 16 veces en los vídeos. No se sostiene.
  - Jaunpuri, Dha oscilada: la curva pierde 0,07.
  - Kamod, reposo en Re: la melodía pierde 0,10.
  - Son 8 semillas de un solo raga cada vez: sirven para no aceptarlos, no para darlos por falsos.

El estudio de esa web está en `Laboratorio/Nada-composicion/icm`. Vale como testimonio de una intérprete profesional apoyado en manuales, no como investigación.

### Pendiente

- Khayal lento: ganar la entrada desde lejos sin perder melodía.
- Bageshri y Darbari se siguen reconociendo poco.
- Auditor independiente del compositor, tihai que resuelve antes del estribillo y juego 3 contra 2 (propuestas de Astra).
- Comprobar con personas si «Distinguir ragas» enseña algo.

## Ronda 18: nacer, sostener y disolver (25 de diciembre de 2026)

La idea es de la persona que encargó Nāda: los ragas como formas que parten de tres sonidos, uno de creación, otro de propagación y otro de destrucción. Todo está en `Laboratorio/Nada-composicion/tres-sonidos`; el informe de Astra, en `ASTRA.md`.

### Qué hay detrás

- **Tradición.** Existen A-U-M en la Mandukya Upanishad, la tríada creación, conservación y disolución, y graha, amsha y nyasa: nota inicial, principal y final. Astra no encontró ninguna teoría comprobada que derive los ragas indostánicos de tres sonidos.
- **Hipótesis nuestra, comprobable.** Cada nota nace, se sostiene y se disuelve, y cada fase puede tener su propia forma.
- **Prueba con 17.052 notas largas de canto.** Entre dos cantantes distintos del mismo raga, la manera de nacer una nota se parece más que entre ragas distintos (p = 0,010). En sostener (p = 0,13) y disolver (p = 0,06) no queda demostrado. Son 63 pares y tres pruebas; no se aplicó corrección por hacer varias.

### Qué delataba el sonido

- **Tanpura demasiado fuerte, en todos los instrumentos.** Cuando la voz calla en el alap, el sonido baja 17,3 dB de mediana en 71 vídeos. En Nāda bajaba unos 10; ahora, entre 16 y 17.
- **Golpes de veena demasiado iguales.** La variedad de brillo, caída y temblor era entre la mitad y un tercio de la real. Ahora cada golpe tiene su brillo, su temblor y su caída, recuerda algo del anterior, y cada armónico tiembla por su cuenta.

Distancia de la veena a las grabaciones reales, con ragas y semillas no usados para ajustar. Menos es mejor:

| Fase | Pasajes usados al ajustar | Pasajes nuevos |
|---|---|---|
| Nacer | 1,20 → 0,85 | 1,10 → 0,88 |
| Sostener | 1,34 → 1,00 | 1,10 → 0,95 |
| Disolver | 1,38 → 0,96 | 0,92 → 0,71 |

- Un clasificador separaba grupos de 12 golpes reales y de Nāda el 100 % de las veces; ahora, el 85 %. 50 % sería no distinguirlos.
- Las distancias entre veenas reales (1,4 a 1,7) son mayores porque las grabaciones difieren mucho. **Quedar por debajo no significa ser indistinguible.**
- Solo hay tres archivos de veena, con cuatro interpretaciones. Los pasajes nuevos son de esas mismas grabaciones.

### El juez de siempre, ahora desde el audio

El juez de las rondas 16 y 17 miraba la curva calculada, sin el temblor que añade el sintetizador. `juez_audio.py` mide el sonido con el mismo programa que los vídeos. En la voz, el resultado apenas cambia: la curva de Nāda se separa el 98 % de las veces y la melodía el 92 %. Un cantante real se separa del resto el 91 y el 72 %. Lo que más la delata son frases largas, con muchas notas y pocos silencios, y deslizamientos lentos.

### Errores corregidos por el camino

- Una primera versión del temblor inyectaba energía en la cuerda: sonaba 14 dB más fuerte, saturaba y daba mejoras falsas. Se descartó. `nivel.py` vigila ahora el nivel y la saturación.
- `modos` cambia lo que se oye de cada armónico, no la cuerda.

### Qué no cambia

- Las notas de las piezas guardadas son las mismas. Suenan con la tanpura más baja y, en veena, con golpes más variados.
- Maestros suena igual, muestra a muestra, con veena, sarangi y bansuri.

### Pendiente

- Frases más cortas y silencios más frecuentes en voz, medidos desde el audio.
- Bansuri, sitar y tabla: faltan grabaciones a solas para comparar.
- La voz artificial, sin vocales que cambien ni palabras, está muy lejos. La veena es la que más posibilidades tiene.
- Una prueba a ciegas con personas. Ningún programa puede sustituirla.

## Ronda 19: frases y silencios de la voz (25 de diciembre de 2026)

Versión 9. Informe de Astra: `Laboratorio/Nada-composicion/tres-sonidos/ASTRA-frases.md`.

### Causa

- **Las frases escritas ya medían casi lo mismo que las reales.** El sarangi que hace eco a la voz tapaba los silencios. En el 88 % de los huecos se estiraba hasta casi tocar la frase siguiente. El medidor lo tomaba por voz.
- **La voz entraba en la nota demasiado deprisa.** El deslizamiento desde abajo ocurría cuando aún apenas se oía. La curva de AUTRIM, independiente de la nuestra, confirma que las entradas reales son continuas, casi siempre desde abajo, y tardan unos 0,40 s.

### Cambios

- `sangat` en `interprete.js`: el sarangi sigue unas frases sí y otras no, responde en algunos huecos y calla antes de que vuelva la voz. Suena unos 5 dB más bajo. Que cubra respiraciones es auténtico según las fuentes; las proporciones exactas son estimación nuestra.
- `entradaV`, solo en el bada khayal cantado: la voz ya viene subiendo cuando se empieza a oír, a unos 10 semitonos por segundo. El origen sale siempre de las notas que el raga permite.

### Resultado, medido en el audio

Semillas n5 y n6, no usadas para ajustar, con los mismos nueve ragas:

| Rasgo | Real | Versión 8 | Versión 9 |
|---|---|---|---|
| Duración de frase (log2 s) | 1,19 | 2,00 y 2,08 | 1,03 y 1,23 |
| Parte del tiempo que suena | 0,75 | 0,84 y 0,85 | 0,71 y 0,73 |
| Notas por frase (log2) | 2,01 | 2,54 y 2,52 | 2,11 y 2,12 |
| Entrada desde lejos (semitonos) | 2,62 | 0,99 y 1,10 | 1,47 y 1,37 |
| La melodía se separa de los cantantes | 74–75 % | 85 y 87 % | 69 y 75 % |
| La curva se separa de los cantantes | 92–93 % | 99 y 99 % | 98 y 99 % |

Las pausas quedan algo largas: unos 0,97 s frente a 0,81. En la versión 8 eran cortas.

Control contra una mejora falsa por esconder el sarangi: en los silencios el sonido baja 9,4 dB en Nāda y 10,1 en 39 vídeos.

### Lo que no funcionó

- Dejar la voz quieta abajo antes de subir: el medidor cuenta esa espera como otra nota y la entrada no mejora.
- Quitar el sarangi del todo: las frases quedan demasiado cortas, y los vídeos también llevan acompañante.

### Compatibilidad

Las recetas de las versiones 6, 7 y 8 suenan como en la entrega anterior: 36 de 36, 168 de 168 y 168 de 168.

### Pendiente

- **La curva sigue delatando a la voz.** Desliza menos tiempo (0,47 frente a 0,59) y sus deslizamientos rápidos son más lentos.
- La entrada escrita ya iguala a la real; en el audio llega a poco más de la mitad.
- Voz sin palabras, y sin prueba a ciegas con personas.

## Ronda 20: deslizamientos de la voz (25 de diciembre de 2026)

Versión 10. Informe de Astra: `Laboratorio/Nada-composicion/tres-sonidos/ASTRA-deslizamientos.md`.

### Causa

- El sintetizador conserva casi todo lo que se le escribe: alrededor del 97 % de cada gesto. El 92 % de lo que faltaba no estaba escrito.
- Faltaban sobre todo gestos pequeños, de 60 a 150 cents, y eran algo más lentos que los reales. La curva de AUTRIM confirma los valores reales.

### Cambio

`deslizaV`, solo en el bada khayal cantado: el gamak nace de la llegada a la nota, con khatka cuando las cuatro notas son del raga, y se posa entre vuelta y vuelta. Las ligaduras son más cortas.

### Resultado, medido en el audio

Semillas p1 y p2, no usadas para ajustar, nueve ragas:

| Rasgo | Real | Versión 9 | Versión 10 |
|---|---|---|---|
| Deslizamientos por segundo | 3,12 | 2,46 y 2,44 | 2,98 y 3,04 |
| Duración de cada uno | 0,11 s | 0,13 y 0,13 | 0,11 y 0,11 |
| Los más rápidos (cents por segundo) | 4737 | 3715 y 3877 | 4317 y 4510 |
| Parte del tiempo en movimiento | 0,59 | 0,47 y 0,46 | 0,50 y 0,50 |
| La curva se separa de los cantantes | 91–92 % | 98 y 99 % | 97 y 96 % |
| La melodía se separa de los cantantes | 73–76 % | 65 y 74 % | 66 y 81 % |
| Notas ajenas de más de 0,25 s, por cada 100 | 0,7 | 1,4 y 1,9 | 1,6 y 2,9 |

- **Lo que empeora.** El medidor oye algunas notas ajenas más. En la curva escrita no aumentan: 0,6 por cada 100, frente a 0,9 en la 9. Son gestos rápidos que en el audio se leen como una nota intermedia. En una de las dos semillas la melodía se separa algo más.
- **Lo que no llega.** Hay pocos deslizamientos largos, de más de 450 cents: 0,2 por segundo, frente a 0,3.

### Lo que no funcionó

- Poner los adornos en mitad de la nota: la parten en dos y la melodía suena a nota repetida (la separación sube de 69 a 89 %).
- Oscilar sin posarse: duplica las notas ajenas largas.
- Adornar la salida de la nota y alargar los descansos: neutro o peor.

### Un fallo de las pruebas

El disco C se llenó con los audios de prueba. Sin espacio, Windows se quedó sin memoria y varias medidas salieron vacías. Se repitieron todas. Los audios se borran ahora en cuanto están medidos.

### Compatibilidad

Las recetas de las versiones 6 a 9 suenan como en la entrega anterior: 36 de 36 y 168 de 168 en cada una de las otras tres.

## Ronda 21: la voz cambia de vocal (25 de diciembre de 2026)

Versión 11. Informes de Astra: `Laboratorio/Nada-composicion/tres-sonidos/ASTRA-vocales.md` y `ASTRA-revision-v11.md`.

### Lo que se encontró

- **El sarangi tapaba la voz.** En la mezcla sonaba entre 5 y 7 dB más fuerte que ella. Solo el 66 % de lo que el medidor oía coincidía con la melodía escrita.
- **La voz era siempre la misma «a».** Cinco resonancias fijas. En los cantantes cada banda del color varía entre 4 y 5 dB; en Nāda, unos 3.
- **Le faltaban agudos.** Por encima de 3 kHz quedaba más de 20 dB por debajo de los cantantes.

### Cómo se midió

`tres-sonidos/color.py` sigue cada armónico de la voz con la altura ya conocida y resta el fondo, medido entre armónico y armónico. 99 vídeos de 11 cantantes, sin el dhrupad. `color_juez.py` compara.

### Cambio

- Vocales a, ʌ, e, i, o, u, con resonancias que se mueven, y cierres suaves m, n, l, r. No forman palabras. En el alap y en las carreras domina la «a»; la frase que vuelve lleva las mismas sílabas.
- Glotis de cierre brusco (Rosenberg, 1971) y corrección de las resonancias altas (Fant, 1960).
- La voz sube unos 12 dB y el sarangi baja unos 8.
- Los valores de las vocales son los habituales de la fonética, ajustados al color medio. Cada cuánto cambia la sílaba es una estimación propia: no se encontró ninguna medida publicada para el bada khayal.

### Resultado, medido en el audio

Semillas que no se usaron para ajustar, nueve ragas:

| Rasgo | Cantantes | Versión 10 | Versión 11 |
|---|---|---|---|
| Lo oído coincide con la melodía escrita (a menos de 50 cents) | — | 65,6 % | 97,2 y 98,3 % |
| Cambio de color en 2 s | 4,2 dB | 3,2 dB | 3,7 dB |
| Los cambios grandes en 2 s | 7,4 dB | 5,6 dB | 7,3 dB |
| Distancia del color al promedio de cantantes | 0,96 entre ellos | 1,12 | 0,88 |
| Notas ajenas de más de 0,25 s, por cada 100 | 0,7 | 2,4 | 1,4 y 1,3 |
| La curva se separa de los cantantes | 91–93 % | 97 % | 93 y 93 % |
| La melodía se separa de los cantantes | 72–74 % | 77 % | 86 y 88 % |

- **La entrada de frase** ya no está entre lo que más delata. Buena parte de aquel fallo era el sarangi.
- **La melodía se separa más.** La partitura no ha cambiado: ahora se oye entera. Repite demasiado la nota principal, va mucho a la nota vecina y acaba siempre en la nota más larga. Es el siguiente trabajo.
- **Todavía se distingue.** Un clasificador separa cualquier pieza de los cantantes por el color. También separa a un cantante de los demás el 96 % de las veces, así que ese número dice poco. Lo que más queda: sobra energía en 2,6 kHz y falta en 1,6 y 3,9 kHz.

### Aviso sobre las rondas 19 y 20

Sus medidas en el audio incluían el sarangi que tapaba la voz. Las cifras de aquella mezcla son correctas, pero parte de lo atribuido a la voz era del acompañante.

### Fallos encontrados por el camino

- Astra vio que dos nombres iguales impedían arrancar la app. Corregido antes de entregar.
- Al saltar a otro punto sonaba un chasquido. Venía de versiones anteriores. Corregido.
- Pendiente y antiguo: si saltas a los últimos 0,3 s de una frase, ese final no suena.

### Compatibilidad

Las recetas de las versiones 6 a 10 se interpretan igual. El audio de la 9 y la 10 es idéntico, muestra a muestra, en cinco piezas de cada una.
