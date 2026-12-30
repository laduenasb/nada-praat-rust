# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara los bytes de dibujos propios y su lectura cruzada. No acepta guiones externos."""
import csv
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

RAIZ = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(RAIZ))
import tope
tope.pon()

PRAAT = RAIZ.parents[1] / 'Praat.exe'
RUST = Path('D:/Rust/obra/nada-editores/release/praat-rust.exe')
CARPETA = Path('D:/Nada-pruebas')
CASOS = {
    'linea': 'Draw line: 0, 0, 1, 1',
    'margen': 'Select outer viewport: 1, 5, 1, 4\nAxes: -1, 1, -2, 2\nDraw inner box\nDraw line: -1, -2, 1, 2',
    'texto': 'Text top: "yes", "Nāda — आ"\nText bottom: "no", "prueba"',
    'color': 'Paint rectangle: "red", 0.1, 0.4, 0.3, 0.7\nPaint rectangle: "blue", 0.5, 0.9, 0.2, 0.4',
}


def dibuja(exe, carpeta, caso, entrada=None):
    # Sólo guarda un dibujo en una carpeta nueva de pruebas. Los únicos
    # datos que se leen son dibujos generados aquí mismo.
    if entrada is None:
        ordenes = CASOS[caso]
    else:
        assert entrada in ('original', 'nuevo', 'antiguo')
        ordenes = f'Read from praat picture file: "{entrada}.prapic"'
    destino = carpeta / 'salida.prapic'
    guion = carpeta / 'prueba.praat'
    assert not destino.exists()
    guion.write_text(ordenes + '\nSave as praat picture file: "salida.prapic"\n', encoding='utf8')
    p = subprocess.run([exe, '--run', '--utf8', '--no-pref-files', '--no-plugins',
                        '--FULL-TRUST', guion], cwd=carpeta, capture_output=True, timeout=20)
    if p.returncode:
        raise RuntimeError(f'{exe.name}: {p.stderr.decode("utf8", "replace")[:500]}')
    datos = destino.read_bytes()
    destino.unlink()
    assert datos.startswith(b'PraatPicture0060') and len(datos) > 20
    return datos


def iguales(a, b):
    if a != b:
        i = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
        raise AssertionError(f'byte {i}, tamaños {len(a)} y {len(b)}')


def compara(caso):
    with TemporaryDirectory(dir=CARPETA, prefix='nada-picture-') as d:
        carpeta = Path(d)
        a = dibuja(PRAAT, carpeta, caso)
        b = dibuja(RUST, carpeta, caso)
        iguales(a, b)
        for nombre, datos in [('original', a), ('nuevo', b), ('antiguo', b'PraatPictureFile' + a[16:])]:
            (carpeta / (nombre + '.prapic')).write_bytes(datos)
            x = dibuja(PRAAT, carpeta, caso, nombre)
            y = dibuja(RUST, carpeta, caso, nombre)
            iguales(x, y)
            if nombre != 'antiguo':
                iguales(a, y)
        print(caso, len(a), 'bytes idénticos y tres lecturas iguales')


if __name__ == '__main__':
    fallos = 0
    for caso in CASOS:
        try:
            compara(caso)
        except (AssertionError, OSError, RuntimeError, subprocess.TimeoutExpired) as error:
            print(caso, repr(error))
            fallos += 1
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
        if not fallos:
            for orden, n in [('Save as praat picture file', 1), ('Read from praat picture file', 3)]:
                w.writerow(['[Picture/File]', orden, 'archivos_picture.py', n * len(CASOS)])
    sys.exit(int(fallos != 0))
