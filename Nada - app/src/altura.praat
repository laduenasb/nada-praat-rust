# Altura de una grabación con PRAAT: suma de subarmónicos, una medida cada 10 milisegundos.
# Praat.exe --run --utf8 --no-pref-files altura.praat audio.wav suelo techo maxima
form: "altura"
  infile: "Audio", ""
  real: "Suelo", "80"
  real: "Techo", "500"
  real: "Maxima", "1250"
endform
s = Read from file: audio$
m = Convert to mono
p = To Pitch (shs): 0.01, suelo, 15, maxima, 15, 0.84, techo, 48
n = Get number of frames
writeInfo: ""
for i to n
  t = Get time from frame number: i
  h = Get value in frame: i, "Hertz"
  appendInfoLine: fixed$ (t, 4), " ", h
endfor
