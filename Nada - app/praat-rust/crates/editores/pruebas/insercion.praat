# Praat 7.0.04 foned/TextGridArea.cpp
# Copyright (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
Create TextGrid: -1, 2, "texto puntos", "puntos"
Insert point: 2, -0.75, ""
times# = {-1,-0.75,-0.5,0,0.125,1,1.999999,2}
for i from 2 to 7
    Insert boundary: 1, times#[i]
endfor
Set interval text: 1, 1, "á"
Set interval text: 1, 3, "z"
Set interval text: 1, 4, "सा"
Set interval text: 1, 5, "Ω"
Set interval text: 1, 6, "x"
Set interval text: 1, 7, "y"
for k to size(times#)
    i = Get interval at time: 1, times#[k]
    a = Get start point: 1, i
    b = Get end point: 1, i
    s$ = Get label of interval: 1, i
    appendInfoLine: a, "|", b, "|", s$
endfor
