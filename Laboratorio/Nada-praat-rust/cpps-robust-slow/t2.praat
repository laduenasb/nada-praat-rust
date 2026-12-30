form a
 integer parte
endform
s = Read from file: "D:/Nada-praat/astra35/wav/real01.wav"
c = To PowerCepstrogram: 60, 0.002, 5000, 50
n = Get number of frames
suma = 0
k = 0
i = parte
while i <= n
 selectObject: c
 t = Get time from frame number: i
 z = To PowerCepstrum (slice): t
 v = Get peak prominence: 60, 330, "Parabolic", 0.001, 0, "Straight", "Robust slow"
 suma += v
 k += 1
 removeObject: z
 i += 4
endwhile
appendInfoLine: suma, " ", k
