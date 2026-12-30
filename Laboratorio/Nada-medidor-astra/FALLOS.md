# Fallos del medidor de Nāda

## Qué se midió

Autorrevisión de medidor.rs, segunda.rs, audio.rs y doc.rs. Se conserva el original del medidor en tmp/original.rs. Las pruebas usan la copia local y datos ya disponibles. No se leyó ningún vídeo.

- Banco de 12 mezclas con 20.755 cuadros de melodía. La verdad v se compara en Hz absolutos convirtiendo a cents con el Sa de cada salida. Acierto si |d|<50, octava si |d|≥50 y distancia al múltiplo de 1200 más próximo <50. Cobertura sobre la verdad. Acierto y octava sobre los comunes. Falsos en pausa sobre lo dibujado.
- La referencia histórica de Nada-ragas/rs y banco.txt tiene 59,39 % firme por pieza, 59,71 % ponderado, con 96,64 % de acierto firme ponderado. No ejecuté nada-con-praat.exe porque la ruta externa lanza seis procesos Praat por medida. No atribuyo esas lecturas a una nueva ejecución ni a los parches.
- Control BASE recompilado sin cambios con NADA_SEG=32,48,64,1250,0.84,0.25,0.006,5. Da 72,10 % firme por pieza, 71,86 % ponderado y 93,25 % de acierto firme. El incremento frente al histórico viene acompañado de menor acierto y corresponde a otra configuración. En el control, Malkauns_bans y Todi_bans tienen 178 y 201 octavas en todos los estados.
- Vídeos representados por medidas-eje y traza-autrim, excluyendo copias según contra-autrim-medidas-eje.csv. Se fijaron antes de ajustar los 22 de Uday Bhawalkar y Padma Talwalkar. Los otros 89 se reservaron. Se reutiliza la alineación publicada, sin volver a estimar Sa ni reloj. Se comparan sólo intervalos válidos, con ajuste de Sa entre ambos JSON. Acuerdo ≤50 cents y octava si |d|>1000 y distancia a un múltiplo de 1200 <100.
- Las curvas guardadas contienen el contraste histórico, no una segunda ejecución SHS propia. Por ello la validación externa comprueba las reglas finales sobre entradas cuantizadas a 0,1 cent, no toda la cadena con NADA_SEG. El ajuste del reloj original y el entrenamiento previo de los pesos de Sa en AUTRIM impiden considerarlo un corpus completamente independiente.

## Alta · Cambio espurio de registro incluso en línea firme

En Kamod_sara [12,18 s, 12,54 s) la mediana es +1196,1 cents contra −0,3 reales. De 36 cuadros, 17 se declaraban firmes y 19 discrepantes. El principal maximiza energía en ocho armónicos con resta entre armónicos. Su Viterbi limita cada paso a 350 cents, sin estado ausente. Puede atravesar una octava en varios pasos y estabilizarse allí. El filtro local y el acuerdo instantáneo no comprueban el registro al volver. No se ha identificado qué instrumento causa cada salto.

Corrección en octavas_breves. Entre dos rampas de más de 65 cents por paso, exigir extremos sonoros de estado 1 o 2 a menos de 250 cents entre sí. Para 3–81 cuadros interiores con rango ≤300, comprobar que trasladar una octava deja ambos bordes a ≤200 cents de sus vecinos y recibe apoyo del contraste a ≤50 cents en al menos tres cuadros y un cuarto de los sonoros. Conservar el contorno y los huecos, recalcular fuerza con la referencia original y marcar 2 o 3. Nunca ascender a firme por una decisión que ya usó el contraste.

Después, mediana −3,9 cents, 36 aciertos, 19 dudosos y 17 discrepantes. Las 36 octavas menos del banco con Sa dado proceden de esta sola pieza. Una octava musical real de ida y vuelta puede confundirse si el contraste falla. No se corrigieron las rampas de entrada y salida.

En validación se desplazaron 147 cuadros. En 014 Ajoy Chakravarty ganan 45 acuerdos, en 040 Aslam Khan 50 y en 047 Manjiri Asanare 36. En 019 cambian 16, ocho sin traza y ocho sin acuerdo a 50 cents antes ni después. Se pierden 68 cuadros firmes, ninguno con acuerdo a 50. En ajuste 015 y 028 ganan 106 acuerdos en conjunto. El bandish 079 sigue con 1608/28382 discrepancias de octava (5,67 %), 1064 originalmente firmes. Allí ambos medidores suelen coincidir una octava por debajo de AUTRIM. No se justifica subir globalmente la curva.

## Media · El filtro deja huecos breves dentro de movimientos medidos

