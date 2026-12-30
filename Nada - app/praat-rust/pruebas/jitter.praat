form: "Comparar jitter"
    infile: "Casos", ""
endform
carpeta$ = casos$ - "casos.tsv"
tabla = Read Table from tab-separated file: casos$
filas = Get number of rows
writeInfo: ""
for i to filas
    selectObject: tabla
    desde = Get value: i, "tmin"
    hasta = Get value: i, "tmax"
    corto = Get value: i, "pmin"
    largo = Get value: i, "pmax"
    factor = Get value: i, "factor"
    pulsos = Read from file: carpeta$ + "caso" + string$ (i) + ".PointProcess"
    periodos = Get number of periods: desde, hasta, corto, largo, factor
    media = Get mean period: desde, hasta, corto, largo, factor
    desviacion = Get stdev period: desde, hasta, corto, largo, factor
    relativo = Get jitter (local): desde, hasta, corto, largo, factor
    absoluto = Get jitter (local, absolute): desde, hasta, corto, largo, factor
    rap = Get jitter (rap): desde, hasta, corto, largo, factor
    ppq = Get jitter (ppq5): desde, hasta, corto, largo, factor
    ddp = Get jitter (ddp): desde, hasta, corto, largo, factor
    appendInfoLine: periodos, " ", media, " ", desviacion, " ", relativo, " ", absoluto, " ", rap, " ", ppq, " ", ddp
    removeObject: pulsos
endfor
