# Praat 7.0.04 foned/SoundAnalysisArea.cpp, SoundArea.cpp
# Copyright (C) 1992-2026 Paul Boersma, Erez Volk, yjzxkxdn. GPL-3.0-or-later.
form Comparacion
    real amplitude 1
    integer period 60
    real t 0.25
    real a 0.12
    real b 0.38
endform
s = Create Sound from formula: "prueba", 1, 0, 0.5, 12000, "amplitude * ((col mod period) / period - 0.5)"
z = Get nearest zero crossing: 1, t
appendInfoLine: z
To Pitch (filtered autocorrelation): 0, 50, 800, 15, "no", 0.03, 0.09, 0.50, 0.055, 0.35, 0.14
v = Get value at time: t, "Hertz (logarithmic)", "Linear"
m = Get mean: a, b, "Hertz (logarithmic)"
l = Get minimum: a, b, "Hertz (logarithmic)", "Parabolic"
h = Get maximum: a, b, "Hertz (logarithmic)", "Parabolic"
appendInfoLine: v, " ", m, " ", l, " ", h
selectObject: s
To Intensity: 50, 0, "yes"
v = Get value at time: t, "Linear"
m = Get mean: a, b, "energy"
l = Get minimum: a, b, "Parabolic"
h = Get maximum: a, b, "Parabolic"
appendInfoLine: v, " ", m, " ", l, " ", h
selectObject: s
To Formant (burg): 0, 5, 5500, 0.025, 50
for i to 5
    v = Get value at time: i, t, "Hertz", "Linear"
    m = Get mean: i, a, b, "Hertz"
    w = Get bandwidth at time: i, (a+b)/2, "Hertz", "Linear"
    appendInfoLine: v, " ", m, " ", w
endfor
