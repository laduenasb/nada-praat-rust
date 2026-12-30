# Teoría de IndianClassicalMusic.com, contrastada

Leído el 25-12-2026. Resumen con palabras propias. Compañero de `TEORIA-AUTRIM.md` (T1–T19).

**Marcas.** [web] lo afirma la web · [otra] lo dice otra fuente · [medido] dato propio o publicado · [código] visto en `Nada - codigo/src` · [opinión] mía.
**Notación** (la de `ragas.js`): `r g d n` komal, `M` Ma natural, `m` Ma tivra, `(k)X` roce de k antes de X, `~X` oscilada, `.X` grave.

## 1. Quién escribe y cuánto pesa

- [web] La concibe y dirige la violinista **Kala Ramnath**; el resto son una estudiante titulada en música (Sangeet Visharad) que lleva la web, voluntarios, pintoras y un transcriptor a partitura occidental ([equipo](https://www.indianclassicalmusic.com/team)). [otra] Es discípula de Jasraj, escuela Mewati ([Wikipedia](https://en.wikipedia.org/wiki/Kala_Ramnath), ficha con avisos de falta de citas).
- [web] Dice usar mucho tres manuales: *Raag Vigyan* (Patwardhan), *Abhinav Geetanjali* (Jha) y *Kramik Pustak Maalika* (Bhatkhande). No indica cuál respalda cada dato. La página de referencias enlazada en portada da error 404 y en [Hansadhwani](https://www.indianclassicalmusic.com/hansadhwani) quedó sin rellenar el hueco para el título del libro.
- [opinión] Vale como **testimonio de una intérprete profesional más manuales escolares**. No es investigación ni mide nada. Como Tanarang y otras webs también beben de Bhatkhande, su acuerdo **no son votos independientes**. AUTRIM, que mide, pesa más en afinación.
- [web] La enseñanza está sobre todo en los **vídeos**, que no he visto. El texto es corto.
- **Lo que no trata por escrito:** talas (ni una tabla), layakari, forma del concierto, gat, krintan, cálculo del tihai, afinación de la tanpura. Para eso siguen mandando AUTRIM y `fuentes/Fuentes.md`.

## 2. Reglas

### El raga

| N.º | Regla de la web | Contraste | Frente a AUTRIM y a Nāda |
|---|---|---|---|
| I1 | Un raga son notas permitidas más maneras de moverse; la escala sola no basta ([qué es](https://www.indianclassicalmusic.com/what-is-raag)) | Consenso | Igual que T16. Ya está |
| I2 | Subida y bajada pueden usar notas distintas y algunas van en zigzag, como la bajada de Darbari ([marco](https://www.indianclassicalmusic.com/raag-framework)) | [Tanarang](https://tanarang.com/raag-darbari-kanada/) | Ya está (`cel` y `prohibe`) |
| I3 | Jati: 5, 6 o 7 notas al subir y al bajar; mínimo 5; las dos formas de una nota cuentan como una ([marco](https://www.indianclassicalmusic.com/raag-framework)) | T16 | No se enseña en la app. Dato secundario |
| I4 | Vadi: la nota más importante, usada a menudo o de reposo; samvadi, la segunda ([marco](https://www.indianclassicalmusic.com/raag-framework)) | **[medido] Verdad a medias.** Ver sección 3 | No usar como cuota de tiempo |
| I5 | Vadi y samvadi distan 3 o 4 notas y están en mitades opuestas; ambas komal o ambas naturales. Excepción: Marwa | La propia web reconoce la excepción | En Nāda, Jaunpuri `d P` se aparta a propósito, y está anotado |
| I6 | Nyas: notas donde deben acabar las frases ([marco](https://www.indianclassicalmusic.com/raag-framework)) | [medido] En los vídeos sin la reserva, de media el 73 % de los reposos cae en los nyas de la web, con extremos de 30 a 95 % | Es peso, no ley. Nāda la aplica como ley |
| I7 | Pakad: giro firma que se repite mucho y distingue ragas de iguales notas | Consenso | Ya está (`pak`, prueba `firma`) |
| I8 | Cuatro clases de peso ([alpatva y bahutva](https://www.indianclassicalmusic.com/alpatva-bahutva)): **tocada pero sin parar** (Dha de Bhimpalasi al bajar), **saltada** (Ma de Alhaiya Bilawal al subir), **insistida y reposada** (Dha de Hameer), **nunca saltada aunque no se pare en ella** (Ma tivra de Yaman entre Ga y Pa) | [Prahlad, 2023](https://journal.iftawm.org/wp-content/uploads/2023/06/Prahlad_AAWM_Vol_11_1.pdf) da las cuatro citando a Bhatkhande y Widdess. [SwarGanga](https://swarganga.org/) (visto solo en buscador) llama a la cuarta «alargada»: definiciones distintas | AUTRIM solo separa débil y abundante. Nāda tiene `alpa`, `nyas` y `prohibe`; no declara «nunca saltada» |
| I9 | Vivadi: nota ajena admitida solo en ciertos ragas y de cierta manera, como Ga y Ni naturales en Kafi | [Parrikar](https://www.parrikar.org/hindustani/kamod/) cita un n ocasional en Kamod | Nāda no las usa. Dejarlo así: riesgo alto y poco beneficio |
| I10 | Raagang: un giro que un raga presta a otros; no es lo mismo que el thaat. Unos 30 ragas madre según N. M. Khare ([raagang](https://www.indianclassicalmusic.com/raagangs-bhairav-kamod)) | No hallé segunda fuente leída entera para la cifra | Útil para enseñar parentescos |
| I11 | Tirobhaav: asomar un momento un raga parecido, breve; aavirbhaav: volver con claridad al propio ([página](https://www.indianclassicalmusic.com/aavirbhaav-tirobhaav)) | [SwarGanga](https://swarganga.org/) coincide (visto en buscador) | No componerlo: el auditor no distinguiría recurso de error |
| I12 | Diez thaats como cajón de clasificación; todo raga deriva de diez ragas madre ([glosario](https://www.indianclassicalmusic.com/glossary)) | Es la ordenación de Bhatkhande, no un hecho histórico; la propia web dice que Bhatkhande ponía Hansadhwani en otro thaat que ella | AUTRIM señala límites del thaat. No usar para componer |
| I13 | Carácter del movimiento: Bhairav y Darbari lentos; Deshkar rápido; Sohni ágil ([qué es](https://www.indianclassicalmusic.com/what-is-raag), [Deshkar](https://www.indianclassicalmusic.com/deshkaar)) | Tanarang lo calla en [Deshkar](https://tanarang.com/raag-deshkar/) y [Bhairav](https://tanarang.com/raag-bhairav/); da a Darbari una atmósfera pesada. **Apoyo débil** | [código] Nāda casi no lo distingue. Ver PROPUESTAS 8 |
| I14 | Vadi en la mitad baja: el raga se desarrolla en grave y medio; en la alta, en medio y agudo | Prahlad opone así Bhoopali y Deshkar | [código] Se cumple en ese par: Nāda pasa de Fa♯ hacia arriba el 26 % del tiempo en Bhoopali y el 79 % en Deshkar |

### Ornamentos

| N.º | Regla de la web | Contraste | Nāda |
|---|---|---|---|
| I15 | Meend: desliz; kan: roce breve justo antes de la nota ([notación](https://www.indianclassicalmusic.com/bhatkhande-notation-script)) | AUTRIM, T3 | Ya está |
| I16 | Andolan: re y dha de Bhairav; ga y dha de Darbari, lentas y anchas; Adana, más corta ([comparación](https://www.indianclassicalmusic.com/darbari-adana-asawari-jaunpuri)) | T4, [Tanarang](https://tanarang.com/raag-darbari-kanada/) | Ya en Bhairav y Darbari. **Falta en Jaunpuri** (I22) |
| I17 | Murki: adorno rapidísimo. La web se contradice: 2 o 3 notas en el [glosario](https://www.indianclassicalmusic.com/glossary), 3 o 4 en [notación](https://www.indianclassicalmusic.com/bhatkhande-notation-script) | T18 | No fijar un número |
| I18 | Gamak: «quince tipos», sin enumerarlos | Sin contraste | No sirve como regla |

### Ragas concretos con consecuencias

| N.º | Regla de la web | Contraste | Nāda |
|---|---|---|---|
| I19 | **Yaman**: Sa y Pa no entran en la subida; `S R S` y `m P D P` valen; `S R G` y `P D N` no ([Yaman](https://www.indianclassicalmusic.com/yaman)) | **Como prohibición es falsa**: [Parrikar](https://www.parrikar.org/hindustani/kalyan/) admite ambos y [Tanarang](https://tanarang.com/raag-yaman/) sube por Pa. **Como tendencia es cierta**: [ragajunglism](https://ragajunglism.org/ragas/yaman/) y lo medido (S→R 4 %, P→D 3 % de las salidas; 2 intérpretes) | Los usa demasiado |
| I20 | **Multani**: al bajar, Ga con roce de Ma, Re con roce de Sa, Sa con roce de Ni ([Multani](https://www.indianclassicalmusic.com/multani)) | Los dos primeros: [Parrikar](https://www.parrikar.org/hindustani/multani/) y [Tanarang](https://tanarang.com/raag-multani/). El tercero: Parrikar escribe `(S)r(N)S` | **Falta** |
| I21 | **Kamod**: Re se roza desde Ma y es nota de reposo ([Kamod](https://www.indianclassicalmusic.com/kamod)) | [Parrikar](https://www.parrikar.org/hindustani/kamod/): reposo solo al bajar; [Tanarang](https://tanarang.com/raag-kamod/): reposo. Ojo: Parrikar también escribe `(S)R S` | **Re casi nunca cierra** |
| I22 | **Jaunpuri**: Dha oscila un poco, menos que en Darbari ([Jaunpuri](https://www.indianclassicalmusic.com/jaunpuri)) | [Tanarang](https://tanarang.com/raag-jaunpuri/): ga y dha; nuestro `ragas_fuentes.json` ya lo recogía. [Parrikar](https://www.parrikar.org/hindustani/asavari/) no la menciona | **Falta** |
| I23 | **Bageshri**: al subir, Ga con roce de Ma y Ni con roce de Sa agudo ([Bageshri](https://www.indianclassicalmusic.com/bageshri)) | Ni [Tanarang](https://tanarang.com/raag-bageshree/) ni [Parrikar](https://www.parrikar.org/hindustani/bageshree/) lo recogen | Una sola fuente: no cambiar aún |
| I24 | **Marwa y Puriya** retrasan o evitan Sa; Marwa descansa en re y Dha, Puriya en Ga y Ni ([comparación](https://www.indianclassicalmusic.com/puriya-marwa-sohni)) | [Parrikar](https://www.parrikar.org/hindustani/marwa/) | Ya está en lo principal |

### Forma y ritmo (lo poco que hay)

| N.º | Regla de la web | Contraste | Nāda |
|---|---|---|---|
| I25 | Alap: desplegar los giros nota a nota; jhala: clímax muy rápido de cuerda; khayal: una pieza lenta y otra rápida ([glosario](https://www.indianclassicalmusic.com/glossary)) | T5, T9, T15 | Ya está |
| I26 | Sthayi grave y media; dhrupad con cuatro partes, khayal normalmente con dos | T8; Fuentes.md | Ya se sabía |
| I27 | Tihai: tres veces y acaba en el sam | Incompleta: T12 admite acabar antes de la mukhda | Nāda solo hace el del sam; lo señaló Astra |
| I28 | Tabla ([Delhi](https://www.indianclassicalmusic.com/delhi-gharana), [Ajrada](https://www.indianclassicalmusic.com/ajrada-gharana), [Benarés](https://www.indianclassicalmusic.com/benaras-gharana), [Lucknow](https://www.indianclassicalmusic.com/lucknow-gharana), [Punjab](https://www.indianclassicalmusic.com/punjab-gharana), [Farrukhabad](https://www.indianclassicalmusic.com/farrukhabad-gharana)): Delhi, grupos de 2, 4 u 8 y golpe en el borde; Ajrada, grupos de 3 y graves deslizados; Lucknow, sonido abierto; qaida = tema y variaciones | Sin segunda fuente buscada | La idea de tema y variaciones serviría a la percusión; hoy es relleno al azar |

## 3. La vadi, comprobada

[medido] Crucé la ficha de la web con `gramatica/gramatica.json`, la tabla **sin** los tres intérpretes de reserva. Coinciden 33 ragas; 32 tienen una vadi distinta de Sa. Puesto de esa vadi por tiempo quieto, sin contar Sa:

| | Resultado | Al azar |
|---|---|---|
| Es la nota con más tiempo | 13 de 32 | unos 5,5 |
| Está entre las dos primeras | 23 de 32 | unos 11 |

La vadi escolar contiene información real, pero **en 19 de 32 vídeos manda otra nota**. Límites: 24 de los 33 ragas tienen un solo cantante, y los extractos no son conciertos enteros. Consecuencia: en los textos conviene decir «se le atribuye más peso», no «es la que más suena».

## 4. Creencias, marcadas como tales

- **Horas.** La web da a cada raga un tramo de tres horas y una regla: vadi alta, de medianoche a mediodía; vadi baja, de mediodía a medianoche ([marco](https://www.indianclassicalmusic.com/raag-framework)).
  - Aplicada a sus propias fichas con vadi Re, Ga, Dha o Ni, cumple en 18 de 20; fallan Darbari y Hameer. Es una regla para **ordenar**, sacada de esas mismas asignaciones: no prueba nada sobre el oído.
  - Con vadi Ma o Pa no se puede poner a prueba: esas notas caen en las dos mitades. La web misma llama a Pa «mitad baja» en la [comparación con Todi](https://www.indianclassicalmusic.com/multani-todi) y «mitad alta» en la [ficha de Multani](https://www.indianclassicalmusic.com/multani).
  - [medido] Con 71 oyentes, ni 5–10 años de formación mejoraron de forma significativa el acierto de la hora ([Jain, Georgia Tech](https://ccml.gtcmt.gatech.edu/projects/Jain_Raga.html)). [Lath](https://www.sahapedia.org/sites/default/files/An%20Enquiry%20into%20the%20Raga-Time%20Association%20-%20Mukund%20Lath.pdf) sostiene que es una respuesta aprendida y recuerda que la música del sur, con escalas equivalentes, no reparte por horas.
- **Emociones.** La web asigna climas (Deshkar heroico, Marwa melancólico). Coincide con la tradición; T19 niega que esté probado.
- **Ragas como seres vivos** ([ensayo](https://www.indianclassicalmusic.com/perspectives/personifying-raags)): la autora lo presenta como vivencia propia. Recurso literario, no teoría.
- **Curación.** No encontré ninguna promesa de curación en las páginas leídas.

## 5. Contradicciones y afirmaciones dudosas

1. **Afinación «ati-komal»** (más baja que la komal) en re de [Marwa](https://www.indianclassicalmusic.com/marwa), ga de [Todi](https://www.indianclassicalmusic.com/todi), ga y dha de [Darbari](https://www.indianclassicalmusic.com/darbari), re y dha de Multani (solo en la [comparación](https://www.indianclassicalmusic.com/multani-todi)). Choca con T2. En Multani, [Parrikar](https://www.parrikar.org/hindustani/multani/) dice **lo contrario**: el roce de Ma *sube* ga y arrastra re. En Marwa, la tabla escolar citada en `Fuentes.md` da re alta. No tocar `AFIN` ni `CEN`.
2. **Hora de Puriya**: 22–1 en su [ficha](https://www.indianclassicalmusic.com/puriya), 21–24 en la [comparación](https://www.indianclassicalmusic.com/puriya-marwa-sohni) y en [Tanarang](https://tanarang.com/raag-puriya/); [ITC](https://www.itcsra.org/samay-raga) 16–19 y [Wikipedia](https://en.wikipedia.org/wiki/Puriya), que cita *The Raga Guide*, tras el ocaso. Nāda (18–19,5) sigue a estas últimas: discutido, no erróneo.
3. **Jaunpuri y Asawari «de noche»** en la [comparación](https://www.indianclassicalmusic.com/darbari-adana-asawari-jaunpuri); sus propias fichas dicen 10–13. Errata de la web.
4. **El primer prahar** empieza a las 7 en las fichas y a las 6 en el [glosario](https://www.indianclassicalmusic.com/glossary).
5. **Malkauns**: dice que todas sus notas menos Sa son komal; Ma es natural en su propia escala.
6. **«Hubo 4.840 ragas»** ([qué es](https://www.indianclassicalmusic.com/what-is-raag)): es una cuenta de combinaciones, 484 por 10 thaats, con repeticiones ([Sangtar](https://www.sangtar.com/2007/04/23-484-raags-of-any-thaat/)). No es un censo.
7. **Amir Khusrau creó el sitar** ([sitar](https://www.indianclassicalmusic.com/sitar)): leyenda. El [museo Spurlock](https://www.spurlock.illinois.edu/blog/p/featured-object-indian/42/) no la ve probable: las imágenes aparecen hacia 1800 (visto en buscador).
8. **El violín desciende del ravanhatha** porque 5,5 × 4 = 22 pulgadas ([violín](https://www.indianclassicalmusic.com/violin)): coincidencia numérica, no prueba.
9. **Los himnos del Samaveda, de hace 6.000 años** ([historia](https://www.indianclassicalmusic.com/history)): sin fuente, y la misma página arranca en 2500 a. C.

## 6. Qué leí y qué no

- **Leídas:** portada, equipo, teoría (5), glosario, historia, las 40 fichas de raga del catálogo, 6 comparaciones y una duplicada, instrumentos (17), escuelas de tabla (6 y su índice), perspectivas (2), pinturas, blog.
- **Con hueco:** [Basant Bahar](https://www.indianclassicalmusic.com/basantbahar) y [esraj](https://www.indianclassicalmusic.com/israj) solo devolvieron título o menú; `/test` es una plantilla vacía; `/references`, 404.
- **No abiertas:** contacto, donación, suscripción y carrito, por ser formularios. No vi vídeos ni descargué partituras.
- **Cautela:** el lector web entrega un resumen automático de cada página. Repetí la lectura en los datos que sostienen propuestas (Multani, Kamod, Yaman, Jaunpuri, Puriya).
- **Reserva:** el artículo de Prahlad incluye a uno de los intérpretes reservados. Usé solo sus definiciones, ninguna cifra.
