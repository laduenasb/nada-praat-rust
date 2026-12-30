# Praat 7.0.04 foned/TextGridArea.cpp
# Copyright (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
from comparar import base, praat, rust
import subprocess

def leer(cmd):
    lineas = subprocess.check_output(cmd, encoding="utf8", timeout=120).splitlines()
    return [(float(a).hex(), float(b).hex(), s) for a, b, s in (v.split('|') for v in lineas)]

ref = leer([praat,'--run','--utf8','--no-pref-files',base/'pruebas/intervalos.praat'])
res = leer([rust,'intervalos'])
if len(ref) != 9 or ref != res:
    raise SystemExit(f'Praat {ref!r}, Rust {res!r}')
print("18 extremos exactos y 9 etiquetas idénticas")
