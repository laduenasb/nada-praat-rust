# Praat 7.0.04 foned/SoundAnalysisArea.cpp y SoundArea.cpp
# Copyright (C) 1992-2026 Paul Boersma, Erez Volk, yjzxkxdn. GPL-3.0-or-later.
import comparar
# Periodos en torno a 800 y 50 Hz, Nyquist, silencio, fase invertida,
# menos de una muestra, extremos de amplitud y de tiempo.
comparar.partes.append([
    (-1,60,.25,.12,.38),
    (1,14,.1,.02,.48),
    (1,15,.499999,.05,.499999),
    (1,16,.15,0,.025),
    (1,239,.43,.075,.35),
    (1,240,.2,.15,.18),
    (1,241,.31,.07,.45),
    (1,2,.005,.01,.45),
    (0,80,0.0,0,.5),
    (1,3,.49999,.49999,.5),
    (1e-15,171,.1,.001,.499),
    (1e12,72,.21,.17,.41),
    (-1e-10,55,.33,.25,.25000000000000006),
    (1,12001,.25,.01,.49),
    (1,6000,.4999,.48,.4999),
    (.8,1,.5,.45,.5)
])
raise SystemExit(bool(comparar.parte(len(comparar.partes))))
