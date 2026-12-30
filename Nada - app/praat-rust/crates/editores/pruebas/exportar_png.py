# SPDX-License-Identifier: GPL-3.0-or-later
"""Guardar gráficos sintéticos en D:/Nada-pruebas mediante los menús de Windows."""
import csv
import hashlib
from pathlib import Path
import struct
from tempfile import TemporaryDirectory

from documentos import abre_archivo, espera
from ventanas_editores import Sesion, elige, guion, praat, rust

CASOS = [
    'Select outer viewport: 1, 4, 1, 3\nAxes: 0, 1, 0, 1\nDraw inner box\nDraw line: 0, 0, 1, 1\n',
    'Erase all\nSelect outer viewport: 1, 4, 1, 3\nPaint rectangle: "red", 0.1, 0.4, 0.2, 0.5\n'
    'Text top: "yes", "Nāda"\n',
]


def exporta(programa, carpeta):
    datos = {}
    with programa('png-' + programa.__name__) as p:
        s = Sesion(p, 'png')
        h = p.ventana('Praat Picture')
        for i, dibujo in enumerate(CASOS):
            guion(s, dibujo)
            assert not s.r.get('avisos'), s.r
            for dpi in (300, 600):
                ruta = carpeta / f'{programa.__name__}-{i}-{dpi}.png'
                assert not ruta.exists()
                antes = {v for _, v in p.tapa()}
                elige(p, h, 'File', f'Save as {dpi}-dpi PNG file...')
                abre_archivo(s, ruta, antes, guardar=True)
                p.calma(h)
                espera(lambda: ruta.is_file() and ruta.stat().st_size > 100, 'falta el PNG')
                b = ruta.read_bytes()
                assert b.startswith(b'\x89PNG\r\n\x1a\n') and b[-8:-4] == b'IEND'
                wh = struct.unpack('>II', b[16:24])
                assert wh == (3*dpi, 2*dpi), wh
                datos[i, dpi] = b
                print(programa.__name__, i, dpi, len(b), hashlib.sha256(b).hexdigest()[:12])
        assert p.vivo()
    return datos


if __name__ == '__main__':
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-png-') as d:
        a, b = exporta(praat, Path(d)), exporta(rust, Path(d))
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
        for dpi in (300, 600):
            assert a[0, dpi] != a[1, dpi], 'los dos dibujos deben ser diferentes'
            if all(a[i, dpi] == b[i, dpi] for i in range(len(CASOS))):
                w.writerow(['[Picture/File]', f'Save as {dpi}-dpi PNG file', 'exportar_png.py', len(CASOS)])
    raise SystemExit(int(a != b))
