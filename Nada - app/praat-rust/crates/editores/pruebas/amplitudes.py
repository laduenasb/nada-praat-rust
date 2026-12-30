# Praat 7.0.04 foned/SoundArea.cpp
# Copyright (C) 2022-2026 Paul Boersma, 2007 Erez Volk. GPL-3.0-or-later.
from comparar import base, praat, rust
from itertools import zip_longest
import subprocess

def leer(cmd):
    lineas = subprocess.check_output(cmd, encoding="utf8", timeout=120).splitlines()
    return [float(x.replace('--undefined--','nan')).hex() for x in lineas]

ref = leer([praat,'--run','--utf8','--no-pref-files',base/'pruebas/amplitudes.praat'])
res = leer([rust,'amplitudes'])
print(len(ref), 'amplitudes', ref.count('nan'), 'indefinidos', [(i,x,y) for i,(x,y) in enumerate(zip_longest(ref,res)) if x!=y])
raise SystemExit(len(ref)!=26 or ref!=res)
