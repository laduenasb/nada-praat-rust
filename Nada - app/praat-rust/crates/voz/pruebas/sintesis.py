# SPDX-License-Identifier: GPL-3.0-or-later
"""SpeechSynthesizer entero contra Praat.exe: muestras bit a bit, TextGrid y fonemas.
Uso: python pruebas/sintesis.py GRUPO [cuántos] (grupos: ver CASOS). Antes: cargo build --release --offline --example sintesis
El ruido de espeak se siembra con time (NULL): Praat dice el segundo de cada caso y Rust lo usa. Si el segundo cambia a medias, se dice «reloj»."""
import calendar, os, pathlib, re, subprocess, sys, time
from comparar import praat
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[3])); import tope; tope.pon()
sys.stdout.reconfigure(encoding='utf8')
exe = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', r'D:\Rust\obra\nada-voz')) / 'release/examples/sintesis.exe'
def c(texto, idioma='English (Great Britain)', voz='Male1', fonemas=None, entrada=3, salida=2, hz=22050, pausa=0.01, tono=1, rango=1, ppm=175):
    return idioma, voz, fonemas or idioma, entrada, salida, hz, pausa, tono, rango, ppm, texto
EN, ES = 'English (Great Britain)', 'Spanish (Spain)'
exec(open(pathlib.Path(__file__).with_name('sintesis_casos.py'), encoding='utf8').read())
ENT, SAL = {1: 'text only', 2: 'phoneme codes only', 3: 'mixed with tags'}, {1: 'Kirshenbaum_espeak', 2: 'IPA'}
def q(s): return '"' + s.replace('"', '""').replace('\n', '" + newline$ + "').replace('\t', '" + tab$ + "') + '"'
def corre(casos, etiqueta):
    g = ''
    for idioma, voz, fon, ent, sal, hz, pausa, tono, rango, ppm, texto in casos:
        g += f'''s = Create SpeechSynthesizer: {q(idioma)}, {q(voz)}
{"" if fon == idioma else f'View & Edit: {q(idioma)}, {q(voz)}, {q(fon)}'}
Set text input settings: "{ENT[ent]}", "Kirshenbaum_espeak"
Speech output settings: {hz}, {pausa}, {tono}, {rango}, {ppm}, "{SAL[sal]}"
a$ = date_utc$ ( )
nowarn nocheck To Sound: {q(texto)}, 1
b$ = date_utc$ ( )
appendInfo: "§§" + a$ + "|" + b$ + "|"
if numberOfSelected ("Sound") = 1
t = selected ("TextGrid")
o = selected ("Sound")
selectObject: o
n = Get number of samples
appendInfo: n
for j to n
appendInfo: " ", object [o, 1, j]
endfor
selectObject: t
for k to 4
m = Get number of intervals: k
for j to m
x = Get start time of interval: k, j
y = Get end time of interval: k, j
l$ = Get label of interval: k, j
appendInfo: "@", k, " ", x, " ", y, " ", l$
endfor
endfor
selectObject: s
p$ = nocheck Get phonemes from text (space-separated): {q(texto)}
appendInfoLine: "@@", p$
else
appendInfoLine: "ERROR"
endif
select all
Remove
'''
    x = praat(etiqueta, g).split('§§')[1:]; assert len(x) == len(casos), (len(x), len(casos))
    entrada, crudo, reloj = '', [], []
    seg = lambda s: calendar.timegm(time.strptime(s))
    for t, y in zip(casos, x):
        a, b, r = y.split('|', 2); crudo.append(r); reloj.append(a != b)
        entrada += '\t'.join(map(str, (seg(a), *t[:-1], t[-1].replace('\n', '\\n').replace('\t', '\\t')))) + '\n'
    r = subprocess.run([exe], input=entrada.encode(), capture_output=True, timeout=170); y = r.stdout.decode().split('§§')[1:]
    if r.returncode: print('RUST ACABÓ MAL', r.returncode, r.stderr.decode(errors='replace')[-600:])
    bien = 0
    for i, t in enumerate(casos):
        if i >= len(y): print('SIN RESULTADO', t); continue
        a, b = crudo[i].strip('\n'), y[i].strip('\n')
        if a.startswith('ERROR') and b.startswith('ERROR'): bien += 1; print('error en los dos', t[-1][:40], b[:150].replace('\n', ' / ')); continue
        if a == b: bien += 1; continue
        A, B = a.split('@'), b.split('@'); m, n = A[0].split(), B[0].split(); d = [j for j, (u, v) in enumerate(zip(m, n)) if u != v]
        print('DISTINTO' + (' (reloj)' if reloj[i] else ''), t[0], t[1], repr(t[-1][:50]), 'muestras', m[:1], n[:1], 'desde', d[:1], len(d), '| capas', [(u, v) for u, v in zip(A[1:], B[1:]) if u != v][:2])
    print(f'{etiqueta}: {bien}/{len(casos)} idénticos; {sum(int(s.split()[0]) for s in crudo if s[:1].isdigit())} muestras'); return bien
if __name__ == '__main__':
    casos = CASOS[sys.argv[1]]; n = int(sys.argv[2]) if len(sys.argv) > 2 else 12
    if '--caso' in sys.argv: casos = [casos[int(sys.argv[-1])]]
    b = sum(corre(casos[i:i + n], f'{sys.argv[1]}{i}') for i in range(0, len(casos), n)); print('TOTAL', b, len(casos)); sys.exit(b != len(casos))
