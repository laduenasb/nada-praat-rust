# SPDX-License-Identifier: GPL-3.0-or-later
# «Robust slow» (Theil-Sen con sorteo) sobre muchos cuadros, con la semilla fija: Praat.exe y praat-rust gastan el mismo azar en cada hilo.
# Donde Praat agota los 20 intentos devuelve lo que hubiera en la pila; aquí se imita lo medido. Uso: python pruebas/robusto.py
import os, pathlib, subprocess
raiz = pathlib.Path(__file__).resolve().parents[5]
praat = raiz / 'Praat.exe'
nuestro = os.environ.get('PRAAT_RUST', r'D:\Rust\obra\nada-ordenes\release\praat-rust.exe')
tmp = pathlib.Path('D:/Nada-pruebas/ordenes'); tmp.mkdir(parents=True, exist_ok=True)
A = '0.001, 0.0, "Straight", "Robust slow"'
GUION = '''random_initializeWithSeedUnsafelyButPredictably (%d)
s = Create Sound from formula: "s", 1, 0, %s, 8000, ~ exp (-3 * x) * 0.3 * (sin (2*pi*130*x) + 0.7 * sin (2*pi*260*x)) + 0.01 * sin (1e4 * x * x)
p = To PowerCepstrogram: 60, 0.002, 3500, 50
r = Subtract trend: ''' + A + '''
@vuelca
selectObject: p
v = Get CPPS: "yes", 0.02, 0.0005, 60.0, 330.0, 0.05, "none", ''' + A + '''
w = Get CPPS: "no", 0.02, 0.0005, 60.0, 330.0, 0.05, "cubic", ''' + A + '''
appendInfoLine: "cpps ", v, " ", w
q = To Table (CPP values): 70.0, 300.0, 0.05, "cubic", ''' + A + '''
a$ = List: "no"
appendInfoLine: a$
selectObject: p
Subtract trend (in-place): ''' + A + '''
@vuelca
appendInfoLine: "azar ", randomInteger (1, 1000000)
procedure vuelca
	To Matrix
	.m## = Get all values
	for .i to numberOfColumns (.m##)
		appendInfoLine: .i, " ", .m## [60, .i], " ", .m## [200, .i]
	endfor
	appendInfoLine: "suma ", sum (.m##)
endproc
'''
lineas = distintas = 0
for dur in ('0.13', '0.19', '0.6', '1.1'):
    for semilla in (5489, 77, 1234):
        g = tmp / 'robusto.praat'; g.write_text(GUION % (semilla, dur), encoding='utf8', newline='\n')
        a, b = [subprocess.run([str(x), '--run', '--utf8', *(['--no-pref-files', '--no-plugins'] if x == praat else []), str(g)], capture_output=True).stdout.decode('utf8').replace('\r', '').split('\n') for x in (praat, nuestro)]
        assert a[-2].startswith('azar'), a[-3:]   # el guion ha llegado al final
        d = [(x, y) for x, y in zip(a, b) if x != y]; n = len(d) + abs(len(a) - len(b)); lineas += len(a); distintas += n
        print(dur, semilla, len(a), 'líneas,', n, 'distintas', *d[:2])
g.unlink()
print(lineas, 'líneas;', distintas, 'distintas')
