# Praat 7.0.04 foned/SoundAnalysisArea.cpp
# Copyright (C) 1992-2026 Paul Boersma, 2026 yjzxkxdn. GPL-3.0-or-later.
form Listados
    integer period 60
    real a 0.12
    real b 0.38
    real hz 1000
endform
s = Create Sound from formula: "sonido", 1, 0, 0.5, 12000, "(col mod period) / period - 0.5"
To Spectrogram: 0.005, 5000, 0.5/1500, 10, "Gaussian"
v = Get power at: a, hz
appendInfoLine: v
selectObject: s
pitch = To Pitch (filtered autocorrelation): 0, 50, 800, 15, "no", 0.03, 0.09, 0.50, 0.055, 0.35, 0.14
appendInfoLine: "F0"
n = Get number of frames
for i to n
    t = Get time from frame number: i
    if t >= a and t <= b
        v = Get value in frame: i, "Hertz"
        appendInfoLine: fixed$(t,6), "   ", fixed$(v,6)
    endif
endfor
plusObject: s
To PointProcess (cc)
appendInfoLine: "P"
n = Get number of points
for i to n
    t = Get time from index: i
    if t >= a and t <= b
        appendInfoLine: fixed$(t,12)
    endif
endfor
selectObject: s
To Intensity: 50, 0, "yes"
appendInfoLine: "I"
n = Get number of frames
for i to n
    t = Get time from frame number: i
    if t >= a and t <= b
        v = Get value in frame: i
        appendInfoLine: fixed$(t,6), "   ", fixed$(v,6)
    endif
endfor
selectObject: s
To Formant (burg): 0, 5, 5500, 0.025, 50
appendInfoLine: "F"
n = Get number of frames
for i to n
    t = Get time from frame number: i
    if t >= a and t <= b
        f1 = Get value at time: 1, t, "Hertz", "Linear"
        f2 = Get value at time: 2, t, "Hertz", "Linear"
        f3 = Get value at time: 3, t, "Hertz", "Linear"
        f4 = Get value at time: 4, t, "Hertz", "Linear"
        appendInfoLine: fixed$(t,6), "   ", fixed$(f1,6), "   ", fixed$(f2,6), "   ", fixed$(f3,6), "   ", fixed$(f4,6)
    endif
endfor
