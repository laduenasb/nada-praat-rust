form: "Comparar shimmer"
    infile: "Casos", ""
endform
carpeta$ = casos$ - "casos.tsv"
tabla = Read Table from tab-separated file: casos$
filas = Get number of rows
writeInfo: ""
for i to filas
    selectObject: tabla
    corto = Get value: i, "pmin"
    largo = Get value: i, "pmax"
    factor = Get value: i, "factor"
    amplitudes = Read from file: carpeta$ + "caso" + string$ (i) + ".AmplitudeTier"
    puntos = Get number of points
    relativo = Get shimmer (local): corto, largo, factor
    decibelios = Get shimmer (local_dB): corto, largo, factor
    apqTres = Get shimmer (apq3): corto, largo, factor
    apqCinco = Get shimmer (apq5): corto, largo, factor
    apqOnce = Get shimmer (apq11): corto, largo, factor
    dda = Get shimmer (dda): corto, largo, factor
    appendInfoLine: puntos, " ", relativo, " ", decibelios, " ", apqTres, " ", apqCinco, " ", apqOnce, " ", dda
    removeObject: amplitudes
endfor
