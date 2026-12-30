## 1. Evidencia medida

Tus resultados indican que la sombra explica buena parte del exceso de continuidad, pero también que la voz sola queda demasiado fragmentada.

| Rasgo | Real | Con sarangi | Sin sarangi |
|---|---:|---:|---:|
| Frase, segundos geométricos | 2,28 | 4,56 | 1,64 |
| Pausa, segundos geométricos | 0,81 | 0,66 | 0,90 |
| Parte que suena | 75 % | 86 % | 67 % |
| Notas/frase geométricas | 4,03 | 6,28 | 3,36 |

He ejecutado en memoria el compositor e intérprete actuales, semilla `m1`, nueve ragas, segundos 120–360.

- 288 frases escritas, 268 acompañadas (93 %).
- 253 frases acompañadas dejan un hueco vocal de al menos 350 ms.
- En 223 de esos 253 huecos (88 %), la sombra deja menos de 350 ms hasta la siguiente entrada vocal.
- Es exactamente el umbral de separación del juez. Este recuento es de eventos programados, sin volver a sintetizar audio.

## 2. Fuentes musicales

- [The Harmonium in North Indian Music, p. 100](https://www.thesilo.ca/wp-content/uploads/2016/08/The_Harmonium_in_North_Indian_Music.pdf#page=106). Heterofonía imitativa subordinada. El acompañante sigue estrechamente al cantante y cubre respiraciones y pausas reutilizando ideas musicales anteriores.
- [Harmonium contra Sarangi, entrevistas y debate](https://archive.sarangi.pk/harmonium-contra-sarangi/). Describe una segunda línea suave, discreta, con el menor retraso posible e interludios entre intervenciones vocales. Kishori Amonkar destaca el diálogo musical.
- [Ujwal Nagar, Sarangi: Present State and Role in Contemporary Music](https://naadnartan.in/wp-content/uploads/2023/02/Ujwal-Nagar-1.pdf#page=5). Documenta diferencias entre intérpretes, anticipación del acompañante y el riesgo de competir con la voz.

**Conclusión documental.** Cubrir respiraciones es auténtico. También lo son la imitación selectiva, la anticipación y el diálogo. No encontré mediciones fiables específicas de khayal lento que establezcan dB, milisegundos, porcentaje de repetición o una regla universal para callar.

## 3. Estimación mía y cambio exacto

Limitaría el experimento a `ins==='voz' && id==='bada'`.

| Parámetro | Actual | Primera prueba |
|---|---|---|
| Ganancia en `sinte.js` | `.42` | `.23` (−5,2 dB adicionales) |
| Retardo | 180–360 ms | 80–180 ms |
| Frases no rápidas acompañadas | 100 % | 75 % |
| Presión final | `.34` fija | Continuar la envolvente natural |
| Prolongación máxima | 1,8 s | 0,65 s |

En `interprete.js:128–137` distinguiría seguir y responder.

- Seguir preferentemente frases de más de 1,5 s y llegadas a nyas. Omitir más fragmentos breves.
- En huecos inferiores a 0,6 s, acompañar sin prolongación adicional.
- Entre 0,6 y 1,3 s, prolongar solo el 25 % de los finales, 100–250 ms.
- Por encima de 1,3 s, responder el 60 % de las veces, sosteniendo o retomando las últimas 1–2 notas durante 300–650 ms.
- Calcular el hueco desde `I.notas[i+1].t`, descontando el retardo. El `gap` actual ignora el adelanto `pre` siguiente. Hacerlo en una segunda pasada.
- Usar un generador aleatorio independiente para la sombra. Conservar idéntica la voz entre pruebas.

La ganancia `.42` alimenta también una mezcla panorámica asimétrica. Reducir proporcionalmente `ta2+=O2[i]*.3` si se quiere atenuar también su excitación simpática. `fr.v=.5` no controla directamente esa mezcla.

## 4. `b_entrada`

**Puede contener bastante artefacto.** `comun.cjs` compara la altura a +30 ms del comienzo detectado con el centro de la primera nota no ornamental, toma valor absoluto y limita a 7 st. No identifica un meend ni exige continuidad vocal.

Comprobación decisiva sobre los mismos vídeos y audios:

- Recalcular a +30, +60, +100 y +150 ms, conservando las mismas frases.
- Exigir cuadros sonoros consecutivos y comprobar la trayectoria hasta la primera nota estable. Separar entradas ascendentes, descendentes y saltos discontinuos.
- Escuchar y revisar espectrogramas de una muestra estratificada de entradas grandes. Identificar consonante, sarangi, cambio de fuente y deslizamiento vocal.
- Si persiste la diferencia en trayectorias vocales continuas, tratarla como musical. La caída con el tiempo por sí sola también sería compatible con un meend auténtico.

**Cambio mínimo.** Probar primero `PF.entradaK=1`, actualmente desactivado en `compositor.js`. Ya reduce el roce superior al 8 %, favorece el origen grave de dos pasos al 95 % y conserva `ve.entra`, `ve.va` y el apoyo intermedio obligatorio. No ampliaría todavía los intervalos permitidos.

## 5. Trampas de la medida

- `lava()` rellena huecos de hasta 120 ms bajo ciertas condiciones. El umbral de 350 ms después produce cambios bruscos en la segmentación.
- `frases.cjs` recorta 60–360 s y después mide 60–300 s relativos. El intervalo efectivo es **120–360 s**. `bada` comienza entre 118,2 y 125,0 s en estos nueve casos.
- La curva escrita pasa por `degrada()`. No constituye una referencia vocal limpia.
- `frases.cjs` pondera por vídeo y `juez_audio.py` por ventana. Sus desviaciones y resultados no son directamente equivalentes.
- Atenuar hasta engañar al detector puede mejorar cifras destruyendo el acompañamiento perceptible. Comprobar escucha ciega y nivel efectivo por pista.
- Repetir con otras semillas, umbrales de 250/350/450 ms y vídeos de reserva. Vigilar simultáneamente movimiento, velocidad y dispersión de frases.

**Prioridad:** corregir primero la sombra, después diagnosticar `b_entrada` y finalmente ajustar la movilidad vocal. No he modificado archivos ni generado audio nuevo.