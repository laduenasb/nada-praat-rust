form: "dibuja"
  infile: "f", ""
  real: "sa", "110.9"
  real: "desde", "0"
  real: "hasta", "20"
  outfile: "png", "x.png"
endform
s = Read from file: f$
m = Convert to mono
p = To Pitch (raw autocorrelation): 0.01, sa * 0.7, sa * 4.1, 15, "yes", 0.03, 0.3, 0.03, 1, 0.3
Erase all
Select outer viewport: 0, 10, 0, 4
Axes: desde, hasta, -12, 24
for i from -12 to 24
  if i mod 12 = 0
    Black
    Line width: 2
  else
    Silver
    Line width: 1
  endif
  Draw line: desde, i, hasta, i
endfor
Red
Line width: 2
selectObject: p
n = Get number of frames
for i from 2 to n
  t = Get time from frame number: i
  a = Get value in frame: i - 1, "Hertz"
  b = Get value in frame: i, "Hertz"
  if t > desde and t < hasta and a <> undefined and b <> undefined
    a = 12 * log2 (a / sa)
    b = 12 * log2 (b / sa)
    if abs (a - b) < 1.5
      Draw line: t - 0.01, a, t, b
    endif
  endif
endfor
Black
Draw inner box
Marks bottom every: 1, 1, "yes", "yes", "no"
Marks left every: 1, 12, "yes", "yes", "no"
Text left: "yes", "Semitonos desde Sa"
Text bottom: "yes", "Segundos"
Save as 300-dpi PNG file: png$
