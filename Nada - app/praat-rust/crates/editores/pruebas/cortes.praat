# Praat 7.0.04 foned/SoundAnalysisArea.cpp
# Copyright (C) 1992-2026 Paul Boersma, 2026 yjzxkxdn. GPL-3.0-or-later.
s = Create Sound from formula: "sonido", 1, 0, 0.5, 12000, "(col mod 60) / 60 - 0.5"
pitch = To Pitch (filtered autocorrelation): 0, 50, 800, 15, "no", 0.03, 0.09, 0.50, 0.055, 0.35, 0.14
starts# = {0,0.25,0.5,0.12,0}
ends# = {0,0.25,0.5,0.38,0.5}
for k to 5
    a = starts#[k]
    b = ends#[k]
    selectObject: s
    if a = b
        Extract part: max(0,a-0.005), min(0.5,b+0.005), "rectangular", 1, "yes"
    else
        Extract part: a, b, "rectangular", 1, "yes"
    endif
    Multiply by window: "Gaussian2"
    To Spectrum: "yes"
    n = Get number of bins
    appendInfoLine: n
    for i to n
        x = Get real value in bin: i
        y = Get imaginary value in bin: i
        appendInfoLine: x, " ", y
    endfor
    if a <> b
        selectObject: pitch
        x = Get time of minimum: a, b, "Hertz", "Parabolic"
        y = Get time of maximum: a, b, "Hertz", "Parabolic"
        appendInfoLine: x, " ", y
    endif
endfor
