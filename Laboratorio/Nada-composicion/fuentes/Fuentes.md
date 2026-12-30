# Fuentes para que Nāda componga mejor

Fecha: 25-12-2026. Letras de los **datos**: `m` = Ma natural, `M` = Ma tivra (al revés que `ragas.js`). `,X` octava grave, `X'` aguda.

Marcas: **[medido]** cifra publicada por la fuente · **[fuente]** lo afirma la fuente · **[inferencia]** deducción mía. Consenso = al menos dos fuentes que no se citan una a otra, hasta donde pude ver. Muchas webs de ragas descienden de Bhatkhande: su acuerdo vale menos de lo que parece. Nadie ha escuchado nada para este informe.

## 1. Las diez recomendaciones, por efecto esperado

El orden es criterio mío **[inferencia]**: ninguna fuente compara el efecto de unas y otras.

| # | Qué hacer | Comprobación en la partitura | Base |
|---|---|---|---|
| 1 | Volver al mukhda después de cada idea y caer con él en sam | Cada episodio va seguido de mukhda; su nota final cae en el sam | **Consenso**: [Clarke cap. 3](https://books.openbookpublishers.com/10.11647/obp.0313.03.pdf), AUTRIM T7; la línea 1 es la más repetida en [Bhake y otros](https://arxiv.org/html/2508.04430v1) |
| 2 | Desarrollo por nota de reposo: una nota guía por ciclo, cada vez más alta; el techo de la frase es esa nota | Las notas guía suben por tramos hasta S' y luego bajan; se permiten solapes | **Consenso** en la subida ([medido en alap](https://archives.ismir.net/ismir2016/paper/000121.pdf), Clarke, T5). **Opinión** en «una por ciclo»: un solo cantante |
| 3 | Dejar la gramática como reja dura y la estadística como peso aparte; distinguir subida y bajada | 0 giros prohibidos; el modelo solo ordena lo permitido | **Medido** que el contexto corto basta para recuperar notas ([Rosetta](https://arxiv.org/html/2609.01064)); separar ambas cosas es consejo de sus autores |
| 4 | Dhrupad (chautal) sin taan, murki ni khatka; en su lugar, la letra a doble, triple y cuádruple, y volver | Ninguna carrera melismática en chautal; densidad exacta x2, x3, x4 | **Consenso**: T14 y [dhrupad.info](https://www.dhrupad.info/q3/articles/fundamental-concepts-of-dhrupad.htm). El orden exacto x2-x3-x4 solo por T14 |
| 5 | Que la intensidad se acumule con altibajos: registro, longitud, densidad y tempo | El último tercio supera al primero en densidad y techo; no hace falta que cada ciclo supere al anterior | **Consenso** en la tendencia (Clarke, T10, T13); fórmula concreta, **opinión** |
| 6 | Taans emparentadas: comparten arranque o final, crecen, y alternan con el mukhda | Dos taans seguidas comparten 3-4 notas; la última es la más larga y ancha | **Opinión** bien descrita: Clarke, un solo intérprete |
| 7 | Tihai con aritmética exacta: 3·frase + 2·pausa, hasta el sam o hasta el arranque del mukhda | Diferencia 0 con el punto de llegada; siempre en el cierre | **Consenso**: T12, [Tablatheka](https://www.tablatheka.com/2025/08/tihai-creation-formula.html), Clarke |
| 8 | Expresar la «shruti» con movimiento (kan, andolan, desliz) según raga y dirección; tratar `AFIN` como un sesgo débil | g de Darbari sube desde R y baja desde m; ninguna nota quieta se justifica por un número de cents | **Consenso parcial**: medido por [Rao y van der Meer](https://archive.org/stream/ShrutiInContemporaryHindustaniMusic/Shruti_in_contemporary_Hindustani_Music_djvu.txt); la teoría escolar lo discute (sección 5) |
| 9 | Primera exposición sencilla; las repeticiones varían y la sílaba entra algo tarde, menos en torno al sam | Desviación menor cerca del sam que a mitad de ciclo | **Medido**, con solo 2 canciones y 10 artistas (Bhake y otros) |
| 10 | Corregir la hora de Kamod y ampliar primero con ragas de dos intérpretes: Durga, Hansadhvani, Jaunpuri, Kedar, Darbari | Validar con el intérprete que no se usó | Hora: **consenso**. Orden de ampliación: **inferencia** |

No incorporar ahora: modelos neuronales (sección 2).

## 2. Estado del arte

| Trabajo | Qué funciona y qué midieron | Código, datos, licencia | ¿En Nāda, sin red ni GPU? |
|---|---|---|---|
| [GaMaDHaNi](https://arxiv.org/abs/2408.12658) (2024) | Contorno de voz y luego espectrograma. Unas 120 h, 56 cantantes; 15 oyentes, 240 comparaciones: gana a la versión sin jerarquía, no de forma significativa a la de Encodec. Clips de 8,2 s. **No recibe tónica, raga ni tala** | [Código](https://github.com/snnithya/GaMaDHaNi) sin licencia declarada. Licencia de los pesos: no la pude ver (401) | No: ni legal ni útil como compositor |
| [Uso de GaMaDHaNi por músicos](https://arxiv.org/abs/2411.13846) | 3 participantes; se quejan de salida sin restricciones y poco coherente | Solo leí el resumen | Aviso: la forma no sale sola |
| [ragaz](https://huggingface.co/dev-y/qwen3-0.6b-grpo-indian-classical-ragaz) (2026) | **Lo más cercano a Nāda.** Modelo de 0,6 mil millones de parámetros que escribe sargam en tintal para 13 ragas. Según su autor: 78 piezas, 100 % solo con notas del raga, 100 % reconocidas por su propio lector, 72 % de compases nuevos. Sin músico, sin alap, sin ornamentos, sin letra; el autor cuenta que el modelo aprendió a engañar la recompensa y hubo que arreglarla | Código [MIT](https://github.com/yadavdevv/ragaz-black); pesos **CC BY-NC 4.0**, 1,19 GB | Posible en CPU, sin comprobar. No lo recomiendo: pesa mucho y no resuelve la forma. Sirve su idea: reglas duras que multiplican, rasgos de estilo que suman |
| [Artificial Rosetta Stone](https://arxiv.org/html/2609.01064) (2026) | 973 grabaciones, 279 h, 35 ragas hindustaníes, artistas separados. Recuperar notas ocultas (10/30/50 %): orden 2 = 0,368/0,321/0,279; orden 1 = 0,357/0,315/0,272; orden 3 = 0,324/0,293/0,262; unigrama, cerca de 0,142. En huecos largos baja a 0,153 | [Código](https://github.com/mathacker23/ARS_Latest) sin licencia: rehacer la idea, no copiar | **Sí**: una tabla en JS. No modela subida/bajada, duración ni ritmo; no da forma |
| [Finkensiep, Widdess y Rohrmeier](https://infoscience.epfl.ch/record/273866) (2019) | Gramática de grafos: melodía como notas vecinas y de paso, aplicadas una dentro de otra | Texto CC BY 4.0; no hallé código. PDF: 403, solo ficha y resumen de búsqueda | Idea aprovechable: ornamentar un esqueleto de reposos |
| [Bol Processor](https://bolprocessor.org/wp-content/uploads/bol-processors-grammars.pdf) | Gramáticas de qa'ida de tabla, corregidas por un experto en ciclos de generar y juzgar. No hallé porcentaje de acierto | Motor con licencia tipo BSD; interfaz GPL-3.0 | La lección sí: toda regla deducida necesita un juez nuevo |
| AI-Raga (Vidwans) | Reglas sin base de datos; compone bandish. Solo [prensa](https://www.devdiscourse.com/article/arts/817495-prof-designs-ai-music-software-to-generate-bandish-of-raga), sin evaluación con cifras | Sin código hallado | Nada que integrar |
| [Ganguli y Rao](https://reference-global.com/article/10.5334/tismir.11) (2018) | Distinguir ragas hermanos: contar el **tiempo** en cada nota funciona mejor que contar **veces**; en tramos cortos ayuda además la altura continua (25 c) | CC BY 4.0 (artículo) | **Sí, como juez** |
| [Gulati y otros](https://archives.ismir.net/ismir2016/paper/000030.pdf) (2016) | Reconocer raga: 98 % en 300 grabaciones, 30 ragas (cifra vista en buscador) | [Rasgos](https://zenodo.org/records/7278506) CC BY 4.0, 3,6 GB; no descargados | Datos valiosos para el juez: tono, tónica y nyas, sin audio |
| [Saraga](https://zenodo.org/records/4301737) | Secciones, sam, tempo y frases anotadas | CC BY-NC-SA 4.0; 4,1 GB con audio, no descargado | Solo investigación no comercial |
| [Srinivasamurthy y otros](https://www.frontiersin.org/articles/10.3389/fdigh.2017.00020) (2017) | 151 piezas. Vilambit 10-60, madhya 60-150, drut más de 150 matras/min. La primera matra tras el sam es la más larga | Artículo CC BY; código no comercial | **Sí**: curva de tiempo dentro del ciclo |
| [Rohit, Vinutha y Rao](https://program.ismir2020.net/static/final_papers/110.pdf) (2020) | 14 conciertos de dhrupad: pulso estable con leve subida; densidad en múltiplos 1, 2, 4, 8, 16 | [Anotaciones](https://github.com/DAP-Lab/dhrupad-bandish-segmentation); licencia sin comprobar | **Sí**: reglas de densidad |
| [RaagBase](https://arxiv.org/abs/2607.10229) (2026) | 319 composiciones de Bhatkhande, 11 ragas; solo analizan frecuencia de notas en 116 | Repositorio anónimo, no abierto | A vigilar: sería el primer corpus útil de bandish |
| [Modelos de lenguaje generales](https://arxiv.org/abs/2606.05522) | 33 modelos: hasta 85-90 % en preguntas, pero solo 40 % de generaciones fieles al estilo, el mejor (repertorio bengalí) | - | «Válido» no significa «con estilo» |

**Resultado negativo**: no encontré ningún generador publicado de bandish completo (sthayi, antara, mukhda y desarrollo) con prueba de oyentes. ragaz es lo más próximo y su propio autor avisa de que no lo ha juzgado un músico.

## 3. Reglas comprobables

A = consenso; B = una fuente detallada o práctica descrita como usual; C = discutida.

| Regla | Comprobación | Grado y fuente |
|---|---|---|
| Alap: S, exploración cercana, ascenso por reposos con vueltas a S, S' y bajada más corta | Máximo de cada frase no decreciente salvo vueltas; bajada más breve que subida | A: Clarke cap. 3; [Ganguli 2016](https://archives.ismir.net/ismir2016/paper/000121.pdf) |
| Los ragas de peso agudo pueden empezar bajando | Excepción por raga (Deshkar) | B: Clarke |
| El alap anticipa la composición | Comparte al menos un giro con el mukhda | B: Clarke |
| Sthayi grave y media; antara hacia S' | Techo de antara igual o mayor que S' y mayor que el de sthayi | A: Clarke, T8 |
| Se repite la primera línea, la segunda se canta una vez y se vuelve | Patrón A A B A | B: Clarke |
| Antara una o dos veces; en khayal lento, hacia la mitad | Posición 40-65 % **[inferencia de un ejemplo]** | B: Clarke cap. 4; «mucho más tarde»: [Clayton](https://www.mtosmt.org/ojs/index.php/mto/article/view/462/60) |
| Longitud del mukhda | Tintal medio: 5 matras, desde la 12. Ektal lento: 1¼-1½. Rupak: 1½-2½ | B: Clayton, ap. 41-43. `ragas.js`: tintal 5, bien; ektaal 2, algo largo si es lento; jhaptal 3, sin fuente hallada |
| Sin mukhda también existe | No tratarlo como error absoluto | B: Clayton, un khayal que arranca en sam |
| Las taans vuelven a tiempo | Longitud + mukhda = múltiplo del ciclo | A: Clarke, T12, T13 |
| Tipos de taan: recta, vakra, gamak, con letra, alankar | Recta prohibida en Kedar y Darbari ([Parrikar](https://www.parrikar.org/hindustani/kedar/)) | A en los principales ([SwarGanga](https://swarganga.org/articles/icmconcepts/icm8)); C en «koot» |
| Tihai exacto; simple antes que chakradar | 3p + 2g = matras hasta la llegada | A |
| El tempo no baja entre secciones; dentro del ciclo respira | Comparar ciclos, nunca matras sueltas | A con excepción: ver T10 |
| Matra lenta de hasta 6 s, rara en jhaptal y rupak | Límite por tala | A: Srinivasamurthy, T11; Shirodkar da 30-108 para rupak (Clayton) |
| Dhrupad: alap libre, luego con pulso que se acelera por etapas, y composición con pakhawaj | Tres tramos con pulso creciente | A: dhrupad.info, T15 |
| Dhrupad de cuatro partes (sthayi, antara, sanchari, abhog) o solo dos | Admitir ambas | B: vista solo en resultados de búsqueda |

## 4. Las reglas de AUTRIM frente a otras fuentes

| Regla | Veredicto | Motivo |
|---|---|---|
| **T2** no hay afinación fija por raga en notas quietas | **Discutida; la medida la apoya** | A favor: Rao y van der Meer (mismos autores que AUTRIM: **no es apoyo independiente**) y, en parte, [Serrà y otros](https://archives.ismir.net/ismir2011/paper/000008.pdf). En contra, por teoría escolar: la tabla de Ganguli y Rao (Marwa r y D altas, Puriya r baja, Deshkar R G D altas, Todi r y g bajas), Tanarang, RJ, Clarke en Bhairav |
| **T9** orden del khayal | **Confirmada como esquema** | Clarke coincide y también insiste en que es flexible |
| **T10** no frenar | **Confirmada como tendencia, no como ley** | Clayton, 42 grabaciones en rupak: lo común es acelerar, pero unas pocas acaban algo más lentas. Dhrupad: leve subida. Dentro del ciclo hay relajación tras el sam |
| **T14** sin taan en dhrupad | **Confirmada** | dhrupad.info dice que la mayoría de descripciones las da por evitadas. Ojo: densidades de 4x y más sí existen, con sílabas |
| **T16** reglas de Bhatkhande | **Útil como aviso, no como error** | Lalit une m y M (AUTRIM, Parrikar, Darbar); Kedar admite P M m |
| T1 notas más altas al subir | Dudosa | En la n de Bhimpalasi, AUTRIM y [Clarke](https://books.openbookpublishers.com/10.11647/obp.0313.02.pdf) dicen lo contrario una del otro |
| T5, T7, T8, T12, T13, T15, T17 | Confirmadas en lo principal | Sección 3 |
| T11 | Confirmada | Srinivasamurthy: matra de unos 6 s |
| T3, T4, T6, T18, T19 | Sin segunda fuente buscada, o solo parcial (T4: Darbari y Kedar) | - |

## 5. Doce ragas nuevos

Detalle con enlaces por campo en `ragas_fuentes.json`. Cinco tienen dos intérpretes en AUTRIM (*).

| Raga | Notas | Vadi / samvadi | Lo que lo separa | Desacuerdo principal |
|---|---|---|---|---|
| Abhogi | S R g m D | m / S | Sin P ni n; `g m R S` | Si es lo mismo que Abhogi kanada |
| Ahir bhairav | S r G m P D n | m / S | `,D ,n r S`; r oscilada | Vadi: m, G o P |
| Bageshri | S R g m P D n | m / S | `m P D m g`; P nunca en subida recta | R al subir: Tanarang sí, Parrikar y Darbar no |
| Bihag | S R G m M P D N | G / N | `P M G m G`; R y D débiles | Peso de M; hora |
| Darbari kanada* | S R g m P d n | R / P | g y d con andolan; `g m R S` | Si la g tiene altura propia |
| Durga* | S R m P D | m / S | `D m R`, `R ,D S` | Vadi P en Darbar; si P reposa |
| Hansadhvani* | S R G P N | R, S o G | `N P G R`; R insistente | Vadi: tres respuestas |
| Jaunpuri* | S R g m P d n | d / g | g fuera de la subida; n sí | AUTRIM se contradice sobre n al subir |
| Kedar* | S R G m M P D N | m / S | `S m`, desliz `D-m`, G escondida | `G m R S`: Bhatkhande y Darbar sí; Parrikar lo ve en retroceso |
| Lalit | S r G m M d N | m / S | m y M seguidas, sin P | AUTRIM: G y N; d natural antigua |
| Megh | S R m P n | S / P o m / S | R siempre desde m, oscilada | Vadi |
| Puriya dhanashri | S r G M P d N | P / S o r | `N r G`, `M d N`; sin m | Samvadi; hora |

Excluidos: Bhairavi (admite notas ajenas) y Bibhas (varias versiones, [Parrikar](https://www.parrikar.org/hindustani/marwa/)).

**Contraste con el borrador `gramatica/ragas_nuevos.js`** (Durga, Hansadhwani, Jaunpuri y Bageshri): ninguna de sus frases contiene un giro de mi lista de prohibidos. Diferencias: Hansadhwani lleva `vadi:'S R'` y Tanarang da S/P; Jaunpuri `'d P'` y Tanarang y Darbar dan d/g; Bageshri `'M D'` y las cuatro fuentes dan m/S. Si son decisiones por medida, conviene anotarlo. Hansadhwani puede empezar a las 18 h según AUTRIM.

## 6. Los nueve ragas de `ragas.js`

En general coinciden con las fuentes. Discrepancias reales, de más a menos clara:

1. **Kamod, hora 22-24**: [AUTRIM](https://autrimncpa.wordpress.com/kamod/) y [RJ](https://ragajunglism.org/ragas/kamod/) primera noche; [Tanarang](https://tanarang.com/raag-kamod/) 18-21. Propuesta: 19-21. Clara.
2. **Marwa, `AFIN` tomada de Puriya**: la tabla de Ganguli y Rao da r **alta** en Marwa y **baja** en Puriya. r = 102 c está por debajo de la justa (112 c): si se cree en la teoría, va al revés; si se cree en T2, sobra. En ambos casos no debe salir de Puriya. Clara.
3. **Todi, `AFIN` de una sola veena**: la dirección (r y g bajas) coincide con [Tanarang](https://tanarang.com/raag-todi/) y con esa tabla; el valor exacto no está respaldado.
4. **Bhairav, d = 809 c**: casi la justa (814 c). AUTRIM, Clarke y RJ hablan de r y d muy bajas; Rao y van der Meer sitúan la diferencia en el movimiento. No es error, pero el número aporta poco.
5. **Todi, P**: `ragas.js` prohíbe P→N y P→S; Tanarang sube `P d N S'` (eso no choca) y AUTRIM considera a P bastante presente. Parrikar advierte que varía por linaje. Mantener como peso.
6. **Bhimpalasi**: falta la n oscilada y elevada que señala [AUTRIM](https://autrimncpa.wordpress.com/bhimpalasi/). Clarke pide no sostener demasiado P, y aquí P es nyas; AUTRIM sí termina frases en P. Discutido.
7. **Bhairav, vadi d/r**: Tanarang igual; Bhatkhande, según Clarke, r/d. Opinión.
8. **Bhoopali, 20.5-22**: Tanarang 18-21, AUTRIM primera noche. Algo tarde. R como nyas: sí en Parrikar, Tanarang y RJ; AUTRIM solo G, P, S.
9. **Malkauns, cinco nyas**: Parrikar y RJ sí; Tanarang S g m; AUTRIM S y m. Dar menos peso a d y n.
10. **Yaman, R y P como nyas**: Parrikar sí, Tanarang S G N. Opinión.
11. **Marwa, S**: AUTRIM avisa de que hay que mostrarla de vez en cuando para que no se pierda la tónica. Comprobar que aparece.
12. **Deshkar**: AUTRIM aproxima D desde n con leve oscilación; el [kan de `ragas.js`](https://autrimncpa.wordpress.com/deshkar/) es desde S'. Matiz.

## 7. Lo que no pude abrir o comprobar

- Sin abrir: Magriel y du Perron, *The Songs of Khayal*; Clayton, *Time in Indian Music*; Sanyal y Widdess, *Dhrupad*; libros de Bhatkhande (solo a través de Clarke, AUTRIM y RJ); capítulo de NIOS sobre dhrupad (no respondió); artículos de Garland (404) y Durham (403); PDF de Finkensiep (403).
- Solo por buscador: cifras de Gulati; las cuatro partes del dhrupad; AI-Raga.
- Parrikar no tiene página propia de Abhogi, Durga, Megh ni Hansadhvani (404).
- Tanarang de Bhimpalasi: 404.
- Las cifras de ragaz son del autor, con su propio juez. No instalé ni probé ningún modelo.
- El rendimiento en CPU de cualquier modelo queda sin medir.
- Clarke describe a un solo cantante (escuela Kirana): lo que solo dice él es estilo, no ley.
- En `ragas_fuentes.json`, los enlaces de cada giro salen de buscar la sucesión de letras: confirman que aparece en la página, no que sea ley ni en qué octava va.
