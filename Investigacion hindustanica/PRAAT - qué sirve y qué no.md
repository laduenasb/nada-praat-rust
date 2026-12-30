# PRAAT y AUTRIM: qué sirve y qué no

25 de diciembre de 2026. Claude leyó y midió; Astra 6.3 leyó otras fuentes y revisó. Nāda no se ha modificado en esta etapa.

## Qué es cada cosa

- **PRAAT** analiza sonido: mide la altura, dibuja curvas, guarda marcas y puede cambiar la altura de una grabación. No compone.
- **AUTRIM** es el proyecto de Suvarnalata Rao y Wim van der Meer. Graba cada músico con su micrófono, analiza la pista de voz con PRAAT y marca el tala a mano ([método](https://autrimncpa.wordpress.com/)).
- Su material está protegido: piden permiso para copiarlo. Aquí se usa su método, no sus vídeos ni sus gráficas.

## Lo que ya resolvieron otros

| Trabajo | Qué aporta | ¿Se aprovecha? |
| --- | --- | --- |
| [Rao y van der Meer, movimientos rápidos](https://www.academia.edu/340912/) (lo leyó Astra) | En un taan, la nota que se oye puede ser la cresta de la curva, un punto intermedio o una altura apenas alcanzada | Sí. Nāda trata curva y nota oída como si fueran lo mismo |
| [Viraraghavan y otros, 2017](https://zenodo.org/records/1417837) (lo leyó Claude) | Separa notas quietas y transiciones en 84 conciertos carnáticos. Las transiciones duran unos 100 ms y más del 90 %, menos de 400 | Sí, el método. Las cifras son de otra tradición |
| [Ranjani y otros, 2017](https://archives.ismir.net/ismir2017/paper/000061.pdf) (Claude, en parte) | Basta conservar los puntos de giro de la curva para que se parezca mucho a la original (88,9 de 100) | Sí. Incluye pruebas de escucha con músicos indostánicos |
| [Subramanian, Thodi](https://carnatic2000.tripod.com/thodigamakam.pdf) (lo leyó Astra) | La altura de Ga cambia según las notas vecinas | Solo el método |
| [Chiruthapudi, 2022](https://archives.ismir.net/ismir2022/latebreaking/000022.pdf) (Claude) | En el sitar real, una cuerda simpática sigue sonando en la nota de partida del meend | Para el sitar. No para la rudra veena |
| [Saraga](https://mtg.github.io/saraga) | 108 grabaciones indostánicas; 53 con frases anotadas a mano | Pendiente: 4,1 GB y licencia no comercial. No vimos veena |
| [Manual de PRAAT para musicólogos](https://www.academia.edu/95222068/Praat_manual_for_musicologists) (Claude lo leyó entero en la copia aportada) | Tres scripts, cómo limpiar la curva y cómo ver la afinación | Sí. Ver la sección siguiente |

## Prueba con altura conocida

Se usó audio de Nāda, cuya curva se conoce: seis trozos de veena y seis de flauta, sarangi y sitar, con tanpura y percusión.

| Medidor, veena | Da un valor | Acierta cuando lo da |
| --- | --- | --- |
| El nuestro | 82 % | 94 % |
| PRAAT, ajuste recomendado para habla | 73 % | 70 % |
| PRAAT, autocorrelación ajustada | 98 % | 75 % |
| PRAAT, suma de subarmónicos | 87 % | 88 % |
| El nuestro y la suma de subarmónicos coinciden | 68 % | **98 %** |

- A solas, PRAAT acierta más del 98 % en flauta, sarangi y sitar. Lo que lo confunde es la mezcla. Por eso AUTRIM graba cada músico aparte.
- **Nuestro medidor tenía un sesgo:** pierde el 26 % de las notas quietas de la veena, porque las toma por tanpura, y solo del 3 al 6 % de las que se mueven.
- Exigir coincidencia también sesga: Astra vio que en los saltos más rápidos solo queda el 29 %. Sirve para la afinación, no para contar gamaks.
- Límite: es sonido de Nāda, el terreno de nuestro medidor. Tampoco incluye notas muy graves.

## El manual de van der Meer

31 páginas, edición de enero de 2023. Sus tres scripts están copiados y probados en `Laboratorio/Wim-Lalit`; coinciden literalmente con el PDF. **No son el paquete interno de AUTRIM.**

| Script | Qué hace |
| --- | --- |
| 1 | Mide la altura cada milisegundo, pone Sa en cero y dibuja la curva sobre las notas de Bhairavi |
| 2 | «Tonagrama» de un fragmento: cuánto suena cada altura, con precisión de un cent |
| 3 | El mismo tonagrama para una pieza larga, con una medida cada 10 milisegundos |

**Avisos del autor que nos afectan**

- PRAAT necesita una melodía a solas. Con cuerdas simpáticas fuertes, como sitar y sarangi, dice que funciona mal o no funciona.
- Los saltos de octava y de quinta son frecuentes. Él los corrige a mano.
- Hay que elegir el rango para cada voz. En su ejemplo: de una cuarta bajo Sa a una octava sobre Sa.
- Pide declarar todo lo hecho a mano, para que el análisis no sea una caja negra.

**Sus ajustes en nuestra prueba.** Veena con tanpura y tambor: aciertan el 75 % (script 1) y el 75 % (scripts 2 y 3); el nuestro, el 94 %. Junto con el nuestro llegan al 95 %; la suma de subarmónicos, al 98 %. No los usamos en sus condiciones: él parte de una voz a solas, ajusta el rango y corrige a mano. Su ajuste estricto con correlación cruzada casi nunca inventa una altura, pero solo da valor el 17 % del tiempo.

**Su tonagrama, aplicado a Nāda.** Altura de las notas sostenidas, en cents desde Sa:

| Raga | Audio | Ga | Ma | Dha | Ni |
| --- | --- | --- | --- | --- | --- |
| Yaman | Veena real, dos tramos | 396 y 392 | 616 y 641 | 895 y 891 | 1109 y 1095 |
| Yaman | Veena de Nāda, dos piezas | 384 y 385 | 590 y 583 | 888 y 892 | 1090 y 1089 |
| Malkauns | Voz NCERT | 312 | 499 | 811 | 1016 |
| Malkauns | Sarangi de Nāda, dos piezas | 311 y 315 | 493 y 494 | 800 y 798 | 1000 y 1002 |

En Yaman, Ga y Ni de Nāda suenan entre 5 y 20 cents más graves que en esa veena. No se ha cambiado: es un solo intérprete, el raga se identificó por sus notas y otras fuentes sitúan Ga en 386. El Ma de Yaman no es comparable: apenas suena en Nāda y varía mucho en la real. Malkauns no es una prueba independiente, porque esa misma grabación ya había servido para ajustar Nāda.

## Grabaciones reales

Trozos de 20 segundos. «Coinciden» indica cuánto de lo que mide nuestro medidor confirma PRAAT.

| Audio | Coinciden | Nota quieta | Tamaño del vaivén |
| --- | --- | --- | --- |
| Veena rápida real sin tambor, `download (4)` | 83 % | 72 % | 165 cents |
| Veena rápida de Nāda | 93 % | 62 % | 189 cents |
| Veena rápida de Nāda con ruido añadido | 93 % | 62 % | 193 cents |
| Veena lenta real, `download` | 76 % | 85 % | 88 cents |
| Veena real con tambor, `download (3)` | **56 %** | no fiable | no fiable |

La nota quieta y el vaivén se miden solo donde ambos coinciden.

**Qué sugiere:** la veena rápida de Nāda quizá se mueve demasiado y reposa poco. Es lo contrario de lo que se buscó en la etapa anterior, guiada por el medidor sesgado. **No está demostrado:** en la real los dos medidores solo coinciden en la mitad del tiempo, y es una sola grabación.

`download (3)` no debería guiar decisiones de altura.

## Un fallo que depende de la duración

El método de subarmónicos (SHS) de PRAAT 7.0.04 puede dejar sin valor cerca del 45 % de una melodía según la duración exacta del archivo y el suelo elegido. En Bhatiyar completo, con suelo de 97 Hz faltaba el 45 % y con 73 Hz, el 13 %. Parece deberse a dónde cae el centro de cada ventana, pero no se ha comprobado en el código de PRAAT.

**Remedio:** medir dos veces, alargando el archivo 0,4 ms, y quedarse con la que da más valores. El acuerdo con nuestro medidor sube de 48 a 75 %.

## Cómo se ejecuta

- Un script se lanza sin ventana con `Praat.exe --run script.praat argumentos`.
- PRAAT 7 exige `--FULL-TRUST` para que un script guarde audio. Úsalo solo con scripts que conozcas.
- Los nuestros están en `Nada - codigo/prueba ciega/praat/`: `altura` mide, `dibuja` hace la gráfica, `marcas` pone el tala y sube la altura, `tona.py` calcula el tonagrama. Las pruebas en Python esperan los audios temporales con los que se hicieron.
- **ExperimentMFC** no analiza música: hace pruebas de escucha. Se abre desde la ventana de PRAAT con «Read from file...» y «Run». Serviría para que conocedores comparen Nāda con grabaciones reales.

## Orden acordado con Astra

1. Marcar a mano unos 60 trozos cortos de las grabaciones reales para saber qué medidor acierta en ellas.
2. Corregir nuestro medidor para que no pierda notas quietas.
3. Volver a medir y decidir entonces si la veena debe reposar más.
4. Distinguir en Nāda la curva de la nota que se oye.
5. Prueba de escucha con personas que conozcan los ragas.
