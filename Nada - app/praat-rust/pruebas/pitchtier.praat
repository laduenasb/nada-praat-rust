form: "Comparar PitchTier"
    infile: "Casos", ""
endform
carpeta$ = casos$ - "casos.tsv"
tabla = Read Table from tab-separated file: casos$
filas = Get number of rows
lista = Read Table from tab-separated file: carpeta$ + "puntos.tsv"
fila = 0
writeInfo: ""
for i to filas
    selectObject: tabla
    inicio = Get value: i, "xmin"
    final = Get value: i, "xmax"
    cuantos = Get value: i, "n"
    curva = Create PitchTier: "curva", inicio, final
    for j to cuantos
        fila = fila + 1
        selectObject: lista
        tiempo = Get value: fila, "t"
        altura = Get value: fila, "hz"
        selectObject: curva
        Add point: tiempo, altura
    endfor
    selectObject: curva
    pulsos = To PointProcess
    @escribir
    removeObject: pulsos, curva
    # El archivo exportado por Rust, leido por Praat.
    pulsos = Read from file: carpeta$ + "rust" + string$ (i) + ".PointProcess"
    @escribir
    removeObject: pulsos
endfor

procedure escribir
    .inicio = Get start time
    .final = Get end time
    .n = Get number of points
    appendInfo: .inicio, " ", .final, " ", .n
    for .k to .n
        .t = Get time from index: .k
        appendInfo: " ", .t
    endfor
    appendInfoLine: ""
endproc
