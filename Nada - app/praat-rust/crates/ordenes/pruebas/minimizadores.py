# SPDX-License-Identifier: GPL-3.0-or-later
"""Coteja la minimizacion de FFNet y Kruskal con datos sinteticos."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

AQUI = Path(__file__).resolve().parent
BASE = AQUI.parents[2]
sys.path.insert(0, str(BASE))
import tope

PRAAT = BASE.parents[1] / 'Praat.exe'
RUST = Path('D:/Rust/obra/nada-editores/release/praat-rust.exe')
CASOS = AQUI / 'casos.txt'
FFNET = 'MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_ActivationList_learnSlow'
INDSCAL = 'CONVERT_ALL_TO_MULTIPLE__Distances_to_Configuration_indscal'
SEMILLA = 'random_initializeWithSeedUnsafelyButPredictably (5489)\n'


def caso(codigo):
    cabecera = f'\n%% {codigo}\n'
    return CASOS.read_text(encoding='utf8').split(cabecera, 1)[1].split('\n%% ', 1)[0]


def ffnet(lento):
    inicio = caso(FFNET).split('\nLearn slow:', 1)[0].replace('@DATOS/fn.txt', 'fn.txt')
    accion = 'Learn slow: 100, 0.001, 0.1, 0, "minimum-squared-error"' if lento else (
        'Learn: 100, 0.001, "minimum-squared-error"'
    )
    return inicio + '\n' + accion + '''
selectObject: f
m = Get minimum
writeInfoLine: fixed$ (m, 10)
Extract weights: 1
To Matrix
nr = Get number of rows
nc = Get number of columns
for i to nr
    for j to nc
        peso = Get value in cell: i, j
        appendInfoLine: fixed$ (peso, 10)
    endfor
endfor
'''


def kruskal(repeticiones):
    inicio = caso(INDSCAL).split('\nTo Distance', 1)[0]
    return inicio + f'''
To Dissimilarity
d = selected ()
Create TableOfReal: "inicio", 6, 2
Formula: ~ sin (row * col) + row / 10
To Configuration
plusObject: d
To Configuration (kruskal): "Primary approach", "Kruskal's stress-1", 1e-5, 30, {repeticiones}
writeInfo: ""
for i to 6
    for j to 2
        x = Get value: i, j
        appendInfoLine: fixed$ (x, 10)
    endfor
endfor
'''


def corre(exe, ruta):
    proceso = subprocess.run(
        [exe, '--run', '--utf8', '--no-pref-files', '--no-plugins', ruta],
        cwd=ruta.parent, capture_output=True, timeout=45, check=False,
    )
    error = proceso.stderr.decode('utf8', 'replace').replace('\r\n', '\n')
    if proceso.returncode:
        raise RuntimeError((str(exe), error[-1000:]))
    valores = proceso.stdout.decode('utf-8-sig').splitlines()
    assert valores and all(re.fullmatch(r'-?[0-9]+\.[0-9]{10}', v) for v in valores)
    minimos = re.findall(
        r'Minimizer_minimize: minimum ([^ ]+) reached *\n'
        r'after (\d+) iterations and (\d+) function calls\.', error,
    )
    actuales = re.findall(r'(?m)^Current (\d+): minimum = (\S+)$', error)
    return (
        valores,
        [(f'{float(m):.10f}', int(i), int(llamadas)) for m, i, llamadas in minimos],
        [(int(i), f'{float(m):.10f}') for i, m in actuales],
    )


def main():
    tope.pon()
    os.environ['NADA_SIN_AUDIO'] = '1'
    with TemporaryDirectory(prefix='nada-minimizadores-') as tmp:
        carpeta = Path(tmp)
        for nombre in ('fn.txt', 'af.txt'):
            shutil.copyfile(AQUI / 'datos' / nombre, carpeta / nombre)
        ruta = carpeta / 'minimizadores.praat'
        pruebas = [
            ('Learn', ffnet(False), 0),
            ('Learn slow', ffnet(True), 0),
            ('Kruskal 1', kruskal(1), 1),
            ('Kruskal 3', kruskal(3), 3),
        ]
        for nombre, guion, repeticiones in pruebas:
            ruta.write_text(SEMILLA + guion, encoding='utf8')
            a, b = [corre(exe, ruta) for exe in (PRAAT, RUST)]
            assert a == b, (nombre, a, b)
            assert [i for i, _ in a[2]] == list(range(1, repeticiones + 1)), (nombre, a)
            if repeticiones:
                assert len(a[0]) == 12, (nombre, a)
            else:
                assert len(a[0]) > 1 and len(a[1]) == 1, (nombre, a)
            print(f'{nombre}: {len(a[0])} valores, {len(a[1])} avisos de convergencia y {len(a[2])} de repeticion iguales')


if __name__ == '__main__':
    main()
