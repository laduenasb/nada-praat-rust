# SPDX-License-Identifier: GPL-3.0-or-later
"""Ejecuta con Praat.exe y con praat-rust los trozos de guion de cada página del manual, seguidos, y compara la salida, el error y el final.
Uso: python pruebas/trozos_manual.py <trozos.txt> [regex del título]; trozos.txt lo escribe ../manual/examples/vuelca (trozos)."""
import re, sys
from genera import corre, praat, nuestro, tmp, caida
sys.stdout.reconfigure(encoding='utf8')
def des(s): return re.sub(r'\\(.)', lambda m: {'n': '\n', 't': '\t'}.get(m[1], m[1]), s)
pag = {}
for l in open(sys.argv[1], encoding='utf8'):
    t, i, h, p = l.rstrip('\n').split('\t'); pag.setdefault(t, []).append((i, des(p)))
d = tmp / 'manual'; d.mkdir(exist_ok=True); n = [0, 0, 0]; k = [0, 0]
for t, tr in pag.items():
    if len(sys.argv) > 2 and not re.search(sys.argv[2], t): continue
    f = d / 'trozo.praat'; f.write_text(''.join(f'appendInfoLine: "§T{i}"\n{p}' for i, p in tr), encoding='utf8', newline='\n')
    a, b = (corre([str(x), '--run', '--utf8', '--no-pref-files', str(f)]) for x in (praat, nuestro))
    if caida(a): n[2] += 1; print('Praat se cierra:', t); continue
    if a == b: n[0] += 1; k[0] += len(tr); continue
    n[1] += 1; k[1] += len(tr); print('DIFIERE', t, len(tr))
    for x, y in zip(a[:2], b[:2]):
        x, y = x.split('\n'), y.split('\n')
        for q, w in [(q, w) for q, w in zip(x + [''] * (len(y) - len(x)), y + [''] * (len(x) - len(y))) if q != w][:3]: print('  P', q[:160]); print('  R', w[:160])
print(f'{n[0]} páginas iguales ({k[0]} trozos), {n[1]} distintas ({k[1]} trozos), {n[2]} en que Praat se cierra')