limpia cierra huecos interiores de menos de seis cuadros y junta sólo rescata tramos de ocho o más. En Malkauns_chau [1,40 s, 1,46 s) y Yaman_chau [18,16 s, 18,22 s) las alturas se conservan en c pero los doce estados son cero. Son doce aciertos al darles estado 2. No se interpola. huecos_breves exige menos de ocho cuadros, tres firmes por lado, movimiento de al menos nueve cents contando los bordes, pasos ≤65 y contraste observado a ≤35 en todo el hueco.

En validación aparecen 418 comunes y seis cuadros fuera de traza. De los 418, 408 concuerdan, diez no. El porcentaje de acuerdo baja de 98,6990 a 98,6988 y el de cobertura sube de 92,0506 a 92,0647. La regla amplia de hasta 12 cuadros sin exigir movimiento ni tres firmes por lado añadía 44 comunes, sólo 29 aciertos y nueve falsos en pausa en el banco. Se descartó.

## Alta · Sa indicado sustituido por el detector de techo

Antes, si más del 4 % de los cuadros activos superaban 2380 cents se duplicaba Sa incluso si lo había dado el usuario. Con dos segundos de 560 Hz y Sa=140, el JSON daba sa=280 y cand[0][0]=140. La frecuencia absoluta era correcta. El eje se desplazaba 1200 cents.

Desactivar la segunda búsqueda perdía registro. Con dos segundos a 560 y otros dos a 620 Hz, ocho armónicos decrecientes, el segundo tramo pasó de 619,82 a 309,94 Hz. Descartado. Ahora se mantiene la búsqueda alta y se suman 1200 cents a principal y contraste antes de exportar con el Sa pedido. Si alguna altura excedería +3200, límite de doc.rs, se conserva la referencia elevada para no saturar. La prueba mixta y la de tono fijo están en tests_estudio. No cambia ninguno de los 12 casos del banco ni se observa duplicación en los 111 Sa de eje respecto de sa_dibujo de entrada.

## Alta · Sa automático y notas graves aún sin resolver

Tres primeros candidatos incorrectos por clase en 12 mezclas. Malkauns_bans da 348,82 frente a 261,6 Hz tras subir registro (+498 cents, Ma), Yaman_alap 166,63 frente a 110,88 (+705, Pa) y Marwa_jor 175,22 frente a 104,64 (+892). En los tres el segundo candidato contiene la clase correcta. La puntuación combina permanencia de parciales, familia de Sa/2, reposos, finales y sesgo Pa−Ma. Un cambio de octava no puede corregir la clase. No hay evidencia para atribuirlo a un solo peso ni para invertir los candidatos.

En los sa_auto archivados, 057 y 085 difieren del eje +510 y −505 cents en validación, 063 difiere −485 en ajuste. Son discrepancias, no errores certificados. No reajusté el modelo. Con un tono aislado de 620 Hz sobre Sa manual 140 la malla original termina cerca de 564 Hz y puede elegir 310 sin disparar la búsqueda alta. Sigue pendiente.

## Reproducción y límites

Desde esta carpeta, `python -B pruebas/repite.py` con NumPy usa target/release/nada-app.exe, dos trabajadores y las funciones de banco_rs.py. El Python usado fue el de .cache/codex-runtimes/codex-primary-runtime/dependencies/python bajo el perfil del usuario. El Python 3.13 del sistema carecía de NumPy. La receta pruebas/laboratorio.ps1 recoge la compilación del arnés CLI, pero Windows bloqueó ejecutar el archivo PS1. Se usaron comandos individuales sin cambiar la política. El arnés se compiló con Cargo --offline y la app completa con rustc y las bibliotecas ya compiladas de D:/Rust/obra/nada/release/build en lectura. Se comprobó --medir, no la interfaz.

La comparación por etapas se reproduce con `python -B pruebas/replay.py BASE ajuste valida`. Columnas de recuentos en orden de verdad o traza, comunes, aciertos, octavas, sólo Nāda, firmes comunes, firmes acertados y comunes a <20. verifica_replay.py extrae las dos funciones Rust de la copia y comprueba estados y alturas contra la simulación en las 123 series.

audio.rs promedia canales y remuestrea a 16 kHz. No se aisló un defecto del remuestreador en estas pruebas. segunda.rs conserva sus tres ventanas y mediana. doc.rs conserva c incluso en ausencia y anula f en estado cero, por lo que no se puede reconstruir toda la evidencia acústica desde las exportaciones. No se modificaron esos tres archivos. No hay memoria Git persistente en esta carpeta.
