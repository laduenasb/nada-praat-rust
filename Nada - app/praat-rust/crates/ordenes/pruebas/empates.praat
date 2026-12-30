# Ordenar tablas con filas empatadas: el sitio de cada una sale de std::sort de libc++ (../../interprete/src/std_sort.rs).
# Se compara la salida de Praat.exe --run --utf8 con la de praat-rust.exe --run.
for t to 60
	n = if t > 50 then 1000 + t else t * 7 mod 200 + 5 fi
	m = 2 + t mod 9
	Create Table with column names: "t", n, "a b c"
	if t mod 3 = 0
		Formula: "a", ~ (row * 7919 + t * row * row) mod m
	elsif t mod 3 = 1
		Formula: "a", ~ (row div m) mod 5
	else
		Formula: "a", ~ -(row div (m + 3))
	endif
	Formula: "b", ~ row
	Formula: "c", ~ mid$ ("zbqAxhñk0m9T", 1 + (row * 31 + t) mod (m + 1))
	for k to 2
		Sort rows: if k = 1 then "a" else "c" fi
		s$ = ""
		for i to n
			y = Get value: i, "b"
			s$ = s$ + " " + string$ (y)
		endfor
		appendInfoLine: s$
	endfor
	Remove
endfor
