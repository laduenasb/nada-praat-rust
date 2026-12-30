# SPDX-License-Identifier: GPL-3.0-or-later
"""¿Se crean igual en Praat y aquí los objetos de objetos.py? Uso: python pruebas/fijas.py [clase…]"""
import sys, genera as g
def una(x):
    c, i, s = x; return c, i, g.prueba((c, None, None, 'random_initializeWithSeedUnsafelyButPredictably (5489)\n' + s + '\n@todos\n' + g.VUELCA))
sys.stdout.reconfigure(encoding='utf8')
with g.concurrent.futures.ThreadPoolExecutor(3) as h:
    for c, i, (_, p, r, s, _) in h.map(una, [(c, i, s) for c in sys.argv[1:] or g.CREA for i, s in enumerate(g.CREA[c])]):
        if r != s or not r[2]:
            print('==', c, i, p.name, '' if r[2] else 'PRAAT: ' + r[1][:200].replace('\n', ' | '))
            for q in (0, 1):
                a, b = r[q].split('\n'), s[q].split('\n'); k = next((k for k, (x, y) in enumerate(zip(a, b)) if x != y), None)
                if r[q] != s[q]: print('  P', a[k][:200] if k is not None else (len(a), a[-2:]), '\n  R', b[k][:200] if k is not None else (len(b), b[-2:]))
