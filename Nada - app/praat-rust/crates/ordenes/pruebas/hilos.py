# SPDX-License-Identifier: GPL-3.0-or-later
"""Contrasta Pitch, espectrograma, formantes y LPC sin reproducir ni guardar audio."""
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import re
import subprocess
import sys

BASE = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(BASE))
import tope
tope.pon()
os.environ['NADA_SIN_AUDIO'] = '1'

PRAAT = BASE.parents[1] / 'Praat.exe'
RUST = Path('D:/Rust/obra/nada-editores/release/praat-rust.exe')
SONDA = '''s = Create Sound from formula: "sonda", 1, 0, 0.34, 8000, ~ 0.4*sin(2*pi*(180*x+120*x*x))+0.09*sin(2*pi*723*x)+0.02*sin(2*pi*1470*x)
To Pitch: 0.01, 75, 600
n = Get number of frames
writeInfoLine: n
for i to n
    f = Get value in frame: i, "Hertz"
    appendInfoLine: fixed$ (f, 6)
endfor
selectObject: s
To Spectrogram: 0.012, 3900, 0.005, 50, "Gaussian"
for i to 30
    for j to 4
        p = Get power at: 0.01*i+0.01, 180*j
        assert p >= 0
        appendInfoLine: fixed$ (p, 12)
    endfor
endfor
selectObject: s
To Formant (burg): 0.01, 3, 4000, 0.025, 50
for i to 28
    f = Get value at time: 1, 0.02+i*0.01, "Hertz", "Linear"
    assert f > 0
    appendInfoLine: fixed$ (f, 6)
endfor
selectObject: s
To LPC (burg): 6, 0.025, 0.01, 50
To LineSpectralFrequencies: 0.02
valores## = List all frequencies
appendInfoLine: numberOfRows (valores##), "|", numberOfColumns (valores##)
for i to numberOfRows (valores##)
    for j to numberOfColumns (valores##)
        appendInfoLine: fixed$ (valores## [i, j], 6)
    endfor
endfor
To LPC
cuadros = Get number of frames
for i to cuadros
    coef# = Get coefficients in frame: i
    assert size (coef#) = 6
    for j to 6
        appendInfoLine: fixed$ (coef# [j], 10)
    endfor
endfor
a = Get number of coefficients: 1
appendInfoLine: a
'''


def corre(exe, archivo):
    p = subprocess.run([exe, '--run', '--utf8', '--no-pref-files', '--no-plugins', archivo],
                       cwd=archivo.parent, capture_output=True, timeout=45)
    err = p.stderr.decode('utf8', 'replace')
    if p.returncode:
        raise RuntimeError((exe.name, err[-650:]))
    salida = p.stdout.decode('utf8').splitlines()
    filas = re.findall(r'(?m)^(\d+) (\d+) (\S+) (\S+)\s*$', err)
    assert filas and salida, (exe.name, err[:250], salida[:4])
    canales = sorted((int(i), int(c), float(t), float(f)) for c, i, t, f in filas)
    assert [x[0] for x in canales] == list(range(1, int(salida[0]) + 1)), canales
    assert len(salida) > 500 and salida[-1] == '6' and '--undefined--' not in salida
    return salida, canales


if __name__ == '__main__':
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-hilos-') as tmp:
        ruta = Path(tmp) / 'hilos.praat'
        for activo, limite, minimo in [(0, 3, 1), (1, 2, 1), (1, 3, 1), (1, 3, 100), (1, 0, 0)]:
            ruta.write_text(f'Debug multi-threading: {activo}, {limite}, {minimo}, 1\n' + SONDA, encoding='ascii')
            a, b = [corre(exe, ruta) for exe in (PRAAT, RUST)]
            assert a[1] == b[1], [(x, y) for x, y in zip(a[1], b[1]) if x != y][:3]
            if limite:
                assert len({x[1] for x in a[1]}) == (limite if activo and minimo == 1 else 1)
            assert len(a[0]) == len(b[0])
            diferencias = [(i, x, y) for i, (x, y) in enumerate(zip(a[0], b[0])) if x != y]
            assert not diferencias, (len(diferencias), diferencias[:3])
            print(activo, limite, minimo, len(a[1]), 'cuadros y', len(a[0]), 'líneas iguales')
