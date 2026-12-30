s = Read from file: "D:/Nada-praat/astra35/wav/real01.wav"
fs = Get sampling frequency
selectObject: s
p = Extract part: 1, 2, "rectangular", 1, "no"
r = Resample: 2*fs, 50
Save as binary file: "D:/Nada-praat/res2x.Sound"
selectObject: p
Save as binary file: "D:/Nada-praat/res1x.Sound"
selectObject: p
q = Resample: 60000, 50
Save as binary file: "D:/Nada-praat/res60.Sound"
selectObject: s
c = To PowerCepstrogram: 60, 0.002, 5000, 50
for k to 6
 selectObject: c
 z = To PowerCepstrum (slice): k*1.1
 n = Get number of quefrency bins
 l$ = "C " + string$ (n)
 for i to n
  v = Get value in bin: i
  l$ = l$ + " " + string$ (v)
 endfor
 appendInfoLine: l$
 for j to 8
  random_initializeWithSeedUnsafelyButPredictably (j)
  m = Get trend line slope: 0.001, 0, "Straight", "Robust slow"
  appendInfoLine: "S ", m
 endfor
endfor
