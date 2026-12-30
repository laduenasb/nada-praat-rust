# SPDX-License-Identifier: GPL-3.0-or-later
"""Por qué funciones de espeak pasan los casos de sintesis_casos.py (los mismos que se comparan con Praat.exe).
python generar/espeak.py --huella; cargo build --release --offline --example sintesis; python pruebas/huella.py; python generar/espeak.py"""
import os, subprocess, sys
sys.argv = ['x', 'voces']
from sintesis import CASOS, exe
f = str(exe.with_name('huella.txt')); open(f, 'w').close()
for g, v in CASOS.items():
    for i in range(0, len(v), 40):
        e = ''.join('\t'.join(map(str, (1000, *t[:-1], t[-1].replace('\n', '\\n').replace('\t', '\\t')))) + '\n' for t in v[i:i + 40])
        subprocess.run([exe], input=e.encode(), stdout=subprocess.DEVNULL, env={**os.environ, 'VOZ_HUELLA': f}, timeout=170, check=True)
print(*sorted(set(open(f).read().split())), sep='\n')
