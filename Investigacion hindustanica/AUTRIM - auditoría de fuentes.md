# AUTRIM: auditoría de fuentes

Fecha: 25 de diciembre de 2026. Sitio consultado: <https://autrimncpa.wordpress.com/>.

## Cómo leer este informe

- **Fuente**: lo dice una página de AUTRIM o el manual de Praat de Wim van der Meer.
- **Lectura del vídeo**: lo que alguien ve u oye en el vídeo. En esta auditoría no se vio ni se midió ningún vídeo. Solo se leyó la duración de los archivos que ya estaban en el equipo.
- **Pregunta pedagógica**: texto de `escucha.tsv`, redactado para la app. No es una cita de AUTRIM ni prueba de lo que suena.
- **Inferencia**: conclusión de esta auditoría.

Se leyeron la portada (contiene Introduction), About, Artists, Bibliography, Notifications, Booklet, Index, Tonal system y Melody, y la primera página de Comments. Rhythm, Performance, Genres, Aesthetics y Glossary se revisaron con un filtro de términos sobre curva, altura y afinación, no enteras. De las 85 fichas se leyó la descripción general. Las notas de interpretación se leyeron completas en nueve ragas (Abhogi, Bhairavi, Bibhas, Hansadhvani, Jhinjhoti, Kedar, Khat, Lalit y Miyan ki malhar). En las demás se compararon por programa.

## 1. Cómo se hizo la curva de Music in Motion

### Fuente

