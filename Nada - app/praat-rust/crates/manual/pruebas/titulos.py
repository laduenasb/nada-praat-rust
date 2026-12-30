# SPDX-License-Identifier: GPL-3.0-or-later
"""Pregunta a Praat.exe por cada título del manual con «Go to manual page:». Si existe, responde que por lotes no se puede ver el manual;
si no, que la lista no tiene ese valor. Dos Praat a la vez. Uso: titulos.py <carpeta de trabajo> <desde> <hasta>  (lee titulos.txt y ayudas.txt)"""
import concurrent.futures as cf, pathlib, subprocess, sys
o = pathlib.Path(sys.argv[1]); raiz = pathlib.Path(__file__).resolve().parents[5]
t = list(dict.fromkeys((o / 'titulos.txt').read_text(encoding='utf-8').splitlines())); hay = set(t)
ayuda = {l.split('\t')[1] for l in (o / 'ayudas.txt').read_text(encoding='utf-8').splitlines()} - {''}
sube = lambda x: x[:1].swapcase() + x[1:]
no = [x for x in dict.fromkeys([f(x) for x in t[::15] for f in (sube, lambda x: x + ' ', lambda x: x[:-1])] + ['MIT License', 'GGML and whisper.cpp MIT License', 'Sampled data analysis settings...', 'TextGrid & Sound: Transcribe interval']) if x and x not in hay]
casos = [(x, True) for x in t] + [(x, False) for x in no]
def uno(c):
    x, si = c; f = o / f'g{abs(hash(x))}.praat'
    f.write_text('Go to manual page: "' + x.replace('"', '""') + '"\n', encoding='utf-8')
    r = subprocess.run([str(raiz / 'Praat.exe'), '--run', '--utf8', '--no-pref-files', str(f)], capture_output=True, timeout=60); f.unlink()
    s = (r.stderr + r.stdout).decode('utf-8').split('\r\n')[0].split('\n')[0]
    return s == ('Error: Cannot view a manual from batch.' if si else f'Error: List argument “Page” cannot have the value “{x}”.'), x, si, s
a, b = int(sys.argv[2]), int(sys.argv[3])
with cf.ThreadPoolExecutor(2) as e: r = list(e.map(uno, casos[a:b]))
print(f'{len(casos)} casos ({len(t)} títulos, {len(no)} que no existen); {a}-{b}: {sum(x[0] for x in r)} de {len(r)} iguales; de ayuda sin página:', sorted(x for x in ayuda if x not in hay and sube(x) not in hay))
for x in r:
    if not x[0]: print(x)
