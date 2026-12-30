form: "altura"
  infile: "f", ""
  word: "metodo", "fac"
  real: "suelo", "75"
  real: "techo", "500"
endform
s = Read from file: f$
m = Convert to mono
if metodo$ = "fac"
  p = To Pitch (filtered autocorrelation): 0.01, suelo, techo, 15, "no", 0.03, 0.09, 0.5, 0.055, 0.35, 0.14
elsif metodo$ = "fac2"
  p = To Pitch (filtered autocorrelation): 0.01, suelo, techo, 15, "yes", 0.03, 0.03, 0.3, 0.055, 1, 0.3
elsif metodo$ = "ac"
  p = To Pitch (raw autocorrelation): 0.01, suelo, techo, 15, "no", 0.03, 0.45, 0.01, 0.35, 0.14
elsif metodo$ = "ac2"
  p = To Pitch (raw autocorrelation): 0.01, suelo, techo, 15, "yes", 0.03, 0.3, 0.03, 1, 0.3
elsif metodo$ = "wim1"
  p = To Pitch (raw autocorrelation): 0.001, suelo, techo, 10, "no", 0.1, 0.1, 0.01, 0.9, 0.14
elsif metodo$ = "wim2"
  p = To Pitch (raw autocorrelation): 0.002, suelo, techo, 15, "no", 0.1, 0.45, 0.01, 0.35, 0.14
elsif metodo$ = "wimcc"
  p = To Pitch (raw cross-correlation): 0.01, suelo, techo, 15, "no", 0.25, 0.9, 0.01, 0.35, 0.14
elsif metodo$ = "cc"
  p = To Pitch (raw cross-correlation): 0.01, suelo, techo, 15, "no", 0.03, 0.45, 0.01, 0.35, 0.14
else
  p = To Pitch (shs): 0.01, suelo, 15, 1250, 15, 0.84, techo, 48
endif
n = Get number of frames
writeInfo: ""
for i to n
  t = Get time from frame number: i
  h = Get value in frame: i, "Hertz"
  appendInfoLine: fixed$ (t, 4), " ", h
endfor
