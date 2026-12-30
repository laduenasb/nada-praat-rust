form a
 sentence archivo
endform
s = Read from file: archivo$
c = To PowerCepstrogram: 60, 0.002, 5000, 50
for k to 6
 random_initializeWithSeedUnsafelyButPredictably (k)
 selectObject: c
 a = Get CPPS: "no", 0.01, 0.001, 60, 330, 0.05, "Parabolic", 0.001, 0, "Straight", "Robust slow"
 appendInfoLine: "semilla ", k, " ", a
endfor
