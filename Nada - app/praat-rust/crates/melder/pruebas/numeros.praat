form Numeros
	sentence archivo
endform
lineas$# = readLinesFromFile$# (archivo$)
writeInfo: ""
for i to size (lineas$#)
	a$ = lineas$# [i]
	x = number (a$)
	entero = if x = undefined or abs (x) > 1e15 or index (a$, ".") or index (a$, "e") then 0 else x fi
	appendInfoLine: string$ (x), tab$, fixed$ (x, 0), tab$, fixed$ (x, 3), tab$, fixed$ (x, 17), tab$, percent$ (x, 2), tab$, bigInteger$ (entero), tab$, hexadecimal$ (max (0, entero), 4)
endfor
