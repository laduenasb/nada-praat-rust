form: "marcas y resintesis"
  infile: "f", ""
  folder: "d", "g"
endform
s = Read from file: f$
m = Convert to mono
g = To TextGrid: "sam frase", "sam"
Insert point: 1, 2.5, "sam"
Insert boundary: 2, 4
Set interval text: 2, 1, "mukhda"
Save as text file: d$ + "/marcas.TextGrid"
selectObject: m
k = To Manipulation: 0.01, 77, 450
t = Extract pitch tier
Shift frequencies: 0, 30, 2, "semitones"
plusObject: k
Replace pitch tier
selectObject: k
r = Get resynthesis (overlap-add)
Save as WAV file: d$ + "/subido2.wav"
q = To Pitch (raw autocorrelation): 0.01, 77, 500, 15, "yes", 0.03, 0.3, 0.03, 1, 0.3
b = Get quantile: 0, 0, 0.5, "Hertz"
selectObject: m
q = To Pitch (raw autocorrelation): 0.01, 77, 450, 15, "yes", 0.03, 0.3, 0.03, 1, 0.3
a = Get quantile: 0, 0, 0.5, "Hertz"
writeInfoLine: "semitonos subidos ", fixed$ (12 * log2 (b / a), 2)
