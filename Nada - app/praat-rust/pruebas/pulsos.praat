form: "Comparar pulsos"
    infile: "Casos", ""
endform
carpeta$ = casos$ - "casos.tsv"
tabla = Read Table from tab-separated file: casos$
filas = Get number of rows
writeInfo: ""
for i to filas
    selectObject: tabla
    maximo = Get value: i, "maximo"
    pulsos = Read from file: carpeta$ + "caso" + string$ (i) + ".PointProcess"
    altura = To PitchTier: maximo
    @puntos: "praat"
    inicio = Get start time
    final = Get end time
    exportado = Read from file: carpeta$ + "rust" + string$ (i) + ".PitchTier"
    @puntos: "leido"
    inicioLeido = Get start time
    finalLeido = Get end time
    appendInfoLine: "dominio ", inicio, " ", final, " ", inicioLeido, " ", finalLeido
    removeObject: pulsos, altura, exportado
endfor

# Praat 7 no deja que un guion guarde archivos sin permiso especial: los puntos salen por la ventana Info.
procedure puntos: .clase$
    .n = Get number of points
    for .k to .n
        .t = Get time from index: .k
        .f = Get value at index: .k
        appendInfoLine: .clase$, " ", i, " ", .t, " ", .f
    endfor
endproc
