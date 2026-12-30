# SPDX-License-Identifier: GPL-3.0-or-later
"""El título de esta acción no tiene puntos suspensivos. Se usa el botón."""
from pathlib import Path
from tempfile import TemporaryDirectory
from documentos import abre_archivo, espera
from ventanas_editores import Sesion, arbol, elige, guion, pon, praat, pulsa, rust
import struct

DATOS = '''Create simple Matrix: "base", 2, 2, ~ if row = col then row else 0 fi
eigen = To Eigen
red = Create FFNet: "red", 2, 1, 0, 0
Set weight: 1, 1, 1, 1.5
Set weight: 1, 1, 2, -0.75
Set bias: 1, 1, 0.35
selectObject: eigen, red
'''
CASOS = [(1, 2, -2, 2, -2, 2), (2, 1, -3, 2, -1, 2), (1, 2, 0, 0, 0, 0)]


def dibuja(programa, carpeta):
    dibujos = []
    with programa('hiperplano-' + programa.__name__) as p:
        s = Sesion(p, 'intersecciones')
        guion(s, DATOS)
        assert not s.r.get('avisos'), s.r
        picture = p.ventana('Praat Picture')
        for i, valores in enumerate(CASOS):
            # El inicio de Picture puede registrar preferencias del perfil.
            # Dejar exactamente el mismo estado de partida en cada caso.
            guion(s, 'Erase all\n')
            d = s.editor('Draw hyperplane intersections')
            campos = [x[5] for x in sorted(arbol(d), key=lambda x: x[3][1]) if x[1] == 'Edit']
            assert len(campos) == 6, len(campos)
            for campo, valor in zip(campos, valores):
                pon(campo, str(valor))
            pulsa(p, d, 'OK')
            p.calma(picture)
            assert d not in {v for _, v in p.tapa()}, [(t, [x[2] for x in arbol(v) if x[1]=='Static']) for t,v in p.tapa() if v != d and 'Praat' not in t]
            ruta = carpeta / f'{programa.__name__}-{i}.prapic'
            antes = {v for _, v in p.tapa()}
            elige(p, picture, 'File', 'Save as praat picture file...')
            abre_archivo(s, ruta, antes, guardar=True)
            espera(lambda: ruta.is_file() and ruta.stat().st_size > 20, 'falta el dibujo')
            p.calma(picture)
            datos = ruta.read_bytes()
            assert datos.startswith(b'PraatPicture0060') and len(datos) > 32, datos[:35]
            # Graphics_line (107) tiene cuatro argumentos. Exigir un segmento real.
            inicio = datos.rfind(struct.pack('>ff', 107, 4))
            assert inicio >= 0
            x1, y1, x2, y2 = struct.unpack_from('>ffff', datos, inicio + 8)
            assert (x1, y1) != (x2, y2)
            dibujos.append(datos)
            print(programa.__name__, i, len(datos))
    assert len(set(dibujos)) == len(CASOS)
    return dibujos


if __name__ == '__main__':
    registro = Path(__file__).with_suffix('.tsv')
    cabecera = 'clases\torden\tprueba\tcomparaciones\n'
    registro.write_bytes(cabecera.encode())
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-hiperplano-') as d:
        a = dibuja(praat, Path(d))
        b = dibuja(rust, Path(d))
        for i, (x, y) in enumerate(zip(a, b)):
            assert x == y, (i, x[-48:], y[-48:])
            print(i, 'dibujo idéntico')
        registro.write_bytes((cabecera + f'FFNet+Eigen\tDraw hyperplane intersections\tintersecciones.py\t{len(a)}\n').encode())
