# Praat y la extracción de una sola altura

Estudio del manual, de las publicaciones y de la rama pública master. Los valores son los de las páginas consultadas, no una identificación del binario local.

## De la interfaz a los datos

- [Repositorio](https://github.com/praat/praat) y [Thing](https://github.com/praat/praat/blob/master/sys/Thing.h). En la base están melder (memoria, cadenas y errores) y las operaciones numéricas. sys aporta las clases, persistencia, intérprete y gestión de objetos. fon contiene Sound, Pitch y el análisis acústico. dwtools añade entre otros SHS y SPINET. Los editores y la ventana Objects presentan estos datos.
- Thing aporta identidad de clase en ejecución, nombre y herencia. Daata añade operaciones de datos como copia, comparación y serialización. Function delimita un dominio y Sampled le da n muestras, paso dx y primer centro x1. Sound es una matriz de canales por muestras. [Pitch](https://praat.org/manual/Pitch.html) es una serie de cuadros, con techo, intensidad y candidatos (Hz, fuerza). El primero de cada cuadro es el elegido. Cero representa ausencia de periodicidad. Un candidato fuera del techo también puede leerse como sordo.
- La lista mantiene identificadores, nombres y selección. Hay órdenes fijas y [acciones dinámicas](https://praat.org/manual/Dynamic_menu.html) disponibles por clase y número de objetos seleccionados. Una conversión puede crear y seleccionar otro objeto conservando el original. Un editor permite inspeccionar y cambiar la trayectoria sin volver a analizar las muestras.
- [Scripting](https://praat.org/manual/Scripting_1__Your_first_scripts.html) comparte las órdenes y su disponibilidad. Tras el nombre se pasan los argumentos del formulario en orden. Se puede guardar el ID devuelto, [reseleccionar por ID](https://praat.org/manual/Scripting_4__Object_selection.html), consultar campos y recorrer cuadros. En lote conviene exportar tiempos reales tᵢ=x1+(i−1)dx, conservar indefinidos y comprobar la salida. Un paso de 10 ms no garantiza que x1 sea cero.

## Correlación y candidatos

Sea L el suelo en Hz, C el techo, Δ el paso en segundos. Una ventana larga resuelve graves y difumina transitorios. El paso sólo fija la frecuencia de observación.

1. [Boersma 1993, §§2–4](https://uvafon.hum.uva.nl/archive/1993/Proc17Boersma.pdf) y [AC cruda](https://praat.org/manual/pitch_analysis_by_raw_autocorrelation.html). Restar media local y formar y[n]=w[n](x[n]−μ). Si Rz(k)=Σ z[n]z[n+k], estimar r(k)≈(Ry(k)/Ry(0))/(Rw(k)/Rw(0)). El divisor corrige la pérdida de solape de la ventana. Se puede obtener R por transformada inversa de |FFT|² con relleno. En varios canales se acumula evidencia.
2. AC usa Hann efectiva de 3/L y paso automático 0,75/L. El modo muy preciso usa gaussiana de duración física 6/L. Con L=75 son 40 ms efectivos y 10 ms entre centros. Los máximos locales de r a retardo positivo dan f=Fs/k. Se refinan los picos por interpolación, se conserva un conjunto limitado y se incluye siempre la alternativa sorda. La periodicidad no identifica a quien canta.
3. [CC cruda](https://praat.org/manual/pitch_analysis_by_raw_cross-correlation.html). Compara un tramo con otro desplazado hacia delante. Para vectores centrados u,vₖ, r(k)=⟨u,vₖ⟩/(‖u‖‖vₖ‖). Cambia la energía del segundo tramo con k. Integra 1/L y necesita muestras adicionales para desplazarlo. Paso automático 0,25/L. Mejor localización de pulsos y más sensibilidad a estructura fina. Las órdenes históricas ac y cc corresponden a estas variantes crudas.
4. [AC filtrada](https://praat.org/manual/pitch_analysis_by_filtered_autocorrelation.html). Antes de AC aplica ganancia gaussiana de amplitud G(f)=A^((f/Ftop)²). Con Ftop=800 Hz y A=0,03 queda 0,416 a 400 Hz. Suelo 50 Hz, paso automático 15 ms. Atenúa formantes y ruido alto que pueden provocar saltos hacia arriba. También reduce candidatos agudos y puede favorecer al bordón grave. Ftop regula el filtro además del límite de búsqueda.
5. [Implementación acústica](https://github.com/praat/praat/blob/master/fon/Sound_to_Pitch.cpp). El pico local relativo al máximo global da I. La selección previa de picos usa fuerza y preferencia de octava. El umbral sonoro participa también en el camino, por lo que un candidato débil puede sobrevivir entre vecinos convincentes.

## Camino de AC y CC

Según [Pitch.cpp, Pitch_pathFinder](https://github.com/praat/praat/blob/master/fon/Pitch.cpp), con umbral de silencio S, de sonoridad V y fuerza ρ, las utilidades por cuadro son

- U(f)=ρ−O log₂(C/f) para un candidato sonoro. Subir una octava con igual fuerza gana O. Se combate la ambigüedad entre un periodo y sus múltiplos.
- U(∅)=V+max(0,2−I(1+V)/S) si S>0, y V si S=0. Menor intensidad favorece la opción sorda.
- D(g,f)=(0,01/Δ) J |log₂(f/g)| si ambos son sonoros. Cambiar de sonoro a sordo o viceversa cuesta (0,01/Δ) B. Permanecer sordo cuesta cero.
- Acumular Aᵢ(f)=Uᵢ(f)+max_g[Aᵢ₋₁(g)−D(g,f)], partiendo de A₁=U₁. Guardar predecesores y retroceder desde el máximo final. Importan tanto los vecinos futuros como los pasados.
- Valores del manual para AC cruda (S,V,O,J,B)=(0,03, 0,45, 0,01, 0,35, 0,14) y filtrada (0,09, 0,50, 0,055, 0,35, 0,14). A 10 ms una transición de octava cuesta 0,35. Pasar por un cuadro sordo cuesta 0,28 en transiciones más la diferencia de utilidad. El coste de octava actúa cada cuadro y el de salto sólo al moverse.

## Métodos espectrales

- [Hermes 1988, JASA 83, 257–264](https://doi.org/10.1121/1.396427), [texto consultado](https://www.researchgate.net/publication/19813760_Measurement_of_pitch_by_subharmonic_summation). Cada pico F vota por F/m. En coordenada u=log₂ f se suman copias desplazadas del espectro realzado E. H(u)=Σₘ α^(m−1) E(u+log₂ m). Puede faltar la fundamental y aun así coincidir los votos. Armónicos de dos fuentes también pueden reforzar una fundamental ficticia.
- [SHS en el manual](https://praat.org/manual/Sound__To_Pitch__shs____.html) y [conversión](https://github.com/praat/praat/blob/master/dwtools/Sound_to_Pitch2.cpp). Remuestrea a dos veces la frecuencia máxima del espectro, usa Hamming de aproximadamente 2/L, FFT, realce y suavizado de picos, interpolación logarítmica y ponderación auditiva. Valores habituales de 48 puntos/octava, α=0,84, 15 subarmónicos, máximo espectral 1250 Hz y techo de F0 500 Hz. Son límites distintos.
- SHS refina máximos, guarda candidatos y contrasta dos periodos contiguos del mejor con correlación. Reescala fuerzas y decide sonoridad con criterio 0,52. Esta conversión termina sin llamar al buscador de camino de AC. Tampoco equivale a tomar la mediana de varios suelos, operación externa del laboratorio.
- [SPINET, Cohen, Grossberg y Wyse 1995](https://sites.bu.edu/steveg/files/2016/06/CohGroWyse1995JAcoustSocAm.pdf) y [SPINET a Pitch](https://github.com/praat/praat/blob/master/dwtools/SPINET_to_Pitch.cpp). Modelo auditivo con filtros de banda tipo gammatone distribuidos en escala ERB. La excitación central y la inhibición lateral destacan parciales. Esquemáticamente Pᵢ=[Σⱼ(Eᵢⱼ−Iᵢⱼ) energíaⱼ]₊. Se interpola el patrón en frecuencia logarítmica.
- Suma armónica de SPINET para entradas positivas H(f)=Σₘ(1−β log₂ m)P(mf). La conversión desde Sound usa β=0,15. Extrae máximos, incluye cero y compara fuerza local relativa al máximo con 0,45. Es una decisión diferente de la correlación entre periodos de SHS y del camino AC.

## Transferencia a Nāda

Cada salida elige una F0 dominante o ninguna. Los candidatos alternativos no separan voz, armonio, sarangi, tabla ni tanpura. Una octava consensuada puede ser el acompañamiento. En canto tampoco equivale sordo a ausencia de cantante.
Conviene guardar alternativas y sus fuerzas antes del filtro, modelar la ausencia dentro del camino, distinguir salto de preferencia de registro y medir por separado pausas falsas, cobertura y octavas. Una trayectoria suave puede seguir al instrumento equivocado.
Nāda ya tiene suma armónica propia y otro SHS con tres ventanas y caminos propios. Las pruebas aquí usan continuidad en cents y estados de Nāda. No se incorporó código GPL ni se invocó Praat para calcular las nuevas medidas.
