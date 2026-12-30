# runScript, include, variables aparte y niveles
x = 5
runScript: "partes/hijo.praat", 1.5, "a b", "yes"
appendInfoLine: "de vuelta: ", x, " ", variableExists ("y")
execute partes/hijo.praat 2.5 "a ""b"" c" no
execute partes/hijo.praat 2.5 abc no
runScript: "partes/../partes/nieto.praat"
include partes/incluido.praat
appendInfoLine: incluida, " ", defaultDirectory$ = replace$ (defaultDirectory$, "partes", "", 0)
@de_incluido: 3
nocheck runScript: "partes/hijo.praat", 1
nocheck runScript: "partes/hijo.praat", 1, 2, 3, 4
nocheck runScript: "partes/hijo.praat", 1, 2, 3
nocheck runScript: "partes/roto.praat"
appendInfoLine: "sigue"
s$ = readFile$ ("partes/datos.txt")
appendInfoLine: s$
t$ < partes/datos.txt
appendInfoLine: t$ = s$
appendInfoLine: size (readLinesFromFile$# ("partes/datos.txt")), fileReadable ("partes/datos.txt"), folderExists ("partes")
appendInfoLine: fileNames$# ("partes/*.praat")
appendInfoLine: folderNames$# ("p*")
runScript: "partes/roto.praat"
