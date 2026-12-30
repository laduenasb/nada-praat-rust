# Familias de taans en madhya y drut

Resultado negativo. Dejé `PF.alankar:0` en `src/compositor.js`. Con valor 1 se activa el cuarto intento, el único confirmado. Con 0 se reproduce la base.

## Diseño

Según AUTRIM/NCPA, [Melodic Concepts](https://autrimncpa.wordpress.com/melodic-concepts/) y [Elements of Performance](https://autrimncpa.wordpress.com/elements-of-performance/), citados en a20.md, §6. Los parámetros y la búsqueda son decisiones de implementación.

- Se enumeran motivos de 3 a 5 notas y traslados de uno a tres grados en ambos sentidos. Cada paso, incluida la unión, exige grado inicial e intervalo dirigido atestiguados en cel o pak siguiendo los kan como en va. Se filtran prohibiciones, vecindad, registro y nyas. Si falla la búsqueda se usa carrera.
- Se elige el contorno de la continuación, se extiende el tema familiar o se varía tras el par y se elige aparte la agrupación acentuada (3+3+2, 4+3, 5+3 o 2+3+4). Si la serie alcanza un sam libre se cuenta hacia atrás desde él y la nota final se fija en ese instante. Se respetan los espacios de mukhda y tihai.
- El interruptor también cambia la frecuencia y partición de series en madhya y la proporción de ataque directo. La comparación mide el conjunto. Compartir el generador aleatorio puede cambiar decisiones posteriores. La validez local de los enlaces no garantiza por sí sola el chalan de una frase completa.

## Medición emparejada

PowerShell, PYTHONUTF8=1, Node y Python con NumPy locales. Se añadió `--json` para leer cuatro decimales. Desarrollo en lotes de 27 piezas. Se usó este comando con s1,s2,s3 y para el cuarto también con s4,s5,s6.

```
python juez/juez.py src --semillas s1,s2,s3 --contra base --ragas Bhairav,Deshkar,Todi,Bhimpalasi,Marwa,Yaman,Bhoopali,Kamod,Malkauns --formas khayal --sin-copia
```

Confirmación única con v1,v2,v3,v4 y detección de copias, sin usar reserva. A y B son distancias. Las tres últimas columnas son porcentajes. Vaivén corresponde a a_idayvuelta vivo. Entre semillas incluye lento y vivo.

| Lote | Variante | A | B | E vivo | Vaivén | Entre semillas |
|---|---|---:|---:|---:|---:|---:|
| s1–3 | base | 1,4344 | 1,6414 | 9,24 | 37,30 | 17,08 |
| s1–3 | 1 | 1,4459 | 1,6290 | 9,97 | 33,92 | 16,42 |
| s1–3 | 2 | 1,4414 | 1,6506 | 10,52 | 31,07 | 17,02 |
| s1–3 | 3 | 1,4373 | 1,6554 | 8,81 | 35,04 | 15,82 |
| s1–3 | 4 | 1,4466 | 1,6450 | 8,37 | 37,22 | 16,73 |
| s4–6 | base | 1,4510 | 1,6515 | 9,27 | 37,22 | 15,62 |
| s4–6 | 4 | 1,4528 | 1,6709 | 8,48 | 37,60 | 15,63 |
| v1–4 | base | 1,4664 | 1,6141 | 10,08 | 39,72 | 15,90 |
| v1–4 | 4 | 1,4828 | 1,6278 | 9,18 | 39,76 | 16,18 |

1. Pares trasladados con cola libre y acentos. Ganancia pequeña.
2. Tema compartido de hasta 14 notas, series más largas y frecuentes en madhya, más ataque directo. Mejor E de desarrollo, lejos del 17 %. La extensión permitía bucles mecánicos.
3. Paso cercano a 0,20 s y menos cortes. Cayó E. Observé secuencias de tres notas en bucle en las colas, entre otros en Yaman y Bhairav.
4. Recuperé el paso original y descarté extensiones que repiten un grupo de cuatro notas durante la carrera. Elegí confirmar esta versión para evitar premiar bucles. E retrocedió en ambos lotes y en confirmación. El vaivén incumplió el límite en s4–6 y v1–4.

En confirmación A y B empeoraron 0,0164 y 0,0137, dentro del margen. Cero copias en 108 extractos por versión, un aviso en base y ninguno con alankar. Auditor 36/36 en ambas y 27/27 en cada lote de desarrollo. E lento pasó de 17,62 a 17,68 % según este juez, que mide los primeros 250 ataques sin repeticiones contiguas tras interpretar y degradar.

## Controles adicionales en memoria

Con s4, khayal, voz y 30 minutos en los 21 ragas, sin errores nuevos frente a base. Se comprobaron con va los enlaces internos de 192 finales rápidos coincidentes con sam. En Yaman s2, 30 minutos, las cuatro formas reprodujeron base al apagar el interruptor y fueron deterministas al encenderlo. Dhrupad y contemplativa quedaron idénticas. En khayal e instrumental se compararon los prefijos antes de madhya y los eventos anteriores a dos gestos separados, fuego en madhya y silencio en drut. Sin diferencias en esos controles. No hubo evaluación de escucha.
