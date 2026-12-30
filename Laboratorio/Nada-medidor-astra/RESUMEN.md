# Nāda · Resultados del laboratorio

Se modificó únicamente app/src/medidor.rs dentro del código de la app. No se modificó segunda.rs ni se leyó ningún vídeo.
La app completa se compiló sin red y se probó por --medir con NADA_SEG=32,48,64,1250,0.84,0.25,0.006,5.
Se conserva la vía externa preexistente para comparación. Los cambios no incluyen código de Praat.
El control BASE es el código recibido con la misma segunda opinión propia. APP es el resultado final.

## Banco con verdad conocida

12 mezclas, 20.755 cuadros de melodía. Resultados acumulativos, Sa dado. Acierto <50 cents sobre comunes.
Los porcentajes de cobertura se calculan sobre la verdad. Las octavas son recuentos, no porcentajes.

|Etapa|Comunes|Cobertura|Aciertos|Acierto|Octavas|Firmes|Falsos en pausa|
|---|---:|---:|---:|---:|---:|---:|---:|
|Control|17372|83,700 %|15246|87,762 %|663|14915|701|
|1. Huecos breves|17384|83,758 %|15258|87,770 %|663|14915|701|
|2. Octavas breves|17384|83,758 %|15294|87,978 %|627|14898|701|
|3. Sa manual|17384|83,758 %|15294|87,978 %|627|14898|701|

1. Doce cuadros recuperados como dudosos en Malkauns_chau y Yaman_chau. Ocho a <20 cents. El porcentaje a <20 baja de 83,416 a 83,404.
2. Las 36 octavas corregidas proceden de Kamod_sara. Cobertura firme 71,86 → 71,78 %, con los mismos 13.908 aciertos firmes. Acierto firme 93,25 → 93,35 %. No se demuestra generalización a otras mezclas sintéticas.
3. Con tonos de 560 y 620 Hz y Sa=140, la referencia devuelta pasa de 280 a 140 Hz conservando 619,82 Hz en el segundo tramo. Si la conversión excede +3200 cents se mantiene la referencia elevada.
Con Sa automático, comunes 16528 → 16540 → 16540, aciertos 14088 → 14100 → 14137 y octavas 631 → 631 → 594. Falsos en pausa 786 sin cambio. La tercera corrección no actúa en automático.
El histórico de 59,39 % firme por pieza usa otra configuración. Con la segunda opinión propia da 72,10 → 72,02 %. No se atribuye a los parches la diferencia con el histórico.

## Validación con otros intérpretes

Se ajustó con Uday Bhawalkar y Padma Talwalkar (22 vídeos). Se reservaron 89 sin copias, con 2.964.968 cuadros de AUTRIM.
Reproducción de las reglas sobre JSON existentes, con el contraste histórico y el reloj fijado. Acuerdo entre lecturas a ≤50 cents. No prueba la cadena SHS completa en vídeos.

|Etapa|Comunes|Acuerdos|Acuerdo|Octavas|Sólo Nāda|Firmes comunes|
|---|---:|---:|---:|---:|---:|---:|
|Control|2729271|2693763|98,6990 %|3921|93584|2331379|
|1. Huecos|2729689|2694171|98,6988 %|3921|93590|2331379|
|2. Octavas|2729689|2694302|98,7036 %|3790|93590|2331311|
|3. Sa manual|2729689|2694302|98,7036 %|3790|93590|2331311|

1. Ausencia sobre AUTRIM 7,9494 → 7,9353 %. Diez comunes añadidos sin acuerdo y seis sólo Nāda.
2. 131 discrepancias de octava menos en 014, 040 y 047. En 019 se mueven 16 cuadros sin ganar acuerdos. Se pierden 68 firmes pero ningún acuerdo firme. En ajuste, 15004 → 14894 octavas. El bandish 079 sigue en 5,67 %.
3. Sin efecto inferido en los 89 casos, pues ninguno devolvió el doble del Sa del eje. No se volvió a procesar audio de vídeos.

## Límites y verificación

Descarté rescatar huecos hasta 120 ms sin comprobar movimiento (nueve falsos en pausa) y desactivar la búsqueda alta con Sa manual (620 → 310 Hz).
Sin resolver la confusión automática de Ma, Pa y otra clase en tres mezclas. No cambié pesos ni elevé a firme una decisión basada en el propio contraste.
Pasaron diez pruebas Rust. Se omitió la prueba que abre Praat en paralelo. Las dos reglas reprodujeron las simulaciones en 123 curvas. Se cotejaron 24 salidas de la app completa sin contar tiempos.
PRAAT.md recoge métodos y fuentes. FALLOS.md detalla casos, denominadores y limitaciones. Para repetir con la app compilada, ejecutar `python -B pruebas/repite.py` con NumPy desde esta carpeta.
