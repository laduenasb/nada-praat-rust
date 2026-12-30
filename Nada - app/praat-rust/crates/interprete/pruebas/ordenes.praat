t$ = "../../../../../Laboratorio/praat-fuente/test/"
a = do ("Read from file...", t$ + "fon/test.Sound")
writeInfoLine: a, " ", selected$ ()
do ("Rename...", "nuevo")
appendInfoLine: selected$ ()
do: "Copy...", "x"
appendInfoLine: selected$ ()
nocheck do ("No existe", 3)
b = noprogress Copy: "y"
appendInfoLine: b, selected$ ()
c = nocheck Copy: "z"
appendInfoLine: c, selected$ ()
d = nowarn Copy... con espacios y ñ
appendInfoLine: d, selected$ ()
select Sound y
Remove
select all
n = numberOfSelected ("Sound")
for i to n
	s [i] = selected ("Sound", i)
	s$ [i] = selected$ ("Sound", i)
endfor
for i to n
	appendInfoLine: s [i], " ", s$ [i], " ", 's[i]', " ", object [s [i]].nx
endfor
plusObject: a
minusObject: "Sound x", c
nocheck select Sound nada
appendInfoLine: selected# ()
x$ = "Copy: ""w"""
'x$'
appendInfoLine: selected$ ()
