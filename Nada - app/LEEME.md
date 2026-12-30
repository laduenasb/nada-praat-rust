# Nāda para Windows

Abre una grabación, dibuja su melodía mientras suena, saca las notas y la toca con otro instrumento. No necesita internet ni permisos de administrador.

- **Portátil:** `Nada - Estudio/nada.exe`, con los 85 ragas ya cargados. Sus datos están en `Nada - Estudio/Datos`.
- **Instalador:** `Nada-Instalador-Estudio.exe`. Instala la misma app con la biblioteca vacía; usa «Importar carpeta de ragas».
- Para aprender a usarla, empieza por `Nada - Guía de estudio.md`, en la carpeta principal.

**Maestros** es la pantalla principal y sigue la forma de *Music in Motion*. **Componer** es la Nāda anterior, sin «Conversa con la música».

## De dónde sale cada cosa

| Tipo | Qué incluye |
|---|---|
| Fuente original | Fichas de AUTRIM: intérprete, tala, forma, hora, notas del raga y marcas de tiempo |
| Lectura de la imagen | Curva verde, sam, khali y tali: leídos por programa del vídeo de AUTRIM |
| Medida de la app | Altura, línea continua o puntos, notas, cents y candidatos a Sa |
| Pregunta pedagógica | Textos de «Para escuchar». Escritos para esta app, no son citas ni resultados |

## Qué precisión tiene

### Con altura conocida: 12 mezclas sintéticas, Sa dado

| Qué | Resultado |
|---|---|
| Línea continua a menos de 50 cents | 96,7 % (media por pieza); 97,1 % (contando cuadros) |
| Línea continua a menos de 20 cents | 93,3 % |
| Melodía que cubre la línea continua | 62,6 % |
| Todo lo dibujado, puntos incluidos, a menos de 50 cents | 89,5 % |

Es la única prueba en la que se conoce la verdad, y las mezclas son artificiales.

### Frente a la curva de AUTRIM: 111 vídeos de canto, 10,2 horas comparadas

Cifras de las medidas antiguas, cuando la segunda opinión era de PRAAT. La portátil trae ya las nuevas: ver «La app entregada, de punta a punta».

| Qué | A 50 cents o menos |
|---|---|
| Todo lo dibujado | 98,4 % |
| Línea continua | 99,2 % |
| Puntos: el segundo medidor no confirma | 95,4 % |
| Puntos: el segundo medidor da otra altura | 87,8 % |
| Notas quietas / movimiento rápido | 99,1 % / 97,4 % |

- **Es acuerdo, no precisión.** Las dos lecturas pueden fallar juntas. AUTRIM también usó PRAAT, pero sobre la pista aislada de la voz; Nāda parte de la mezcla.
- Nāda no dibuja nada en el 7,3 % de lo que dibuja AUTRIM. Lo da en línea continua y coincide en el 79,1 %.
- Errores de octava: 0,5 %. Se concentran en Uday Bhawalkar (2,3 %), sobre todo en Miyan ki malhar (5,7 %).
- Diferencia mediana: 2,7 cents. La imagen permite leer unos 5 o 6 cents por píxel.
- AUTRIM también falla. En Maru bihag, de 2:00 a 3:00, su dibujo va un semitono por debajo del sonido.

### Búsqueda automática de Sa

| 111 vídeos, a 50 cents o menos | Antes | Ahora | Ahora, con intérpretes no vistos |
|---|---|---|---|
| Sin decir el raga (octava incluida) | 93 | 108 | no medido |
| Sin decir el raga (sin contar la octava) | 100 | 108 | 105 |
| Con el raga (sin contar la octava) | 108 | 111 | 109 |

- La última columna es la cifra honrada: las otras se calcularon con los mismos vídeos del ajuste. Arregla 7 y estropea 2, así que la mejora en la nota no es estadísticamente concluyente. La de la octava sí es clara.
- Sin el raga siguen fallando Jogkauns, Kedar y Nat bhairav. El Sa correcto estuvo siempre entre los dos primeros candidatos.
- En las 12 sintéticas acierta 9; antes, 8.
- La confusión con Ma explicaba 4 de los 11 fallos de nota. Otros 4 eran con Pa y 3 con Ga.
- En los vídeos de AUTRIM la app usa el Sa que hace encajar la curva dibujada con el sonido, y lo dice.

## Nāda ya no usa PRAAT

Hasta el 25 de diciembre de 2026 la segunda opinión sobre la altura la daba `Praat.exe`, ejecutado aparte. Ahora la da `src/segunda.rs`, código propio.

