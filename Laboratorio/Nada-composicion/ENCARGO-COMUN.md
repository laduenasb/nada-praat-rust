# Encargo común (leer entero antes de empezar)

Proyecto Nāda: app de Windows que mide melodías indostánicas (pantalla Maestros) y compone (pantalla Componer). Raíz R = `C:\Users\Usuario\Documents\Codex\Indian Classic Music`. Objetivo de esta ronda: que Componer aprenda de las 14 h de canto ya medidas y componga mejor música nueva.

## Reglas
- Escribe SOLO en tu carpeta `R/Laboratorio/Nada-composicion/<la tuya>/`. No toques `Nada - app`, `Nada - codigo`, `Nada - Estudio`, `Videos de ragas`, `medidas*`, `traza-autrim`, ni la biblioteca personal (%LOCALAPPDATA%\Nada). Si crees que hay que cambiar código, entrégalo como módulo o parche en tu carpeta; lo integra quien coordina.
- No descargues música ni vídeos, no publiques nada, no envíes datos del usuario ni del proyecto fuera. Buscar y leer páginas web sí.
- **No copiar interpretaciones.** Los cantos son de sus autores. Se aprenden estadísticas y reglas; no se guarda ni se reproduce ninguna frase larga de una grabación como material para componer. Los n-gramas de hasta 4 notas son aceptables como estadística.
- No inventes. Separa siempre: medido / fuente con enlace / inferencia tuya. Da n, margen y limitaciones. Un resultado negativo es útil: dilo. Nada de «mejor» sin una prueba con intérprete o raga no visto.
- El usuario no tiene oído entrenado y ningún modelo puede oír: decidid con medidas y fuentes.
- Otros 5 agentes trabajan a la vez: usa como mucho 2 procesos en paralelo y menos de 700 MB. Cada script debería acabar en torno a un minuto. No mates procesos que no sean tuyos. No lances más agentes.
- Python con `export PYTHONUTF8=1`; hay numpy, no scipy ni PIL. Node 20 disponible. ffmpeg también. Bash y PowerShell. No es un repositorio git.
- Informe final en español, breve (una página): qué hallaste, cifras, qué recomiendas integrar y con qué archivo exacto, qué no se sostiene, qué queda sin comprobar.

## Datos
- `Laboratorio/Nada-ragas/catalogo.json`: 112 vídeos (`archivo`, `resultado`=NNN.json). `Nada - app/ui/autrim.json`: por archivo raga, intérprete, `form`, `tal`, `scale` (letras S r R g G m M P d D n N, m=Ma natural, **M=Ma tivra**), `cues` [ini,fin,temas] ya en reloj del vídeo, `duplicate` (hay 1 copia: descártala).
- `Laboratorio/Nada-ragas/medidas-eje/NNN.json`: medida de Nāda. Cuadro de 10 ms, `n` cuadros. En base64: `c` int16 = cents×10 sobre `sa`; `e` uint8 = 0 nada suena, 1 firme, 2 dudoso, 3 PRAAT discrepa; `f` uint8 = fuerza. Usa e>0, y repite lo importante solo con e==1.
- `Laboratorio/Nada-ragas/traza-autrim/NNN.json`: curva que dibujó AUTRIM (`c` int16 cents×10, ≤-32000 = vacío) y tiempos en segundos `sam`, `khali`, `vibhag`; `valido` = tramos en que el vídeo enseña la curva. En Rupak el sam ya está convertido desde khali.
- `Nada - app/ui/notas.js` convierte curva en notas en Node (`Notas.abre`, `aplica(D,[])`, `saca(D)`): úsalo para que todos contemos igual las notas. Una «nota» es altura quieta; `k:1` es un toque.
- Cautelas: acuerdo con AUTRIM 98 %, no verdad; falta ~7 % de lo que dibujan; hay errores de octava en Uday Bhawalkar (~2 %, Miyan ki malhar 6 %); la mayoría de ragas tiene UN solo intérprete, así que estilo y raga se confunden. Los vídeos son extractos de 7 a 14 min, no conciertos completos.

## El compositor actual
`Nada - codigo/src`: `ragas.js` (gramática a mano de 9 ragas; **ahí M = Ma natural y m = Ma tivra, al revés que en los datos**), `compositor.js` (partitura), `interprete.js` (pronunciación: curvas), `auditor.js`, `ajustes.js`, `fisica.js`/`solista.js`/`sinte.js` (sonido), `app.js`/`pagina.html` (pantalla). Cárgalo en Node como `Nada - codigo/pruebas/cargar.cjs`. Historia y decisiones: `Nada - codigo/LEEME - Debate con Astra 6.3.md`; notas en `Investigacion hindustanica/*.md`. Restricción clave: `componer(sesión)` es pura, reproducible por semilla, y un gesto no cambia lo ya sonado.