Procede de la [Introduction](https://autrimncpa.wordpress.com/) y de [About](https://autrimncpa.wordpress.com/about/), salvo que se indique otra cosa.

| Asunto | Lo que consta |
|---|---|
| Programa | Praat, con scripts de Wim van der Meer. El MMA, el Apple II/III, el Macintosh y el programa LVS son etapas anteriores, no el método de los vídeos |
| Responsables | Van der Meer desarrolló métodos y scripts. Suvarnalata Rao procesó las grabaciones. Rustom Irani y Salil P. Kawli animaron las gráficas |
| Audio | Micrófonos direccionales para cada músico. Se analizó la pista vocal, no la mezcla |
| Líneas horizontales | Regla fija cada 100 cents desde Sa. No marcan la afinación correcta de cada raga. Los autores consideran que no hay acuerdo sobre esas posiciones |
| Punteado | Cambio de altura muy rápido, con medida menos fiable |
| Líneas verticales | Roja gruesa: sam. Roja fina: khali. Grisácea fina: tali. Se colocaron a mano |
| Trabajo manual documentado | Letra, estructura rítmica, subtítulos y ajuste fino de las marcas de tala |
| Zonas rápidas | A menudo la gráfica se interrumpe y se muestra una imagen genérica. [Booklet](https://autrimncpa.wordpress.com/booklet/) explica que ahí la imagen deja de ser legible |

Sobre las zonas rápidas, los autores advierten que «such fast movements do not represent fully accurate pitch measurements» ([Introduction](https://autrimncpa.wordpress.com/)).

[Tonal system](https://autrimncpa.wordpress.com/tonal-system/) da medidas aproximadas de notas sostenidas: Ga 386 cents, Pa 702 y Dha 895. Señala que cambian con la afinación de la tanpura y con la dirección de la melodía. La rejilla de 100 cents no contradice esos valores: es una regla para medir.

### Fuente complementaria: manual de Praat de Van der Meer

Copia local: `Praat_manual_for_musicologists.pdf`, actualizada en enero de 2023. Es posterior a los vídeos. Describe el método del autor, pero no certifica los ajustes de cada uno.

- El proceso tiene tres pasos: afinar los parámetros, limpiar la línea y transponerla para que la tónica valga cero.
- La limpieza permite silenciar tramos y corregir a mano errores de octava. El manual dice que los errores de octava y de quinta son bastante frecuentes.
- La tónica se mide y se introduce a mano.
- Usa autocorrelación en los scripts y correlación cruzada en otro ejemplo. Los ajustes cambian de un ejemplo a otro.
- Uno de los scripts de Bhairavi usa `To Pitch (ac)... 0.001 200 10 no 0.1 0.1 0.01 0.9 0.14 600`. Otro cambia el paso, los candidatos y dos umbrales. No sirven como ajuste universal.
- El autor pide declarar las correcciones manuales, la escala elegida y las marcas rítmicas, porque introducen subjetividad.

### Lo que no consta

- Algoritmo, paso temporal, suelo, techo y umbrales de cada vídeo.
- Sa en Hz de cada vídeo.
- Si se suavizó o interpoló la curva.
- Cuántas correcciones se hicieron en cada curva, y dónde. La Introduction no describe la corrección manual de alturas.
- Margen de error en cents.

### Qué se puede concluir (inferencia)

| Uso | Valoración |
|---|---|
| Forma general, dirección, notas sostenidas y deslizamientos lentos | Referencia buena, con Sa bien alineado |
| Extensión y ritmo de una oscilación lenta | Útil. Conviene confirmarla en el audio |
| Afinación de una nota sostenida | Orientativa. Hay que sumar el error de leer la imagen y el de situar Sa |
| Lugar del sam y de las palmas | Juicio experto colocado a mano, no detección automática |
| Notas exactas en taans, murkis y tramos punteados | No usar como verdad |
| Afinación «correcta» de un raga | No se puede concluir de la rejilla |
| Ausencia de línea | No demuestra silencio. Puede ser consonante, limpieza o tramo sin gráfica |
| Acuerdo entre Praat en Nāda y la curva AUTRIM | Muestra coherencia, no exactitud independiente: ambos parten del mismo programa |
| Desacuerdo entre ambos | No prueba un error de Nāda. Nāda analiza la mezcla del vídeo y AUTRIM analizó la pista vocal |

La curva sirve como **referencia experta procesada**. No es una verdad absoluta de laboratorio.

## 2. Contraste de `fuentes.json` con la web

Se pidió una muestra de 15 ragas. Se compararon las 85 fichas, así que la muestra aleatoria queda incluida (semilla 20261225: Abhogi, Bhairav, Bhairavi, Chhayanat, Gunakri, Hamir, Jhinjhoti, Kalashri, Khat, Lalita gauri, Lalita sohini, Marva, Shivmat bhairav, Tilak kamod y Yaman).

Un segundo extractor, ejecutado sobre las páginas actuales, comparó intérpretes, composiciones, talas y tiempos mediante huellas.

- **1611 marcas y 1611 coincidencias** con la primera extracción, en el mismo orden, en las 85 fichas. El recuento actual es 1654 (ver «Errores de la extracción»).
- **111 vídeos incrustados**, con el mismo intérprete en la página, en `fuentes.json` y en el nombre del archivo local.
- Composiciones y talas coinciden. Hay dos diferencias explicables. En Miyan ki malhar la ficha reúne alap y dhamar bajo un encabezado, y Codex los separó bien. En Shivmat bhairav la página repite el nombre de Mashkoor Ali Khan.
- Límite: el segundo extractor usa una regla de lectura parecida. Confirma la copia, no que las notas de AUTRIM sean exactas.

### Los cuatro tiempos anómalos son erratas de la fuente

| Raga | En la web | Lectura probable (inferencia) | Seguridad |
|---|---|---|---|
| [Bhairavi, Bhawalkar](https://autrimncpa.wordpress.com/bhairavi/) | 534-38 | 534–538, final abreviado | Alta |
| [Hansadhvani, Chakrabarty](https://autrimncpa.wordpress.com/hansadhwani/) | 61-07 | 61–107, final abreviado. La siguiente marca es 108 | Media-alta |
| [Kedar, Bhawalkar](https://autrimncpa.wordpress.com/kedar/) | 861 | 661. Está entre 630 y 676, y el vídeo dura 806 s | Alta |
| [Khat, Mashkoor Ali Khan](https://autrimncpa.wordpress.com/khat/) | 75-69 | Sin resolver | — |

Conviene mantenerlos como «revisar tiempo» hasta verlos en el vídeo.

### Otras marcas dudosas de la fuente

Retroceden respecto a la línea anterior o abarcan demasiado. No están señaladas como anómalas:

- Bairagi: 252–314, después de 278.
- Bhimpalasi: 246–247, después de 270.
- Gujari todi, Aslam Khan: 99–195, seguido de 118.
- Gujari todi, Asanare: 260, después de 281–283.
- Kedar, Bhawalkar: 58, después de 65–86.
- Maru bihag: 48–196, después de 89–95.

Los retrocesos de uno a siete segundos en Bhairavi, Jog y Gujari todi pueden ser simples solapes.

### Errores de la extracción, ya corregidos

La primera extracción omitió **23 líneas con tiempos**, que contienen 41 marcas. Casi todas unían dos intervalos con «&» o no llevaban dos puntos. También leía mal los decimales: recortaba el medio segundo y a veces perdía el final del intervalo. Por ejemplo, «53-54.5» quedó en 54, y «62.5-69 & 87-91» quedó en 62.

| Recuento | Antes | Ahora |
|---|---|---|
| Marcas en `fuentes.json` (111 vídeos) | 1611 | **1654** |
| Marcas en `pasajes.csv` y `autrim.json` (112 archivos, con la copia de Kambhoji) | 1630 | **1673** |
| Marcas con decimales | 0 | 28 |
| Marcas «revisar tiempo» | 4 | 4 |

La diferencia de 43 son las 41 marcas de las líneas omitidas y 2 segundos intervalos perdidos en líneas con decimales (Chhayanat 87–91 y Gaud malhar 140–143). Otras 28 marcas recuperaron sus decimales. Las demás no cambiaron. Las cuatro erratas de AUTRIM se conservan como están en la web.

Líneas añadidas:

- Abhogi: 54–61 y 65–67; 139–146.
- Asavari: 90–93 y 96–100.
- Bhimpalasi: 91–95 y 113–117.
- Chhayanat, Sahasrabuddhe: 50–56 y 59–63; 436–444 y 483–487.
- Darbari, Bhawalkar: 87–97 y 146–152; 226–236, 261–271 y 286–294.
- Deshi, Deshpande: 202.
- Gaud malhar, Asanare: 308 y 349.
- Gorakh kalyan: 164–211.
- Gunakri: 74–77 y 79–81.
- Jaijaivanti: 202.
- Jogiya: 19–24 y 26–27.
- Kalashri: 62–64 y 74–75.
- Kedar, Bhawalkar: 127–128 y 138–139.
- Miyan ki malhar, Sahasrabuddhe: 49–56 y 61–67; 112.
- Nand: 63–68.
- Puriya: 59–68, 124–127 y 146–149; 133–138 y 158–161.
- Purvi: 25–27 y 56–58.
- Shuddh sarang: 205–208.

La extracción anterior se guarda en `Laboratorio/Nada-ragas/fuentes-1611.json`. `fichas_autrim.py` ya recoge estos formatos. Los tiempos citados dentro de una frase siguen sin extraerse. Las medidas de altura no dependen de estas marcas y no cambiaron.

`tone material` falta en Deshi, Khamaj y Puriya por erratas o espacios de la web. Las tres fichas sí dan las notas, y coinciden con `ragas.json`.

## 3. Las 85 líneas de `escucha.tsv`

Resultado: **76 respaldadas, 8 matizables y 1 sin respaldo**. Se corrigieron las nueve últimas. «Respaldada» significa que la ficha apoya la premisa. No significa que se haya comprobado de oído en la grabación.

### Líneas cambiadas

| Raga | Antes | Ahora |
|---|---|---|
| Bhairavi | Compara dos interpretaciones. Anota dónde toman caminos distintos antes de volver a un mismo punto de reposo. | Compara dos versiones. Bhawalkar añade Re natural, sobre todo al subir. Chakrabarty canta la forma llamada pura, con Re rebajado. ¿Notas la diferencia? |
| Bhairav | Escucha con atención los movimientos lentos sobre Re y Dha. En ciertas subidas se evitan Re y Pa. | Escucha con atención los movimientos lentos sobre Re y Dha. Algunos intérpretes evitan Re y Pa al subir. ¿Ocurre aquí? |
| Deshi | Busca el descenso de Sa a Pa y observa cuánto tiempo se dedica a Re en los finales. | Busca el descenso de Sa a Pa. Muchas frases arrancan en Re y Pa sirve de reposo. ¿Lo oyes así en las dos versiones? |
| Gaud malhar | ¿Las frases terminan más en Ma o en Pa? Compara las distintas formas de Ga que recoge la ficha. | ¿Las frases terminan más en Ma o en Pa? La ficha menciona otra variante, usada sobre todo en dhrupad, que añade Ga rebajado al natural. |
| Gorakh kalyan | En algunas versiones se omite Pa. Si lo oyes, comprueba si es una parada o un paso muy breve. | Algunos músicos evitan Pa. La composición de esta ficha sí lo incluye. Comprueba si es una parada o un paso muy breve. |
| Hansadhvani | Compara la duración de las pausas en Re y en Pa en la mitad superior de la octava. | Compara la duración de las pausas en Re y en Pa. ¿Se mueve la voz sobre todo por la mitad superior de la octava? |
| Hindol | Hay composiciones que prescinden de Ni. En esta toma, ¿se escucha como nota sostenida o como inflexión? | Hay composiciones que prescinden de Ni. En cada una de las tres tomas, ¿se escucha como nota sostenida o como inflexión de Dha? |
| Jhinjhoti | Busca Ga aun cuando la subida directa lo omita. En la actuación de Bhawalkar, compara la llegada a Pa con Kambhoji. | Busca Ga aun cuando la subida directa lo omita. Compara cómo llegan a Pa Asanare, en Jhinjhoti, y Bhawalkar, en la forma dhrupad llamada Kambhoji. |
| Yaman | Escucha el arranque en Ni grave. Compara las bajadas que eluden Sa o Pa con las que terminan en ellos. | Escucha el arranque en Ni grave. Compara las bajadas directas, que eluden Sa y Pa, con las subidas que terminan en ellos. |

### Las 85 líneas

| Raga | Veredicto | Base en la ficha (resumen) o motivo |
|---|---|---|
| [Abhogi](https://autrimncpa.wordpress.com/abhogi-2/) | respaldada | Ga desde Ma con oscilación; 91–98 y 248 coinciden |
| [Ahir bhairav](https://autrimncpa.wordpress.com/ahir-bhairav/) | respaldada | Pa se evita a veces al subir; bajada directa y otra más elaborada |
| [Alhaiya bilaval](https://autrimncpa.wordpress.com/alhaiya-bilaval/) | respaldada | Ma en giros, Ni rebajado solo al bajar entre dos Dha |
| [Asavari](https://autrimncpa.wordpress.com/asavari-komal-rishabh/) | respaldada | Ni en subidas rápidas de algunos músicos; dos tradiciones de Re |
| [Bageshri](https://autrimncpa.wordpress.com/bageshri/) | respaldada | Sa y Ma fuertes; Pa escaso al bajar y omitido en lo rápido |
| [Bahaduri todi](https://autrimncpa.wordpress.com/bahaduri-todi/) | respaldada | Re natural al subir, rebajado al bajar, ambos oscilables; otra versión |
| [Bahar](https://autrimncpa.wordpress.com/bahar/) | respaldada | Re omitido al subir salvo en el agudo; deslizamiento Sa–Ma |
| [Bairagi](https://autrimncpa.wordpress.com/bairagi-baragi-bhairav/) | respaldada | Re y Pa importantes; gamak; descenso Ma–Re |
| [Basant mukhari](https://autrimncpa.wordpress.com/basant-mukhari-vasant-mukhari/) | respaldada | algunos artistas evitan Re al subir; parentesco con Bhairav |
| [Basant](https://autrimncpa.wordpress.com/basant/) | respaldada | Ma elevado y zona alta; Dha natural en dhrupad antiguo |
| [Bhairavi](https://autrimncpa.wordpress.com/bhairavi/) | sin respaldo, corregida | La ficha no dice que ambos vuelvan a un mismo reposo. Sí explica en qué se diferencian: el Re |
| [Bhairav](https://autrimncpa.wordpress.com/bhairav/) | matizable, corregida | Evitar Re y Pa al subir es costumbre de algunos artistas, no una regla del raga |
| [Bhatiyar](https://autrimncpa.wordpress.com/bhatiyar/) | respaldada | zona alta; Re, Ga y Ni casi ausentes al subir |
| [Bhimpalasi](https://autrimncpa.wordpress.com/bhimpalasi/) | respaldada | inicio en Ni grave oscilado; Re y Dha faltan al subir |
| [Bhupal todi](https://autrimncpa.wordpress.com/bhupal-todi/) | respaldada | inicio en Dha grave; finales en Sa y Pa; escala comparable a Bhupali |
| [Bhupali](https://autrimncpa.wordpress.com/bhupali/) | respaldada | zona grave y media frente a Deshkar |
| [Bibhas](https://autrimncpa.wordpress.com/bibhas-2/) | respaldada | variedad con Re rebajado y Dha natural; reposo en Pa; Re más marcado al bajar |
| [Bihagda](https://autrimncpa.wordpress.com/bihagda/) | respaldada | versión de Asanare con ascenso pentatónico y Dha en giros |
| [Bihag](https://autrimncpa.wordpress.com/bihag/) | respaldada | Ga y Ni fuertes; dos Ma; finales en Ga, Sa o Pa |
| [Bilaskhani todi](https://autrimncpa.wordpress.com/bilaskhani-todi/) | respaldada | subida similar a Bhupal todi; finales en Sa y Pa |
| [Brindavani sarang](https://autrimncpa.wordpress.com/brindavani-sarang/) | respaldada | deslizamientos Ni–Pa y Ma–Re |
| [Chhayanat](https://autrimncpa.wordpress.com/chhayanat/) | respaldada | Re abordado desde Ga; deslizamiento Pa–Re |
| [Darbari kanada](https://autrimncpa.wordpress.com/darbari-kanada/) | respaldada | oscilación lenta de Ga como movimiento entre Re y Ga |
| [Deshi](https://autrimncpa.wordpress.com/deshi/) | matizable, corregida | Para la ficha, Re es centro melódico y nota inicial; el reposo es Pa. No habla de alargar Re en los finales |
| [Deshkar](https://autrimncpa.wordpress.com/deshkar/) | respaldada | Dha y Pa, registro alto, contraste con Bhupali |
| [Devgiri bilaval](https://autrimncpa.wordpress.com/devgiri-bilaval/) | respaldada | Ga y Dha importantes; Ga y Pa reposos |
| [Dhanashri](https://autrimncpa.wordpress.com/dhanashri/) | respaldada | Re posible al subir cerca del Sa agudo |
| [Durga](https://autrimncpa.wordpress.com/durga/) | respaldada | Sa y Ma importantes, Pa reposo, registro medio |
| [Gaud malhar](https://autrimncpa.wordpress.com/gaud-malhar/) | matizable, corregida | El Ga rebajado pertenece a otra variante; el texto invitaba a buscarlo en estas grabaciones |
| [Gaud sarang](https://autrimncpa.wordpress.com/gaud-sarang/) | respaldada | Ga inicia y cierra; Pa reposo; Dha débil |
| [Gorakh kalyan](https://autrimncpa.wordpress.com/gorakh-kalyan/) | matizable, corregida | La ficha afirma que la composición presentada contiene Pa; el condicional ocultaba ese dato |
| [Gujari todi](https://autrimncpa.wordpress.com/gujari-todi/) | respaldada | Re y Dha centros; cierre Re–Ga–Re–Sa |
| [Gunakri](https://autrimncpa.wordpress.com/gunakri/) | respaldada | Re y Dha oscilan como en Bhairav; Ma–Re |
| [Hamir](https://autrimncpa.wordpress.com/hamir/) | respaldada | Dha y zona alta; Ma natural al subir, ambos al bajar |
| [Hansadhvani](https://autrimncpa.wordpress.com/hansadhwani/) | matizable, corregida | Re no está en la mitad superior de la octava media; la ficha da dos hechos distintos que se habían unido |
| [Hindol](https://autrimncpa.wordpress.com/hindol/) | matizable, corregida | La ficha tiene tres interpretaciones, no una, y describe Ni como inflexión de Dha |
| [Jaijaivanti](https://autrimncpa.wordpress.com/jaijaivanti/) | respaldada | Ni natural al subir, rebajado con Dha; dos Ga |
| [Jaitshri](https://autrimncpa.wordpress.com/jaitashri/) | respaldada | subida que omite notas y bajada completa |
| [Jaunpuri](https://autrimncpa.wordpress.com/jaunpuri/) | respaldada | relación discutida con Asavari; Ni al subir |
| [Jhinjhoti](https://autrimncpa.wordpress.com/jhinjhoti/) | matizable, corregida | Era circular: la actuación de Bhawalkar es la de Kambhoji |
| [Kambhoji](https://autrimncpa.wordpress.com/kambhoji/) | respaldada | remite a Jhinjhoti; 222 s (3:42) coincide y la ficha dice que llega a Pa sin Ma |
| [Jogiya](https://autrimncpa.wordpress.com/jogiya/) | respaldada | Ga y Ni breves al bajar y ausentes al subir |
| [Jogkauns](https://autrimncpa.wordpress.com/jogkauns/) | respaldada | Ga natural al subir, rebajado al bajar; sin Re |
| [Jog](https://autrimncpa.wordpress.com/jog/) | respaldada | dos Ga y alternancia en los finales |
| [Kafi](https://autrimncpa.wordpress.com/kafi/) | respaldada | Ga y Ni principales; Re y Pa reposos; Ga oscila |
| [Kalashri](https://autrimncpa.wordpress.com/kalashri/) | respaldada | Re ausente al subir y marcado al bajar; Ma en el cierre |
| [Kalavati](https://autrimncpa.wordpress.com/kalavati/) | respaldada | Sa y Pa; Ga y Ni sostenidos; Ni oscila |
| [Kamod](https://autrimncpa.wordpress.com/kamod/) | respaldada | Ga evitable al subir pero presente en giros |
| [Kedar](https://autrimncpa.wordpress.com/kedar/) | respaldada | Ma natural oscilado; movimiento indirecto |
| [Khamaj](https://autrimncpa.wordpress.com/khamaj/) | respaldada | Ni natural al subir, rebajado al bajar; Pa reposo |
| [Khat](https://autrimncpa.wordpress.com/khat/) | respaldada | Re rebajado al cerrar; Ga natural al subir y rebajado al bajar |
| [Lalita gauri](https://autrimncpa.wordpress.com/lalita-gauri/) | respaldada | dos Ma en frases de Lalit; Pa presente |
| [Lalita sohni](https://autrimncpa.wordpress.com/lalita-sohini/) | respaldada | Ma natural tras el elevado al bajar; cercano a Sohini |
| [Lalit](https://autrimncpa.wordpress.com/lalit-lalat/) | respaldada | dos Ma sin Pa; Dha natural en parte del dhrupad |
| [Madhuvanti](https://autrimncpa.wordpress.com/madhuvanti/) | respaldada | Ga con oscilación ligera; Pa reposo; Re y Dha sostenidos |
| [Malkauns](https://autrimncpa.wordpress.com/malkauns/) | respaldada | tanpura en Ma; movimiento lento |
| [Maru bihag](https://autrimncpa.wordpress.com/maru-bihag/) | respaldada | Ma elevado en ambas direcciones; natural escaso |
| [Marva](https://autrimncpa.wordpress.com/marva/) | respaldada | Re y Dha importantes; contraste con Puriya |
| [Megh](https://autrimncpa.wordpress.com/megh-megh-malhar/) | respaldada | toque de Ma en Re; variantes con Dha, dos Ni o Ga oscilante |
| [Miyan ki malhar](https://autrimncpa.wordpress.com/miyan-ki-malhar/) | respaldada | Ga oscilante al bajar, dos Ni; alap y composición numerados desde cero por separado |
| [Miyan ki todi](https://autrimncpa.wordpress.com/miyan-ki-todi/) | respaldada | descenso directo y cierre Re–Ga–Re–Sa, común con Gujari |
| [Multani](https://autrimncpa.wordpress.com/multani/) | respaldada | Ga con Ma; reposos Sa y Pa; Re y Dha omitidos al subir |
| [Nand](https://autrimncpa.wordpress.com/nand/) | respaldada | zigzag al bajar; Re destacado y ausente al subir |
| [Nat bhairav](https://autrimncpa.wordpress.com/nat-bhairav/) | respaldada | Re y Ga de Nat, Dha oscilante de Bhairav |
| [Nayaki kanada](https://autrimncpa.wordpress.com/nayaki-kanada/) | respaldada | dos usos de Ga; Dha omitido salvo en otros autores |
| [Patdip](https://autrimncpa.wordpress.com/patdip/) | respaldada | Ni natural inicia frases; Dha vuelve al bajar |
| [Pilu](https://autrimncpa.wordpress.com/pilu/) | respaldada | paleta ampliada en géneros ligeros; Ga y Ni según dirección |
| [Puriya dhanashri](https://autrimncpa.wordpress.com/puriya-dhanashri/) | respaldada | Pa evitado al subir pero posible final |
| [Puriya](https://autrimncpa.wordpress.com/puriya/) | respaldada | inicio en Ni grave; Ga y Ni; contraste con Marva |
| [Purvi](https://autrimncpa.wordpress.com/purvi/) | respaldada | inicio en Ni grave; Pa como final de subidas |
| [Rageshri](https://autrimncpa.wordpress.com/rageshri-rageshvari/) | respaldada | tanpura en Ma; Re oblicuo al bajar |
| [Ramkali](https://autrimncpa.wordpress.com/ramkali/) | respaldada | oscilaciones menos marcadas que en Bhairav |
| [Shahana](https://autrimncpa.wordpress.com/shahana-shahana-kanada/) | respaldada | Ga rebajado en ambas direcciones y al cerrar |
| [Shankara](https://autrimncpa.wordpress.com/shankara/) | respaldada | Ga y Ni reposos; Dha oblicuo al subir |
| [Shivmat bhairav](https://autrimncpa.wordpress.com/shivmat-bhairav-shiv-bhairav/) | respaldada | como Bhairav salvo frases con Ga y Ni rebajados |
| [Shri](https://autrimncpa.wordpress.com/shri/) | respaldada | subida sin Ga ni Dha; bajada en zigzag; Ga entre dos Re |
| [Shuddh kalyan](https://autrimncpa.wordpress.com/shuddh-kalyan/) | respaldada | subida como Bhupali y bajada como Kalyan |
| [Shuddh sarang](https://autrimncpa.wordpress.com/shuddh-sarang/) | respaldada | Ma elevado al subir; natural hacia Re |
| [Shyam kalyan](https://autrimncpa.wordpress.com/shyam-kalyan/) | respaldada | Ma elevado y Ni importantes; Ma natural hacia Re |
| [Sohini](https://autrimncpa.wordpress.com/sohini-sohni/) | respaldada | Re medio débil y Re agudo prominente |
| [Sur malhar](https://autrimncpa.wordpress.com/surdasi-malhar-sur-malhar/) | respaldada | Pa y Sa agudo; Dha y Ni rebajado al bajar |
| [Tilak kamod](https://autrimncpa.wordpress.com/tilak-kamod/) | respaldada | deslizamiento Pa–Sa agudo; frases oblicuas |
| [Tilang](https://autrimncpa.wordpress.com/tilang/) | respaldada | Re admitido solo en el agudo |
| [Yaman kalyan](https://autrimncpa.wordpress.com/yaman-kalyan/) | respaldada | como Yaman, con Ma natural ocasional; Pa reposo |
| [Yaman](https://autrimncpa.wordpress.com/yaman/) | matizable, corregida | La ficha sitúa Sa y Pa como finales de frases ascendentes, no de bajadas |

`ui/autrim.json` guarda una copia de estas preguntas. Se regeneró con `corpus.py` y ya contiene los textos corregidos.

## 4. Discrepancias de `ui/ragas.json`

Las horas y los intérpretes ya están corregidos: 24 horas y 10 listas de intérpretes. Las tablas conservan lo que había antes. Siguen siendo 84 entradas con las mismas claves.

**Notas.** No se editaron. Las 84 entradas coinciden con las fichas. Tres pierden un matiz: Chhayanat (Ma elevado), Madhuvanti (Ni rebajado) y Pilu (Dha rebajado) llevan esas notas entre paréntesis en AUTRIM, como ocasionales.

**Entradas.** Kambhoji no está en el archivo: `estudio.js` la añade al abrir la app. Además, `escucha.tsv` escribe «Lalita sohni» y `ragas.json` «Lalita sohini». `corpus.py` ya compensa la diferencia.

**Horas.**

| Raga | `ragas.json` antes | Ficha |
|---|---|---|
| Deshi | vacío | Mañana |
| Ahir bhairav, Bairagi | de madrugada, tras salir el sol | Primera hora de la mañana, tras salir el sol. El texto actual se contradice |
| Basant mukhari, Bhairav, Bhupal todi, Bibhas, Gunakri, Nat bhairav, Ramkali, Shivmat bhairav | de madrugada | *Early morning*: mejor «a primera hora de la mañana» |
| Basant | en primavera | También de noche, tarde, todo el año |
| Bahar | en primavera | Fuera de la primavera, hacia medianoche |
| Bhairavi | por la mañana, según la tradición | Se acepta a cualquier hora |
| Jogiya | por la mañana | A menudo a cualquier hora, por su uso en géneros ligeros |
| Hindol | hacia medianoche | Algunos músicos lo cantan al atardecer |
| Kafi | bien entrada la noche | También a cualquier hora en el mes de Phagun, por Holi |
| Gaud malhar, Megh, Miyan ki malhar, Sur malhar | en la estación de lluvias | En esa estación, a cualquier hora |
| Lalita sohini, Madhuvanti, Tilak kamod | al final del día | *Late evening*: «al final de la velada, ya de noche» |

La hora de Lalita sohini es una estimación de los propios autores a partir de la práctica. En Hansadhvani y Jog advierten que la tradición del sur no asigna horas.

Kalashri sigue sin hora porque la ficha dice que no hay información.

**Intérpretes (`por`), situación anterior.**

- Vacío en Alhaiya bilaval (Asanare, Bhide y Kashalkar), Asavari (Kashalkar), Bahaduri todi (Aslam Khan), Basant (Talwalkar), Megh (Sahasrabuddhe) y Shuddh kalyan (Mashkoor Ali Khan).
- Incompleto en Gaud malhar (falta Asanare), Jaunpuri (falta Aslam Khan) y Shri (falta Sahasrabuddhe).
- Mashkoor Ali Khan aparece repetido en Shivmat bhairav.

**Fichas pedidas aparte.** Abhogi, Bibhas y Lalit coinciden en notas, hora, intérprete, composición y tala. [Kambhoji](https://autrimncpa.wordpress.com/kambhoji/) solo contiene una remisión a [Jhinjhoti](https://autrimncpa.wordpress.com/jhinjhoti/), donde está el dhrupad de Bhawalkar. Por eso no tiene vídeo propio en `fuentes.json`. En Bihagda, un comentario de un lector sostiene que la grabación es «Ek Nishad Bihagda». Es una opinión sin contrastar. La ficha ya avisa de que existen tres variedades.

## 5. Bibliografía

Datos según [Bibliography](https://autrimncpa.wordpress.com/bibliography/). La disponibilidad se comprobó solo en el buscador de archive.org y en repositorios. No se abrió ni descargó ninguna copia.

Que un libro esté en archive.org no prueba que sea legal copiarlo. Varias etiquetas CC0 las puso quien subió el archivo y no son creíbles en obras modernas.

### Con copia localizada

| Obra | Copia | Situación legal (inferencia) |
|---|---|---|
| S. M. Tagore, *Six principal rag-s* (1877; reed. 1982) | [archive.org](https://archive.org/details/in.ernet.dli.2015.195944), ed. de 1877 | Dominio público, muy probable |
| V. N. Bhatkhande, *Kramik pustak mala* I–VI (1920–1937; AUTRIM cita ediciones de 1952 a 1999) | [Parte 1](https://archive.org/details/hindustani-sangeet-paddhati-kramik-pustak-malika-part-1) y [Parte 2, 1956](https://archive.org/details/dli.ernet.428121). No se localizaron III–VI | El autor murió en 1936: texto original probablemente libre en India. Notas y ediciones posteriores, no necesariamente |
| Sharangdev, *Sangit ratnakar* (AUTRIM cita las trad. de Shringy y Sharma, 1991 y 1996, y de Tarlekar, 1975) | [Vol. I, 1943](https://archive.org/details/in.ernet.dli.2015.282758) y [vol. IV, 1953](https://archive.org/details/dli.ernet.51656), otra edición | Texto antiguo libre. Las traducciones citadas, no |
| Bharat, *Natyashastr* (ed. M. Ghosh, 1967) | [Vol. I, 1967](https://archive.org/details/in.ernet.dli.2015.408259) | Texto antiguo libre. Traducción sin aclarar |
| O. C. Gangoly, *Ragas and raginis* (1947) | [Vol. I, 1935](https://archive.org/details/in.ernet.dli.2015.234385) | Sin aclarar. No darla por libre |
| B. Subba Rao, *Raga nidhi* I–III (1956, 1964, 1965) | [Vol. 1](https://archive.org/details/raganidhiacomparativestudyofhindustanikarnatikragassubbaraob.vol1) y [vol. 3](https://archive.org/details/raganidhiacomparativestudyofhindustanikarnatikragassubbaraob.vol3) | CC0 puesta por quien la subió. No verificada |
| O. Thakur, *Sangitanjali* I–VI (1938–1962) | [Parte I, 1953](https://archive.org/details/in.ernet.dli.2015.309148) y [parte V, 1958](https://archive.org/details/in.ernet.dli.2015.309146) | Sin aclarar |
| N. A. Jairazbhoy, *Rags of north Indian music* (1995) | Hay una copia subida por un usuario | Obra protegida. No enlazar ni usar esa copia |
| W. Kaufmann, *The Ragas of North India* (1968; reimp. 1993) | [Ficha, ed. de 1984](https://archive.org/details/ragasofnorthindi0000kauf_k7k0) | Protegida. Consultar solo como permita el sitio |
| W. van der Meer, «Theory and practice of intonation in Hindustani music», *The Ratio Book* (AUTRIM da 2000; el repositorio, 2001, pp. 50–71) | [Registro de la Universidad de Ámsterdam](https://www.dare.uva.nl/id/e22e6b18-469c-4580-bbc2-04e10265e3fd) | No consta texto abierto en el registro |

### Sin comprobar una copia abierta legal

- J. Arnold y B. Bel, «A scientific study of north Indian music», *NCPA Quarterly Journal* XII (2-3), 1983, pp. 39–54.
- J. Bor, trabajo en *NCPA Quarterly Journal* XV-XVI, 1986-87, pp. 1–183. AUTRIM le da el mismo título que al anterior; puede ser una errata.
- J. Bor y otros, *The Raga guide*, Nimbus, 1999.
- K. C. D. Brihaspati, *Bharat ka sangit siddhant*, 1959.
- J. Kippen, «Hindustani tala», *Garland Encyclopedia* 5, 1999, pp. 81–116.
- M. Levy, *Intonation in north Indian music*, Biblia Impex, 1982.
- Matang, *Brhaddeshi*, ed. P. Sharma, IGNCA, 1992.
- Nanyabhupal, *Bharatabhashya*, ed. B. Singh, 1984.
- Narad, *Sangit makarand*, ed. L. Garg, 1978.
- J. D. Patki, *Aprakashit rag* 1–3, 1971 y 1975.
- V. Patwardhan, *Rag vidnyan* II, V, VI y VII, ediciones de 1962 a 1971.
- H. Powers, «India», *New Grove* IX, 1980, pp. 69–141.
- H. Powers y R. Widdess, *Oxford Music Online*, 2007. Acceso por suscripción.
- A. Ranade, *Keywords and concepts*, Promila, 1980.
- S. Rao, *Aesthetics of Hindustani Music: An Acoustical Study*, Marsella, 1990.
- S. Rao, *Acoustical perspective on raga-rasa theory*, Munshiram Manoharlal, 2000.
- S. Rao y W. van der Meer, «The construction, reconstruction and deconstruction of shruti», en *Hindustani music*, Manohar, 2010, pp. 673–696. Van der Meer enlaza una copia en Academia.edu desde [Comments](https://autrimncpa.wordpress.com/comments/). No se abrió.
- S. Ratanjankar, «Shruti as a unit of measurement», 1961, pp. 226–228.
- V. Roy Choudhury, *Rag vyakaran*, 1981.
- G. Ruckert y R. Widdess, «Hindustani raga», *Garland Encyclopedia* 5, 1999, pp. 52–80.
- D. Rycroft, «Musical bow», *New Grove* 12, 1980.
- J. Shah, *Malhar ke prakar*, 1969; *Kanada ke prakar*, 1972; *Bhairav ke prakar*, 1991.
- P. L. Sharma, «Rasa theory and Indian music», *Sangeet Natak* 16, 1970, pp. 57–64; «Raga and rasa», 1981, pp. 528–530.
- J. Singh, «The concept of rasa», 1957.
- *Taittiriya Upanishad*, ed. W. Pansikar, 1923.
- G. Tembe, *Kalpana sangit*, sin fecha.
- M. Thakurdas, *Rag darshan* I–II, 1987 y 1988.
- W. van der Meer, *Hindustani music in the 20th century*, Nijhoff, 1980.
- R. Widdess, *The ragas of early Indian music*, Clarendon, 1995.

## 6. No verificado

- **«What You Hear Isn't What You See»** (Van der Meer y Rao, FRSM 2006). Es el artículo clave sobre los límites de la gráfica. El enlace de AUTRIM está caído y [Academia.edu](https://www.academia.edu/340912) rechazó la consulta. Solo se vio un resumen de buscador.
- **thoughts4ideas.eu**, antigua web de Van der Meer con el manual y el artículo sobre Ga en Darbari. El dominio está en venta. La copia local del manual conviene conservarla.
- **[Reseña francesa de Music in Motion](https://core.ac.uk/download/268176297.pdf)**. El servidor rechazó la consulta.
- El boletín ISTAR 3-4 (pp. 54–59), que describe el MMA. Está enlazado desde la portada y no se abrió.
- Las páginas antiguas de Comments.
- Contenido musical y tiempos en los vídeos: no se escuchó ni se vio ninguno.

**Derechos.** El sitio declara el material protegido y pide permiso previo para copiarlo o distribuirlo. En [Booklet](https://autrimncpa.wordpress.com/booklet/), Van der Meer añade que el acuerdo con los artistas impide ofrecer descargas y que los originales para investigación se piden a través de instituciones. Nāda debería enlazar a las fichas y no redistribuir vídeos ni curvas copiadas.