- **Método.** Suma de subarmónicos, según el artículo de D. J. Hermes (1988), con tres ventanas de 32, 48 y 64 ms. Calla si las tres no coinciden en 50 cents, si la altura explica poco del sonido o si la onda no se repite a ese ritmo. Esta última comprobación es la idea que mejor se adaptó de PRAAT: la autocorrelación corregida de P. Boersma (1993). No se copió código.
- **Comprobación.** Mismo medidor principal, mismo Sa. Se ajustó con 10 vídeos y se comprobó con otros 102 (`pruebas/segunda.py`):

| | Medidor propio | PRAAT |
|---|---|---|
| Melodía que confirma | 83,4 % | 79,8 % |
| Acuerdo con AUTRIM en lo confirmado | 99,14 % | 98,97 % |
| Errores del medidor principal que da por buenos | 44,4 % | 50,5 % |
| Banco sintético: melodía que confirma | 62,6 % | 59,7 % |
| Banco sintético: acierto | 96,97 % | 96,64 % |

- En los vídeos las dos primeras diferencias son claras (intervalo del 95 %: de +2,9 a +4,2 y de +0,09 a +0,24). En las 12 mezclas sintéticas no lo son.
- **Límite.** Por debajo de unos 100 Hz puede callar aunque la nota esté.
- **Medidas anteriores.** Las 111 grabaciones de la portátil ya están medidas con el medidor propio. Si otra biblioteca conserva medidas hechas con PRAAT, se siguen leyendo igual y las correcciones valen.
- PRAAT queda solo en el laboratorio, como regla de comparación.
- PRAAT se quedó parado al arrancar varias veces durante las pruebas, con el disco lleno y sin memoria. Ese fallo ya no puede afectar a la app.

### La app entregada, de punta a punta

Medida el 25 de diciembre con el ejecutable de la portátil, en 102 vídeos no usados para ajustar el segundo medidor (`pruebas/entregada.py`):

| | Ahora | Con PRAAT |
|---|---|---|
| Notas firmes: parte de la melodía | 83,3 % | 79,8 % |
| Notas firmes: a menos de 50 cents de AUTRIM | 99,23 % | 98,97 % |
| Notas firmes: octava equivocada | 0,08 % | 0,25 % |
| Todo lo dibujado, con lo dudoso: parte de la melodía | 93,6 % | 92,8 % |
| Todo lo dibujado, con lo dudoso: a menos de 50 cents | 98,11 % | 98,15 % |

La diferencia de la última fila no es concluyente. En las 12 mezclas de notas conocidas lo firme acierta el 97,3 %, frente al 96,6 %; tampoco es concluyente.

### Octavas graves

Una voz de dhrupad muy redonda (Uday Bhawalkar) se leía a veces una octava por debajo. Si la nota fuera de verdad la grave, sonarían también sus armónicos 3, 5 y 7. Nāda sube la nota cuando faltan (16 dB menos que los pares) y además las notas de los 3 segundos de alrededor están casi una octava más arriba. La deja como dudosa, nunca como firme. Código: `octavas_graves` en `src/medidor.rs`.

| 111 vídeos, notas firmes | Antes | Ahora |
|---|---|---|
| Octava equivocada, todos | 0,175 % | 0,084 % |
| Octava equivocada, Bhawalkar | 0,84 % | 0,32 % |
| Octava equivocada, los otros diez cantantes | 0,038 % | 0,036 % |

- De los cuadros cambiados que se pueden comparar, 3.252 pasan a coincidir con AUTRIM y 39 dejan de hacerlo. Otros 757 caen donde AUTRIM no dibuja nada: no se sabe si aciertan.
- **Límite.** Los umbrales se eligieron con estos mismos vídeos y casi toda la mejora es de un solo cantante. No está probado con otras voces graves ni con instrumentos reales.

### Correcciones del medidor principal

Propuestas por Astra y comprobadas en 89 vídeos de otros intérpretes. Informe: `Laboratorio/Nada-medidor-astra`.

- Los saltos de octava breves que van y vuelven se corrigen si el segundo medidor lo apoya. Quedan como dudosos, nunca como firmes. En validación hay 131 cuadros menos con error de octava, de 3.921.
- Si indicas el Sa a mano, la app ya no lo sube una octava por su cuenta cuando la melodía es muy aguda.

## Laboratorio de sonido

