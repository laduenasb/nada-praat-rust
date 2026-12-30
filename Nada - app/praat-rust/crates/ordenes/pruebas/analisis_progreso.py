# SPDX-License-Identifier: GPL-3.0-or-later
"""Comparación por lotes sin archivos de audio. hilos instala el límite de memoria."""
from hilos import PRAAT, RUST
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

MEDIR = '''for j to 24
    y = Get value at sample number: 1, 16*j
    appendInfoLine: fixed$ (y, 10)
endfor
'''

GUION = '''s = Create Sound from formula: "prueba", 1, 0, 0.32, 8000, ~ 0.4*sin(2*pi*183*x)+0.1*sin(2*pi*718*x)
p = To Pitch: 0.01, 75, 600
selectObject: s, p
To PointProcess (cc)
n = Get number of points
assert n > 30
writeInfoLine: n
for i to n
    t = Get time from index: i
    appendInfoLine: fixed$ (t, 10)
endfor
selectObject: s, p
To PointProcess (peaks): 1, 0
m = Get number of points
assert m > 30
appendInfoLine: m
for i to m
    t = Get time from index: i
    appendInfoLine: fixed$ (t, 10)
endfor
selectObject: s
Deepen band modulation: 10, 100, 1200, 3, 30, 50
''' + MEDIR + '''selectObject: s
Reduce noise: 0.02, 0.12, 0.02, 80, 3800, 40, -20, "spectral-subtraction"
''' + MEDIR + '''a = Create Artword: "aire", 0.03
Set target: 0.025, 0.5, "Lungs"
b = Create Speaker: "modelo", "female", "2"
selectObject: a, b
random_initializeWithSeedUnsafelyButPredictably (20261230)
To Sound: 22050, 25, 0, 0, 0, 0, 0, 0, 0, 0, 0
''' + MEDIR


def medir(exe, ruta):
    p = subprocess.run([exe, '--run', '--utf8', '--no-pref-files', '--no-plugins', ruta],
                       cwd=ruta.parent, capture_output=True, timeout=30)
    assert p.returncode == 0, (exe.name, p.stderr.decode('utf8', 'replace')[-450:])
    lineas = p.stdout.decode('utf8').splitlines()
    n = int(lineas[0])
    assert len(lineas) == n + int(lineas[n+1]) + 74 and '--undefined--' not in lineas
    return lineas


if __name__ == '__main__':
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-analisis-') as d:
        ruta = Path(d) / 'analisis.praat'
        ruta.write_text(GUION, encoding='ascii')
        a, b = [medir(exe, ruta) for exe in (PRAAT, RUST)]
        assert a == b, [(i, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y][:5]
        print(a[0], 'pulsos por correlación,', a[int(a[0])+1], 'por picos y 72 muestras iguales a diez decimales')
