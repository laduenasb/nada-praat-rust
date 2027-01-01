# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara los tres menús de exportación de gráficos en escritorios aislados."""
from pathlib import Path
import re
from struct import pack
from tempfile import TemporaryDirectory

from documentos import abre_archivo, espera
from exportar_eps import DIBUJO
from ventanas_editores import Sesion, elige, guion, praat, rust


def guarda(programa, carpeta, dibujo=DIBUJO):
    resultados = {}
    with programa('menus-eps-' + programa.__name__) as p:
        s = Sesion(p, 'menus-eps')
        h = p.ventana('Praat Picture')
        guion(s, dibujo + 'Text bottom: "yes", "a\\sr\\l~\\sw"\n')
        assert not s.r.get('avisos'), s.r
        for i, opcion in enumerate(('Save as EPS file...', 'Save as fontless EPS file (XIPA)...',
                                    'Save as fontless EPS file (SILIPA)...')):
            ruta = carpeta / f'{programa.__name__}-{i}.eps'
            assert not ruta.exists()
            antes = {v for _, v in p.tapa()}
            elige(p, h, 'File', opcion)
            abre_archivo(s, ruta, antes, guardar=True)
            p.calma(h)
            espera(lambda: ruta.is_file() and ruta.read_bytes().endswith(b'%%EOF\r\n'), 'falta el EPS')
            datos, n = re.subn(rb'(?m)^%%CreationDate: [^\r\n]{24}(?=\r\n)', b'%%CreationDate:', ruta.read_bytes())
            assert n == 1 and datos.startswith(b'%!PS-Adobe-3.0 EPSF-3.0\r\n')
            resultados[opcion] = datos
            print(programa.__name__, opcion, len(datos))
        assert p.vivo()
    assert len(set(resultados.values())) == 3
    return resultados


def compara(antiguo):
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-menus-eps-') as d:
        carpeta = Path(d)
        dibujo = DIBUJO
        if antiguo:
            ops = [101, 4, 0, 1, 59, 60, 104, 4, 0, 1, 0, 1,
                   126, 1, -0.5, 107, 4, 0, 0, 1, 1,
                   126, 1, 2.75, 148, 4, 0.25, 0.75, 0.25, 0.75]
            ruta = carpeta / 'palette.prapic'
            ruta.write_bytes(b'PraatPicture0060' + pack(f'>i{len(ops)}f', len(ops), *ops))
            dibujo = ('Select outer viewport: 0, 1, 0, 1\n'
                      f'Read from praat picture file: "{ruta.as_posix()}"\n')
        a = guarda(praat, carpeta, dibujo)
        b = guarda(rust, carpeta, dibujo)
        for nombre, x in a.items():
            y = b[nombre]
            if x != y:
                i = next((i for i, (u, v) in enumerate(zip(x, y)) if u != v), min(len(x), len(y)))
                raise AssertionError((nombre, i, x[i:i+80], y[i:i+80]))
            if antiguo:
                assert b'0.865 0.034 0.026 setrgbcolor' in y, nombre
            print(nombre, 'paleta histórica' if antiguo else 'matriz', 'igual salvo fecha')


if __name__ == '__main__':
    compara(False)
    compara(True)
