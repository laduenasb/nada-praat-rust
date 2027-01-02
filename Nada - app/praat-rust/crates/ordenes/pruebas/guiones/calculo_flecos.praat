# Suavizado antiguo del PowerCepstrogram, que solo se elige con Melder_debug -5.
s = Create Sound from formula: "s", 1, 0, 0.3, 16000, "sin(2*pi*200*x) + 0.5*sin(2*pi*400*x) + 0.1*sin(2*pi*3000*x)"
pc = To PowerCepstrogram: 60, 0.02, 5000, 50
Debug: "no", -5
sm = Smooth: 0.05, 0.001
Debug: "no", 0
m = To Matrix
nr = Get number of rows
nc = Get number of columns
writeInfoLine: nr, " ", nc
for i to 5
	row = 1 + (i - 1) * 7
	col = 1 + (i - 1) * 3
	v = Get value in cell: row, col
	appendInfoLine: fixed$ (v, 8)
endfor
sum = Get sum
appendInfoLine: fixed$ (sum, 4)
