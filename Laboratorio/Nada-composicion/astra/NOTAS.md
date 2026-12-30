# Vilambit instrumental y bada khayal

Elegí el ensayo 4 antes de confirmar. Queda activo solo el cambio instrumental. Los cinco PF nuevos en compositor.js a cero recuperan la base. El juez interpreta las dos formas con voz y compara con canto. Esto no evalúa el sonido ni la ejecución de sitar.

## Diagnóstico y alcance

La exclusión en tala() es parcial. En vilambit ya se usan el reposo sobre sam, la espera posterior, las frases cortas, los pesos según la fase y la pausa breve de v7. Pero la mukhda conserva cinco matras (unos 6–7,75 s de un ciclo de 19,2–24,8 s) y el descanso adicional tiene probabilidad .45–.85 cuando cabe. Esto deja poco sitio para desarrollar la frase entre retornos. En tintal lento, PF.aireGat activa con PF.aire el descanso del lento vocal (.20, normalmente 1–2,3 s). PF.cicloGat activa con PF.ciclo el ancho inicial de 4,3 s en matras, que luego sigue al tempo.

La primera corrección sola apenas mueve A/B. Añadir la segunda, sin cambiar el intérprete instrumental, eleva la entrada de 0,99 a 1,23 st y baja la fracción de rápidas de .426 a .403 en desarrollo. El resultado apoya la explicación por espacio del ciclo. No hay una v6 identificada aquí para atribuir la regresión histórica a la pronunciación. El azar compartido puede cambiar también lo que sigue al tramo modificado.

En bada, b_entrada compara el inicio sonoro con el centro de la primera nota detectada. Cambiar el salto entre dos frases no ataca esa medida. PF.entradaK en voz reduce la preferencia por atacar desde arriba si hay entrada grave. Favorece la subida de dos pasos hasta siete semitonos en total, sin sustituir kan escritos. Los dos tramos proceden de vecinas().entra, con dirección e intervalo del léxico. Solo se omite la intermedia cuando va admite también el enlace directo. El auditor de partitura por sí solo no comprueba la curva.

PF.respiraK acorta la pausa ordinaria tras frases de menos de seis segundos en bada (también con instrumento propio). En voz baja la probabilidad de repetir sílaba de .35 a .13 y deja una respiración más amplia si ocurre en una nota final de más de 1,25 s. Los valores son hipótesis de diseño. No hay ajuste por raga. La variedad se mide como desviación de log2 de la duración. En esta muestra b_larga (percentil 95 por ventana) ya da 1,246 s en khayal base, no reproduje los 0,89 s ni ajusté ese objetivo.

## Desarrollo

Nueve ragas, s1–s3. Distancias A y B y margen C del tramo lento. Menor A/B y mayor C son favorables.

|Ensayo|Instrumental A/B/C|Khayal A/B/C|Entrada st|Variedad|
|---|---|---|---|---|
|Base|1,574 / 1,981 / ,445|1,512 / 1,770 / ,516|1,50|1,147|
|1 aireGat|1,549 / 1,966 / ,459|igual|1,50|1,147|
|2 + cicloGat y entradaK|1,442 / 1,866 / ,505|1,609 / 1,654 / ,494|2,09|1,138|
|3 + respiración en rearticulaciones largas|igual a 2|1,715 / 1,574 / ,505|1,99|1,360|
|4 respiración solo al final, menos rearticulación y pausa corta|igual a 2|1,564 / 1,548 / ,479|2,11|1,239|
|5 sin cambio de pausa, menos cortes y más entradas altas que en 4|igual a 2|1,617 / 1,653 / ,504|1,98|1,174|

En 4 gana B lento por ,223 [,204, ,243] en khayal pero A pierde ,0521, apenas fuera del umbral. El agregado de khayal sí pasa en desarrollo. En instrumental lento ganan A y B desde 2. El ensayo 3 fragmenta demasiado las frases y el 5 no recupera A.

## Confirmación única

v11–v14, nueve ragas, 30 min, voz, con detección de copias. Diferencias de base menos ensayo 4. A/B positivo favorece el ensayo, C negativo lo favorece. IC95 por remuestreo de ragas.

