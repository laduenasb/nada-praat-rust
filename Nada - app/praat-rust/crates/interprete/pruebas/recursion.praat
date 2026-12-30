procedure fact: .n
	if .n <= 1
		.r = 1
	else
		@fact: .n - 1
		.r = fact.r * (.n)
	endif
endproc
@fact: 5
writeInfoLine: fact.r, " ", fact.n
procedure doble (.x)
	.y = .x * 2
endproc
@doble (4)
@doble (doble.y + max (1, 2))
appendInfoLine: doble.y
procedure texto: .a$, .b$
	.c$ = .a$ + "," + .b$
endproc
@texto: "a, b", "c (d"
appendInfoLine: texto.c$
@doble: if 1 then 3 else 4 fi
appendInfoLine: doble.y
