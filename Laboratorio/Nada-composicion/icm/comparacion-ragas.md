# Los 21 ragas de Nāda frente a IndianClassicalMusic.com

25-12-2026. Notación de `ragas.js`: `M` = Ma natural, `m` = Ma tivra. La web escribe al revés (mayúscula = komal o tivra); está convertido. Líneas de `Nada - codigo/src/ragas.js`, versión 7.

**Veredictos.** Bien = sin diferencia importante · Matiz = diferencia defendible · **Falta** = varias fuentes lo piden y el código no lo tiene.

## Resumen

- 16 de los 21 tienen ficha en la web. **No la tienen:** Durga, Hindol, Gujari, Madhuvanti y Patdeep.
- **Ninguno tiene mal las notas.** Vadi y samvadi coinciden en 14 de 16; se apartan Hansadhwani (samvadi) y Jaunpuri (samvadi).
- **Cuatro huecos con apoyo:** Kamod, Multani, Yaman y Jaunpuri.

## Tabla

| Raga (línea) | Web: vadi/samvadi · reposos · hora | Nāda: vadi · reposos · hora | Veredicto |
|---|---|---|---|
| [Bhairav](https://www.indianclassicalmusic.com/bhairav) (20) | d/r · S r P d; otra lista añade M · 7–10 | d r · S r M P d · 4–7 | Bien. La web también roza r desde Ga y d desde Ni, como el código. Hora: «al amanecer» en ambos |
| [Deshkar](https://www.indianclassicalmusic.com/deshkaar) (27) | D/G · P D S · 7–10 | D G · P D S · 7–9,5 | Bien. Re débil en ambos |
| [Todi](https://www.indianclassicalmusic.com/todi) (34) | d/g · S g d · 10–13 | d g · S g P d · 9,5–12,5 | Matiz: Pa como reposo. Lo medido (2 intérpretes) lo apoya, 11 % de los reposos |
| [Bhimpalasi](https://www.indianclassicalmusic.com/bhimpalas) (41) | M/S · S M P · 13–16 | M S · S M P n g · 13–16 | Matiz: n y g no son reposos en la web. Dha ya pesa poco, 2 % del tiempo |
| [Marwa](https://www.indianclassicalmusic.com/marwa) (48) | r/D · r D · ocaso | r D · r D S · 17–18,5 | Bien. Re «más baja»: no aplicar (T2) |
| [Yaman](https://www.indianclassicalmusic.com/yaman) (55) | G/N · S G P N · 19–22 | G N · S R G P N · 18,5–20,5 | **Falta** peso: sube demasiado por `S R G` y `P D N`. Re como reposo: Parrikar sí |
| [Bhoopali](https://www.indianclassicalmusic.com/bhoopali) (62) | G/D · S R G P · 19–22 | G D · S R G P · 20,5–22 | Bien |
| [Kamod](https://www.indianclassicalmusic.com/kamod) (69) | P/R · S R P · 19–22 | P R · P S R · 19–21 | **Falta**: Re está declarada como reposo, pero ningún giro acaba en ella |
| [Malkauns](https://www.indianclassicalmusic.com/malkauns) (76) | M/S · S M d · 1–4 | M S · S g M d n · 0–4 | Matiz ya anotado en `Fuentes.md` (cinco reposos) |
| Durga (85) | sin ficha | M S | No comprobable aquí |
| [Darbari](https://www.indianclassicalmusic.com/darbari) (93) | R/P · S R P · 1–4 | R P · S R P · 0–3 | Bien. Andolan y bajada en zigzag coinciden |
| [Kedar](https://www.indianclassicalmusic.com/kedar) (101) | M/S · S M P · 19–22 | M S · S M P · 18–21 | Bien. Matiz: la web pasa de Ma tivra a Ma natural seguidas y admite un n débil; Nāda no hace ninguna |
| [Hansadhwani](https://www.indianclassicalmusic.com/hansadhwani) (109) | R/P (Bhatkhande: S) · S R P N · 19–22 | S R · S R G P N · 18–24 | Matiz ya anotado en la línea 108 |
| Hindol (117) | solo dentro de [Hindol Bahar](https://www.indianclassicalmusic.com/hindolbahar) | D G | La web destaca mucho desliz; Nāda le pone `meend:.7`. Una sola fuente |
| Gujari (125) | mención en Todi: igual sin Pa | d r | Bien en lo dicho |
| [Multani](https://www.indianclassicalmusic.com/multani) (133) | P/S · S g m P · 13–16 | P S · S g P N · 15–18 | **Falta** el roce en re y ga. Ni como reposo: Tanarang sí y medido 17 %. Hora: la web y Tanarang (12–15) más temprano |
| Madhuvanti (141) | mención en Multani: igual con R y D naturales | P S | Bien en lo dicho |
| Patdeep (149) | sin ficha | P S | No comprobable aquí |
| [Jaunpuri](https://www.indianclassicalmusic.com/jaunpuri) (157) | d/g · S g P d · 10–13 | d P · S R P d · 9–12 | **Falta** la oscilación de dha. ga como reposo: medido 2 %, no añadir |
| [Puriya](https://www.indianclassicalmusic.com/puriya) (165) | G/N · G m N · 22–1 | G N · S G N · 18–19,5 | Matiz: hora discutida |
| [Bageshri](https://www.indianclassicalmusic.com/bageshri) (173) | M/S · S M D · 22–1 | M S · S g M D · 22–24 | Bien. Roces al subir: una sola fuente |

## Los cuatro huecos, con cifras

Partituras generadas por la versión 7 en este informe; nada del proyecto se modificó.

### Kamod: el reposo que nunca suena
- [código] Línea 70: `nyas:'P S R'`, `fin:{R:'baja'}`. En 73 (`cel`) y 72 (`pak`), **0 giros acaban en Re**; en 71 (`metas`) solo hay S y P.
- [código] En 24 piezas de 20 min, Re cierra 28 de 3.793 frases (0,7 %), solo por carreras recortadas.
- [otra] La web, [Tanarang](https://tanarang.com/raag-kamod/) y [Parrikar](https://www.parrikar.org/hindustani/kamod/) la dan como reposo.
- [medido] **Freno:** en nuestra única grabación, Re cierra el 4 % y Ga el 24 %. Re debe ser ocasional, no una meta más.

### Multani: sin su roce característico
- [código] Líneas 136–137: 0 roces escritos en `cel` y `pak`. `interprete.js:40` solo añade el roce superior cuando se llega **desde abajo** (`pr.s<n.s`), así que en `g r S` no puede suplirlo.
- [otra] `(S)r`: la web, [Parrikar](https://www.parrikar.org/hindustani/multani/), que lo llama vital, y [Tanarang](https://tanarang.com/raag-multani/). `(m)g`: las mismas tres.

### Yaman: demasiadas subidas por Sa y Pa
- [código] Culpables, línea 59: `.P .D .N`, `.P .D .N S`, `P D N`, `S^ R^ G^ m^ G^ R^`.

| Parte de las salidas de esa nota | Vídeos (2 cantantes) | Nāda sin taans | Nāda completo |
|---|---:|---:|---:|
| Pa → Dha subiendo | 3 % | 15 % | 31 % |
| Sa → Re subiendo | 4 % | 27 % | 44 % |

- **Cautela:** los vídeos cuentan solo notas quietas; la partitura, todas. La columna justa es la segunda y aun así no es idéntica. Habría que pasar el audio de Nāda por el mismo medidor.
- [código] `Laboratorio/Nada-composicion/gramatica/correcciones.js:10` ya proponía un arreglo mayor; `integra/ragas.py` solo aceptó Marwa y Bhairav. No encontré escrito el motivo.

### Jaunpuri: dha sin oscilar
- [código] Líneas 160–161: 0 notas con `~`.
- [otra] La web (dha) y Tanarang (ga y dha). Nuestro `ragas_fuentes.json` ya decía «g y d osciladas, menos que en Darbari»: **el dato estaba y no llegó al código**.

## Otros ragas de la web, si se amplía

Con ficha y todavía sin estar en Nāda: Ahir Bhairav, Lalit, Puriya Dhanashri, Shree, Sohni, Shuddh Kalyan, Kafi, Khamaj, Alhaiya Bilawal, Hameer, Chhayanat, Adana, Asawari, Ramkali, Gauri, Kirwani, Shyam Kalyan, Gorakh Kalyan, Gaud Malhar, Miya Malhar, Bahar, Maligaura y dos mixtos.
[opinión] El más útil para enseñar sería **Sohni**: completa el trío con Marwa y Puriya, mismas notas y registro agudo ([comparación](https://www.indianclassicalmusic.com/puriya-marwa-sohni)).
