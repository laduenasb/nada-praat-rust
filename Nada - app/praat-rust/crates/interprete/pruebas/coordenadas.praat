# x e y de cada celda con todas las cifras
t$ = "../../../../../Laboratorio/praat-fuente/test/"
a = Read from file: t$ + "fon/test.Sound"
Formula: "x"
writeInfoLine: object [a].dx
for i to 1500
	appendInfoLine: object [a, 1, i]
endfor