Tercera pantalla, junto a Maestros y Componer. Hace con cualquier sonido lo que se suele hacer en PRAAT, con código propio (`src/voz.rs`, `src/sonido.rs`, `ui/sonido.*`).

- Abre un audio, graba con el micrófono o trae una grabación de Maestros. Trabaja con los primeros 20 minutos.
- Muestra la onda, el espectrograma, la altura, el volumen, los formantes y los pulsos.
- Mide el trozo elegido: altura, volumen, formantes F1 a F4, armónicos frente a ruido, jitter, shimmer y cortes. Dibuja el espectro medio.
- Pone etiquetas y las guarda como TextGrid. Guarda también curvas y medidas (CSV), imagen (PNG) y audio (WAV).
- Mide varios archivos de una vez y guarda la tabla.

Con señales de valor conocido, el error de Nāda y el de PRAAT son del mismo orden. Tabla en `Laboratorio/Nada-laboratorio-astra/RESUMEN.md`.

| | Nāda | PRAAT |
|---|---|---|
| Altura de un tono de 220,3 Hz | error menor de 0,001 Hz | igual |
| Altura en un barrido de 150 Hz por segundo | 0,004 a 0,006 Hz | 0,001 a 0,002 Hz |
| Formantes F1 a F4 | 0,04 a 0,4 Hz | 0,01 a 0,2 Hz |
| Armónicos frente a ruido, 20 dB | 0,02 dB | 0,15 dB |
| Jitter y shimmer impuestos | casi exactos | casi exactos |

**Límites.** Son señales de laboratorio, no voces reales. Formantes, jitter, shimmer y ruido describen una voz sola: con tanpura o tabla no valen. El volumen es dBFS, porque el micrófono no está calibrado. No es una prueba médica. Faltan, frente a PRAAT: guiones programables, varios niveles de etiquetas, manipulación y resíntesis de la voz y estadística.

## Lo que se aprendió de los vídeos de AUTRIM

- **Tiempos.** Las fichas de la web cuentan unos 3,1 s menos que los archivos, que llevan una cabecera. La app ya suma esa diferencia; `pasajes.csv` guarda los dos tiempos.
- **Rótulos.** En cuatro vídeos de Ajoy Chakrabarty el Sa escrito no es el que suena. 131 y 139 están cambiados:

| Vídeo | Rótulo | Suena |
|---|---|---|
| Basant mukhari | 139 | 131,4 |
| Hansadhvani | 139 | 131,0 |
| Kamod | 131 | 138,0 |
| Nat bhairav | 139 | 131,4 |

- **Rupak.** El ciclo empieza en khali. La app lo cuenta como sam.
- **Tala.** Los ciclos dibujados son regulares y tienen las divisiones esperadas. Solo un vídeo no lleva marcas de tala.

## Lo que se probó y no se incluyó

- **Recuperar más melodía aflojando el filtro de voz.** Ganaba cerca de un 2 % de melodía, pero solo acertaba en 7 de cada 10 de esos puntos.
- **Cambiar Nāda por PRAAT cuando discrepan.** Si la diferencia pasa de 100 cents, PRAAT tiene razón menos del 4 % de las veces.
- **Dar la confianza de Sa como porcentaje.** Casi no mejora a decir siempre la media. La app solo avisa «Sa dudoso» cuando los dos primeros candidatos están muy cerca.

## Cómo está hecha

- `src/audio.rs` lee el audio. `src/medidor.rs` busca Sa y mide la altura. `src/segunda.rs` hace la segunda medida. `src/voz.rs` y `src/sonido.rs` son el laboratorio de sonido.
- `ui/notas.js` convierte la curva en notas y crea los archivos. `ui/maestros.*` es la pantalla.
- Los instrumentos son los de `Nada - codigo/src`, con `exacto`: sin temblor de mano.
- Las fichas, correcciones y medidas están en `%LOCALAPPDATA%\Nada\biblioteca`. El audio nunca se copia ni se modifica.
- `construir.ps1` compila todo y deja el instalador en la carpeta principal. Rust está en `D:\Rust`.
- `estudio.ps1` construye la portátil y el instalador de estudio. Conserva `Datos`.
- `ui/estudio.js` es el estudio guiado y la comparación con AUTRIM. `src/biblio.rs` importa la carpeta de ragas.
- Medidas del corpus, en `Laboratorio/Nada-ragas`: `medidas` (Sa automático, tanda original), `medidas-eje` (Sa encajado con el vídeo, las que usa la app) y `traza-autrim` (curvas leídas).
- Las curvas de AUTRIM no van en el instalador. Son material suyo: no las distribuyas.

