# Fórmulas sobre objetos: self, vecinos, coordenadas, otros objetos y variables
t$ = "../../../../../Laboratorio/praat-fuente/test/"
procedure ver: .id
	for .r to object [.id].nrow
		for .c to object [.id].ncol
			appendInfo: object [.id, .r, .c], " "
		endfor
	endfor
	appendInfoLine: ""
endproc
k = 3
m = Create simple Matrix: "xy", 3, 4, "x*y + k"
@ver: m
n = Create simple Matrix: "otra", 3, 4, "row*10 + col"
appendInfoLine: selected$ ()
Formula: "self + object [m]"
@ver: n
Formula: "self [row, col] + Matrix_xy [row, col] * Matrix_xy [1, 2]"
@ver: n
Formula: "if col = 1 then 0 else self [col - 1] + 1 fi"
@ver: n
Formula: "if row = 1 then x else self [row - 1, col] * 2 endif"
@ver: n
Formula: "xmin + xmax + nx + dx + ymin + ymax + ny + dy + ncol + nrow + col + row + x + y"
@ver: n
Formula: "object [m, row, col] + object (m, x, y) + Matrix_xy (x + 0.5, y)"
@ver: n
Formula: "self (x + 0.25, y) + self [9, 9] + self [0, 1]"
@ver: n
Formula: "Self [col] + Self.xmax"
@ver: n
Formula: "object [m] ^ 2 - 2 * 3 + 0 * foo"
