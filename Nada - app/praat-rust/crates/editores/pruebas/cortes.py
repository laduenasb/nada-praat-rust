# Praat 7.0.04 foned/SoundAnalysisArea.cpp
# Copyright (C) 1992-2026 Paul Boersma, 2026 yjzxkxdn. GPL-3.0-or-later.
from comparar import base, praat, rust
from itertools import zip_longest
import subprocess

def leer(cmd):
    return [[float(x).hex() for x in row.split()] for row in
            subprocess.check_output(cmd, encoding="utf8", timeout=120).splitlines()]

ref=leer([praat,'--run','--utf8','--no-pref-files',base/'pruebas/cortes.praat'])
res=leer([rust,'cortes'])
fallos=[(i,x,y) for i,(x,y) in enumerate(zip_longest(ref,res)) if x!=y]
print([int(float.fromhex(x[0])) for x in ref if len(x)==1],len(ref)-7,'bins y 4 tiempos',len(fallos),'filas diferentes',fallos[:3])
raise SystemExit(bool(fallos))
