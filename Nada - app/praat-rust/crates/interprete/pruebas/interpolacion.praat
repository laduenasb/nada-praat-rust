# Interpolación lineal de Vector y bilineal de Matrix con todas las cifras
t$ = "../../../../../Laboratorio/praat-fuente/test/"
a = Read from file: t$ + "fon/test.Sound"
writeInfoLine: "vector"
for i to 1500
	appendInfoLine: Sound_test (i * 0.000317)
endfor
m = Create simple Matrix: "m", 5, 5, "sin (x * 1.3 + y) / 3"
for i to 1500
	appendInfoLine: Matrix_m (1 + i * 0.0026, 5 - i * 0.0023)
endfor