|Tramo|A base → ensayo, diferencia [IC]|B base → ensayo, diferencia [IC]|C base → ensayo, diferencia [IC]|
|---|---|---|---|
|Instrumental lento|1,655 → 1,555 +0,100 [0,002 a 0,215]|1,979 → 1,880 +0,099 [0,050 a 0,144]|0,482 → 0,491 −0,009 [−0,072 a 0,062]|
|Khayal lento|1,531 → 1,649 −0,118 [−0,169 a −0,062]|1,761 → 1,560 +0,202 [0,152 a 0,254]|0,511 → 0,482 +0,028 [−0,001 a 0,057]|
|Khayal global|−0,078 [−0,121 a −0,031]|+0,097 [0,076 a 0,120]|−0,003 [−0,019 a 0,014]|

**Pasa instrumental lento. No pasa khayal** ni lento ni global. Entrada 1,524 → 2,127 st (canto 2,58). Variedad 1,146 → 1,285 (canto 1,79). Mejora parcial en ambas con pérdida melódica superior a 0,05. Dejé PF.entradaK y PF.respiraK a 0 en src. Para reproducir el ensayo 4 poner ambos a 1. Los tramos vivos también cambian cuando cambia el consumo de azar de tala().

Auditor 72/72 en cada carpeta. Detección en 216 extractos por carpeta. Ensayo 4 sin avisos ni copias (máximo 35,2 bits). Base sin copias, con dos avisos en khayal vivo, Deshkar v12 y Marwa v13. Al conservar khayal base se conservan esos dos avisos. El resultado final por forma se deduce de los dos lados de esa única comparación. No hubo otra confirmación.

## Reproducción

Python con NumPy 2.3.5 y Node 24.22.3. Desde astra, .flujo-local/medir.py llama al main del juez con los mismos argumentos, registra las salidas de evalua y desglosa las mismas unidades sin repetir la generación. El resumen emparejado de juez.py solo incluye khayal. Para los lentos, emparejé por clave completa de _piezas y usé ic con semilla 2 y 10000 remuestreos por raga. En confirmación se verificó igualdad de claves, 36 unidades instrumentales y 72 de khayal en A/B, 36 por forma en C. El límite de pérdida se aplica a la media.

~~~
python -B .flujo-local/medir.py src --semillas s1,s2,s3 --otras 3 --contra base --ragas Bhairav,Deshkar,Todi,Bhimpalasi,Marwa,Yaman,Bhoopali,Kamod,Malkauns --formas khayal,instrumental --sin-copia
~~~

Para confirmar se sustituyeron las semillas por v11,v12,v13,v14 y otras por 4, quitando --sin-copia. Duración de desarrollo 25–30 s por prueba. La confirmación con copias tardó 94 s. Sin reserva. Registros t1.txt a t5.txt y tv.txt en .flujo-local. Los cuatro SHA-256 de base permanecen iguales.

## Controles finales

Con control8, 21 ragas y 30 minutos, voz y el instrumento predeterminado de cada forma. Ejecuté node .flujo-local/control.cjs 0 11 y node .flujo-local/control.cjs 11 21.

- Partitura e interpretación completas iguales a base para dhrupad y contemplativa (84/84), también para khayal final (42/42). Con los cinco PF apagados, 168/168 iguales. Auditor 168/168.
- Revisé los 163 enlaces ascendentes directos de 1 a 7 semitonos admitidos por va en las 21 ragas contra las prohibiciones del auditor. Ningún conflicto.
- En la prueba con silencio de Madhuvanti instrumental vocal, la duración futura del hueco alteraba la pendiente anterior del sarangi. Añadí PF.colaGat después de medir. Solo en vilambit fija la pendiente y reserva los últimos 180 ms para apagar. No cambia la partitura, la solista ni las métricas del juez. Esta corrección queda activa junto a aireGat y cicloGat.
- Causalidad final 252/252 en instrumental y khayal, calma, abre y silencio a 55,5, 146,5 y 237,5 s del inicio del lento. Comparé notas y percusión, pulsos, aire, acompañamiento y curvas truncadas al instante del gesto con interpolación a diez decimales en el corte. No exijo igualdad de la cola aún no oída. Prueba de eventos, sin escucha ni render de audio.
