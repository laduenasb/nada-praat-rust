t$ = "../../../../../Laboratorio/praat-fuente/test/"
writeInfoLine: numberOfSelected ()
a = Read from file: t$ + "fon/test.Sound"
b = Read from file: t$ + "stat/pb.Table"
Rename: "test"
c = Read from file: t$ + "stat/pb.Table"
appendInfoLine: a, " ", b, " ", c, " ", numberOfSelected (), " ", selected$ (), " ", selected (), " ", selected$ ("Table")
select all
appendInfoLine: selected# (), "|", selected# ("Table"), "|", numberOfSelected ("Sound"), "|", selected ("Table"), "|", selected ("Table", 1), "|", selected ("Table", -1), "|", selected$ ("Table", 2), "|", selected (2)
minus Sound test
appendInfoLine: selected# ()
selectObject: a, "Table pb"
appendInfoLine: selected# ()
minusObject: a
plusObject: "Table test"
appendInfoLine: selected# ()
selectObject: { a, b }
appendInfoLine: selected# ()
select a
plus b
minus 'a'
appendInfoLine: selected# ()
appendInfoLine: object [a].nx, " ", object [a].xmin, " ", object [a].xmax, " ", object [a].dx, " ", object [a].ymax, " ", object [a].nrow, " ", object [a].ncol
appendInfoLine: Sound_test.nx, " ", Sound_test [1], " ", Sound_test [100], " ", Sound_test [1, 5], " ", object [a, 3], " ", object [a, 1, 3], " ", Sound_test (0.01), " ", object (a, 0.01)
appendInfoLine: object [b].nrow, " ", object [b].ncol, " ", object$ [b, 1, 1], " ", object$ [b].col$ [1], " ", Table_pb [2, 3], " ", Table_pb$ [2, "Vowel"], " ", Table_pb [2, "F1"]
appendInfoLine: objectsAreIdentical (a, a), objectsAreIdentical (b, c)
selectObject: a
Copy: "copia rara"
d = selected ()
appendInfoLine: selected$ (), " ", objectsAreIdentical (a, d)
Rename: "otra"
appendInfoLine: selected$ ()
e# = Copy: "vector"
appendInfoLine: e#
Remove
appendInfoLine: numberOfSelected ()
removeObject: b, c
select all
appendInfoLine: selected# ()
Remove
select all
appendInfoLine: numberOfSelected ()
x = Sound_test.nx
