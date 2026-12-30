# Nāda v9 — diagnóstico de la voz en bada

**Mi diagnóstico es que el principal cuello de botella está en `pronuncia()`, especialmente en la duración de las transiciones y la escasez de quiebros internos.** El sintetizador tiene una influencia secundaria.

## 1. Evidencia medida y lectura del código

Tus mediciones, convirtiendo la velocidad logarítmica a cents/s, dan lo siguiente.

| Rasgo | Real | AUTRIM | Escrita | Audio |
|---|---:|---:|---:|---:|
| `b_seMueve` | 59 % | 57 % | 48 % | 47 % |
| `b_velAlta` | 3148 | 3019 | 2320 | 2228 |
| `b_quieta` | 52 % | — | 56 % | 61 % |

El 92 % del déficit de movimiento y el 90 % del déficit de velocidad ya existen en la curva escrita, tomando como referencia los 39 vídeos.

He leído `pronuncia()` completa, líneas 27–112. En `compositor.js:11` están activos `entradaV=1`, `entradaK=0`, `respiraK=0`. En bada, `libre=false` y `ligero=false` (`interprete.js:127–128`).

### Frenos concretos en `integra/src/interprete.js`

| Líneas | Mecanismo | Efecto |
|---|---|---|
| 30–33 | `llega()` separa puntos ≥2 ms y conserva hasta 60 ms mínimos cuando llega tarde | Evita comprimir gestos pendientes. No impone 60 ms a todos. |
| 35 | `hondo()` aplica umbrales de 60 y 32 cents | Las excursiones pequeñas pueden quedarse cortas. Las mayores se acercan a la vecina. |
| 41 | Roce superior exige `d>.34`, probabilidad .50, multiplicada por .55/.75/1 según raga | Muchas notas quedan sin kan añadido. Primera nota con entrada grave disponible, .12. |
| 44–46 | `entraT=.95`, `EV.dos=.8`, `g0=.26`, `v=1000`, `f=1.2`, `fija=.03` | Entrada de velocidad nominal 750–1350 c/s, generalmente ≥260 ms salvo falta de espacio. |
| 51–54 | Gamak escrito corto exige `d>.07`, normalmente `<.62`, sin ligadura ni kan | Llegada de hasta .48d y excursión de .40d. |
| 59 | Ligadura `G=(.34+.0011D)·exp(.25gz)` | Para 200 cents, 560 ms nominales. |
| 61 | Transición ordinaria `G=(.13+.00052D)·exp(.35gz)·factor·2.1`, tope .95 del hueco | Para 200 cents, 491 ms nominales. `GK.ligaT=2.1` pesa mucho. |
| 61–63 | Subida acelerada solo sin kan, corte ni ligadura. Reentrada de 260–480 ms, limitada por .6d | Las bajadas y reentradas quedan especialmente lentas. |
| 66–67 | Primer kan 50–150 ms. Caída desde roce 280–620 ms, ×1.25 en ragas de mucho meend | Un ataque rápido desemboca en una caída bastante larga. |
| 68 | Asentamiento de 12–48 cents durante 220–550 ms, limitado por .5d | Consume tiempo disponible para adornos, frecuentemente por debajo de 250 c/s. |
| 70–75 | `QU=.9`, en Sa/Pa .405. Gamak exige >300 ms libres y vecina superior bidireccional | Probabilidad ordinaria .81, Sa/Pa .3645, ×.4 en sam protegido. Semiciclos de 75–130 ms. |
| 78–80 | `MD.toque=.3`, efectivo .27 o .1215 en Sa/Pa. Exige >380 ms libres, espera 80–500 ms | Excluye notas con gamak salvo finales. Ida 70–150 ms, vuelta hasta 2.8 veces esa duración. |
| 81–86 | Andolan de 520–800 ms por onda. Vibrato de 9–24 cents. Salida grave .35, 260 ms | Movimiento deliberadamente lento o pequeño. |
| 94–98 | Rearticulación .35, corte .50, duración de corte 130–270 ms limitada por .45d | Reduce continuidad audible y puede ocultar parte de la transición. |
| 105–108 | `MD.comba=0`. Se comprime el exceso al final de frase | No hay curvatura interior adicional activa. |

`hondo()` también es una protección musical importante. Lo conservaría.

## 2. ¿El sintetizador recorta velocidad?

**No encuentro un filtro lento de altura ni un limitador explícito de velocidad vocal.**

- `sinte.js:30–37,51` interpola linealmente los cents cada 32 muestras. A 44.100 Hz son **0,726 ms**.
- `solista.js:22–26,49` interpola la frecuencia en Hz muestra a muestra. Añade deriva `38·d2` cents, con coeficientes .012 y .1 sobre el ruido.
- `solista.js:35–37` suaviza la amplitud, ataque habitual 75 ms y caída 32 ms. Puede esconder gestos rápidos de poca intensidad.
- `suena.cjs:6–7` mide el WAV mediante `nada.exe` y Praat. `comun.cjs:15–22,44` alisa 50 ms y calcula diferencias sobre 60 ms.

