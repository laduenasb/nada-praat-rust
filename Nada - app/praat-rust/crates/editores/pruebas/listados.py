# Praat 7.0.04 foned/SoundAnalysisArea.cpp
# Copyright (C) 1992-2026 Paul Boersma, 2026 yjzxkxdn. GPL-3.0-or-later.
from comparar import base, praat, rust
from itertools import zip_longest
import subprocess

def leer(cmd):
    lineas = subprocess.check_output(cmd, encoding="utf8", timeout=120).splitlines()
    power = float(lineas[0].replace("--undefined--", "nan")).hex()
    headers = ["Time_s   F0_Hz","Time_s","Time_s   Intensity_dB","Time_s   F1_Hz   F2_Hz   F3_Hz   F4_Hz"]
    sections = dict(zip(["F0","P","I","F"],headers))
    return [power]+[sections.get(x,x) for x in lineas[1:]]

errores = 0
for caso in [(60,.12,.38,1000),(101,0,.5,0),(30,.249999,.250001,5000),(16,.02,.48,9000)]:
    args = list(map(str,caso))
    ref = leer([praat,'--run','--utf8','--no-pref-files',base/'pruebas/listados.praat',*args])
    res = leer([rust,'listados',*args])
    fallos = [(i,x,y) for i,(x,y) in enumerate(zip_longest(ref,res)) if x != y]
    errores += len(fallos)
    print(caso,ref[0],len(ref)-5,'filas',len(fallos),'diferencias',fallos[:3])
    for i,x in enumerate(ref):
        if x.startswith('Time_s'):
            print(x, next((j for j in range(i+1,len(ref)) if ref[j].startswith('Time_s')),len(ref))-i-1)
raise SystemExit(bool(errores))
