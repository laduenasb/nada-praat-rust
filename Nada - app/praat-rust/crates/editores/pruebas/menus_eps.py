# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara los tres menús de exportación de gráficos en escritorios aislados."""
from pathlib import Path
import re
from tempfile import TemporaryDirectory

from documentos import abre_archivo, espera
from exportar_eps import DIBUJO
from ventanas_editores import Sesion, elige, guion, praat, rust


def guarda(programa, carpeta):
    resultados = {}
    with programa('menus-eps-' + programa.__name__) as p:
        s = Sesion(p, 'menus-eps')
        h = p.ventana('Praat Picture')
        guion(s, DIBUJO + 'Text bottom: "yes", "a\\sr\\l~\\sw"\n')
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


if __name__ == '__main__':
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-menus-eps-') as d:
        a = guarda(praat, Path(d))
        b = guarda(rust, Path(d))
        for nombre, x in a.items():
            y = b[nombre]
            if x != y:
                i = next((i for i, (u, v) in enumerate(zip(x, y)) if u != v), min(len(x), len(y)))
                raise AssertionError((nombre, i, x[i:i+80], y[i:i+80]))
            print(nombre, 'igual salvo fecha')