La pérdida escrita→audio observada es del **4,1 % en velocidad alta**. Incluye síntesis, mezcla y extracción de F0. No se puede atribuir íntegramente al sintetizador.

## 3. Fuentes musicales y mediciones externas

- **Kan y meend.** El kan puede preceder, seguir o interrumpir una nota principal. El meend conecta alturas continuamente sin establecer las intermedias como notas independientes. [AUTRIM, NCPA](https://autrimncpa.wordpress.com/melodic-concepts/).
- **Khatka.** Agrupación breve y enérgica alrededor de una principal, con una o dos vecinas. [Raag Hindustani](https://www.raag-hindustani.com/Embellishment.html).
- **Murki.** Alternancia rápida y ligera de dos o más alturas. Su frecuencia depende mucho de la gharana. Kirana, Mewati y Patiala la emplean más generosamente. [AUTRIM](https://autrimncpa.wordpress.com/melodic-concepts/).
- **Gamak.** Oscilación amplia y acentuada, incluso sobre una sucesión de notas. Puede combinarse con murki y meend. [Rāgs Around the Clock, p. 47](https://books.openbookpublishers.com/10.11647/obp.0313.pdf#page=47).
- **Duración.** Un estudio de transcripción vocal utiliza aproximadamente 250 ms para distinguir kan de meend. Es una heurística de clasificación, no una media universal de bada. [An Algorithmic Approach to Automated Symbolic Transcription](https://www.researchgate.net/publication/375548913_An_Algorithmic_Approach_to_Automated_Symbolic_Transcription_of_Hindustani_Vocals).
- **Extensión.** Una curva publicada de Rashid Khan en Todi recorre aproximadamente 350–380 cents en una ventana de un segundo, incluyendo pequeñas oscilaciones finales. [CompMusic 2012, figura 2](https://mtg.upf.edu/system/files/publications/Proceedings-2nd-CompMusic-Workshop-2012.pdf#page=145).

No encontré distribuciones fiables de duración y extensión separadas para los cinco adornos específicamente en bada. Tus curvas AUTRIM son especialmente valiosas para calibrarlos.

## 4. Estimación propia — tres cambios mínimos por orden de efecto

Aplicaría los tres exclusivamente a `id==='bada' && ins==='voz'`, conservando las rutas actuales y comprobando `ve.va` en ambos sentidos para cada excursión nueva.

| Orden | Cambio inicial | Beneficio esperado | Riesgo del juez |
|---|---|---|---|
| 1 | L78–80. `toque .30→.55`, espera inicial 80–500→60–260 ms, ida 70–150→65–110 ms, vuelta larga ×1.2–2.8→×1–1.65 | Más movimiento interior y mayor velocidad alta | Exceso de `b_toques_s`, `b_notaMovida`, caída de `b_quieta` |
| 2 | L73–75. Semiciclos espontáneos 75–130→65–100 ms, profundidad aleatoria .5–1→.75–1 | Elevar especialmente `b_velAlta` mediante excursiones completas | `b_ondula`, `m_temblor`, periodicidad excesiva |
| 3 | L61,66. `ligaT 2.1→1.60`, caída de roce 280–620→180–400 ms. Mantener ligaduras explícitas | Subir `b_vel` y liberar espacio para adornos | Puede bajar `b_seMueve` si el tiempo liberado queda quieto |

Mantendría intactos `ve.entra`, `ve.baja`, `ve.sube`, `hondo()`, andolan y las entradas EV.

Como comprobación matemática, simulé un recorrido aislado de 300 cents con la curva suave de `llega()` y las ventanas del juez. Con 130 ms alcanza aproximadamente 2885 c/s de pico medido, con 100 ms alcanza 3450 c/s. Son picos teóricos, no resultados de una generación completa.

## 5. Control contra mejoras falsas

**Exigiría simultáneamente velocidad, excursión musical y ausencia de ruido añadido.**

- Vigilar `m_temblor` y `m_grano` (`comun.cjs:45–52`) frente a los percentiles reales.
- Medir también la velocidad exclusivamente en excursiones dirigidas de ≥80 cents, con destino o retorno a una altura autorizada del raga.
- Repetir la comparación con alisado de 80 ms y comprobar cuánto sobrevive la ganancia frente a AUTRIM.
- Comparar mismas semillas y ragas, curva escrita, voz aislada y mezcla completa. Audición ciega de los casos extremos.

**Prioridad práctica:** probaría primero los toques internos. Acortar todas las transiciones indiscriminadamente puede aumentar la velocidad mientras empeora precisamente el tiempo en movimiento.

Solo lectura. No modifiqué archivos ni ejecuté nuevas generaciones de audio.