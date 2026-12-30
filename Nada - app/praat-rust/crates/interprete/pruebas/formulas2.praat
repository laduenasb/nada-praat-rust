t$ = "../../../../../Laboratorio/praat-fuente/test/"
a = Read from file: t$ + "fon/test.Sound"
writeInfoLine: Sound_test [1000], " ", Sound_test (0.02), " ", Sound_test.nx
Formula: "self * 2 + sin (2 * pi * 100 * x) / 10"
appendInfoLine: Sound_test [1000], " ", object [a, 1, 77]
Formula: "if x > 0.01 and x < 0.02 then 0 else self fi"
appendInfoLine: Sound_test [100], " ", Sound_test [2000]
Copy: "b"
Formula: "Sound_test [] + Sound_test (x + 0.001) - self [col + 1] + randomUniform (0, 0)"
appendInfoLine: Sound_b [1500], " ", Sound_b [Sound_b.ncol]
Formula: "object [a] [col] "