## Componer (versión 11)

- Compone piezas nuevas de 5 a 60 minutos en 21 ragas. Se cambian por frase o por parte, y se bloquea lo que gusta.
- En Maestros, «Componer algo nuevo en este raga» lleva a Componer. Solo viaja el nombre del raga: nada de la grabación.
- **Distinguir ragas:** tres parejas de ragas con las mismas notas, con ejemplos y preguntas. La cuenta de aciertos queda en el equipo.
- Las piezas guardadas con las versiones 6 a 10 conservan sus notas y su acompañamiento. Desde la ronda 18 suenan con la tanpura más baja y, en veena, con golpes más variados.
- En la 11, la voz cambia de vocal y de color, y el sarangi que la acompaña ya no la tapa. No dice palabras.
- Desde la 10, la voz del bada khayal desliza más a menudo y más deprisa, solo por notas que el raga permite.
- Desde la 9, el sarangi deja oír los silencios de la voz, y en el bada khayal la voz entra en cada frase subiendo desde una nota permitida.
- Resultados, pruebas fallidas y límites: `../Nada - codigo/LEEME - Debate con Astra 6.3.md`, rondas 16 a 21.
- **Jhinjhoti.** A la escala de AUTRIM le falta Ga, pero su propio texto la llama nota de reposo. La app la añade.

## Pruebas

Se ejecutan con Python y numpy, y las de ventana con Node.

| Archivo en `pruebas/` | Qué comprueba |
|---|---|
| `banco_rs.py` | Acierto con altura conocida |
| `traza_autrim.py`, `contra_autrim.py` | Lee la curva de los vídeos y la compara |
| `sa_corpus.py [--raga]` | Sa automático en los 112 vídeos |
| `tala_autrim.py`, `reloj_fichas.py` | Marcas de tala y desfase de las fichas |
| `corpus.py`, `control_corpus.py` | Tablas y control del corpus |
| `remedir.py` | Vuelve a medir los vídeos con el Sa encajado |
| `estudio.cjs` | 41 comprobaciones en la ventana. Exige `NADA_DATOS` temporal |
| `Laboratorio/Nada-composicion/integra/pruebas` | Componer: `edicion.cjs`, `pares.cjs`, `oido.cjs`, `v6.cjs` a `v10.cjs` (un nivel arriba) y `ventana.cjs chrome` o `app`, 23 y 25 comprobaciones |
| `segunda.py` | Segundo medidor frente a PRAAT, en vídeos y banco |
| `entregada.py` | La app entregada, de punta a punta, en vídeos y banco |
| `todos.cjs` | Los 112 archivos por la ventana: medir, repetir igual, correcciones, exportar y laboratorio. Exige `NADA_DATOS` temporal |
| `abre.cjs` | Abre toda la biblioteca, en una copia, sin volver a medir |
| `laboratorio.cjs` | Laboratorio de sonido en la ventana, con micrófono simulado. 30 comprobaciones |
| `cargo test` | Pruebas de Rust: medidores, biblioteca y análisis de voz |

`ida.cjs` e `ida.py` tocan la curva y la vuelven a medir: error mediano de 1,4 a 3,3 cents en 40 s de Bhatiyar. No se repitieron en esta versión.

## Pendiente

- La muestra de 30 tramos necesita que la anote una persona con oído entrenado.
- Uday Bhawalkar conserva algunos errores de octava (0,3 % de lo firme).
- El tala no se detecta en grabaciones propias: el sam se marca a mano o se lee de un TextGrid.
- Con varias voces o instrumentos a la vez, la app puede saltar de uno a otro.
- Todos los vídeos son de canto. Para instrumentos solo hay mezclas sintéticas. No hay prueba real con Sa por debajo de 131 Hz, entre 165 y 206 Hz ni por encima de 233 Hz.
- Sin probar: Windows 10, otro equipo, lector de pantalla, y abrir en PRAAT o en un editor MIDI lo exportado con la curva de AUTRIM.
- En la ficha de Khat queda un tiempo imposible (75 a 69) sin resolver.
- De la bibliografía de AUTRIM no se pudo leer ninguna obra: no hay copias abiertas. Tampoco el artículo de van der Meer y Rao (2006).

## Si compartes el instalador

Mantén `Licencias.txt`. Ya no lleva PRAAT dentro. El programa no está firmado, así que Windows puede avisar al abrirlo.
