# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara Movie en dos editores ocultos, sin reproducir ni abrir medios del usuario."""
import csv
import wave
from pathlib import Path
from tempfile import TemporaryDirectory

from editores_combinados import comprueba
from ventanas_editores import PRUEBAS, Sesion, compara, guion, png, praat, rust

COLORES = [bytes(x) for x in [(223, 26, 59), (31, 212, 49), (15, 61, 237)]]


def recoge(programa, ruta):
    r = {}
    try:
        with programa('movie-' + programa.__name__) as p:
            s = Sesion(p, 'movie-' + programa.__name__)
            r = s.r
            guion(s, f'Open movie file: "{ruta.as_posix()}"\n')
            comprueba(s, 'Movie', 'Movie')
            fotos = [v[2] for k, v in r.items() if k.startswith('foto ')]
            for color in COLORES:
                assert any(color * 3 in rgb for rgb in fotos), f'falta el fotograma {color.hex()}'
    except (AssertionError, OSError, SystemExit, StopIteration, ValueError) as e:
        r['fallo'] = repr(e)
    return r


if __name__ == '__main__':
    Path(PRUEBAS).mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=PRUEBAS, prefix='movie-') as d:
        ruta = Path(d, 'peli.wav')
        with wave.open(str(ruta), 'wb') as f:
            f.setparams((1, 2, 8000, 0, 'NONE', ''))
            f.writeframes(bytes(2 * 320 * len(COLORES)))
        for i, color in enumerate(COLORES, 1):
            png(ruta.with_name(f'peli{i}.png'), (32, 32, color * 1024))
        a, b = recoge(praat, ruta), recoge(rust, ruta)
    diferencias = compara(a, b)
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
        if not diferencias:
            w.writerow(['Movie', 'View & Edit', 'pelicula.py', len(a)])
    raise SystemExit(int(diferencias != 0))
