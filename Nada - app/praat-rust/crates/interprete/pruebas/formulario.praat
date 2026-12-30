# args: "3.5" "dos palabras" "7" "yes" "segundo" "b c" "1 2 3" "{ 4, 5 }" "x.txt" "carpeta"
form Todos los campos
	real Primer_campo_(en_Hz) 1.0 (= nada)
	sentence frase hola
	natural n 3
	boolean si no
	choice cual: 1
		button primero
		button segundo
	optionmenu menú: 1
		option a
		option b c
	comment comentario
	realvector: "v", "(whitespace-separated)", "1 2"
	realvector: 3, "w: ", "(formula)", "1 2"
	infile f a.txt
	folder c ./c
endform
writeInfoLine: primer_campo, "|", frase$, "|", n, "|", si, "|", cual, cual$, "|", menú, menú$
appendInfoLine: primer_campo + 1
appendInfoLine: v#
appendInfoLine: f$ = defaultDirectory$ + "\x.txt", c$ = defaultDirectory$ + "\carpeta"
Primer$ = "x"
