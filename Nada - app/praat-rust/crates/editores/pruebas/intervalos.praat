# Praat 7.0.04 foned/TextGridArea.cpp
# Copyright (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
Create TextGrid: -1, 2, "texto puntos", "puntos"
Insert boundary: 1, 0
Insert boundary: 1, 0.125
Set interval text: 1, 1, "árbol"
Set interval text: 1, 3, "सा"
times# = {-1, -0.01, -1e-15, 0, 1e-15, 0.12499999999999999, 0.125, 1, 2}
for k to size(times#)
    i = Get interval at time: 1, times#[k]
    a = Get start point: 1, i
    b = Get end point: 1, i
    s$ = Get label of interval: 1, i
    appendInfoLine: a, "|", b, "|", s$
endfor
