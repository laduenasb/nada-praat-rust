# Praat 7.0.04 foned/SoundArea.cpp
# Copyright (C) 2022-2026 Paul Boersma, 2007 Erez Volk. GPL-3.0-or-later.
Create Sound from formula: "onda", 2, 0, 1, 1024, "(col mod 31) * row / 64"
times# = {0, 0.00048828125, 0.01, 0.123456, 0.5, 0.99, 1}
for k to size(times#)
    for i to 2
        v = Get value at time: i, times#[k], "Sinc70"
        appendInfoLine: v
    endfor
endfor
for k to size(times#) - 1
    for i to 2
        v = Get mean: i, times#[k], times#[k+1]
        appendInfoLine: v
    endfor
endfor
