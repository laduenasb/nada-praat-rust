form Identicos
	sentence lista
endform
archivos$# = readLinesFromFile$# (lista$)
primero = 0
for i to size (archivos$#)
	selectObject ()
	nocheck Read from file: archivos$# [i]
	if numberOfSelected () = 1
		id = selected ()
		clase$ = extractWord$ (selected$ (), "")
		if i = 1
			primero = id
		endif
		igual = if primero then objectsAreIdentical (primero, id) else -1 fi
		appendInfoLine: clase$, tab$, igual
	else
		appendInfoLine: "ERROR", tab$, -1
	endif
endfor
