# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara las 29 casillas de Art en Praat y Rust, su edición y cancelación."""
import csv
from pathlib import Path
from ventanas_editores import Sesion, arbol, compara, guion, pon, praat, pulsa, rust, texto


def formulario(s, nombre, valores):
    d = s.editor('View & Edit')
    assert 'Articulation' in texto(d), texto(d)
    s.ventana(d, nombre)
    campos = sorted((x for x in arbol(d) if x[1] == 'Edit'), key=lambda x: (x[3][1], x[3][0]))
    assert len(campos) == 29, len(campos)
    actuales = [float(x[2]) for x in campos]
    assert actuales == valores, (nombre, actuales)
    return d, campos


def prueba(s):
    guion(s, 'Create Articulation: "control"\n')
    ceros = [0.0] * 29
    valores = [i / 100 for i in range(-14, 15)]
    d, campos = formulario(s, 'inicial', ceros)
    for campo, valor in zip(campos, valores):
        pon(campo[5], str(valor))
    pulsa(s.p, d, 'OK')
    s.p.calma(s.h)
    d, campos = formulario(s, 'aceptado', valores)
    pon(campos[-1][5], '0.8')
    pulsa(s.p, d, 'Cancel')
    s.p.calma(s.h)
    d, _ = formulario(s, 'cancelado', valores)
    pulsa(s.p, d, 'Cancel')
    s.p.calma(s.h)
    guion(s, 'Create Articulation: "otro"\n')
    d, _ = formulario(s, 'otro objeto', ceros)
    pulsa(s.p, d, 'Cancel')
    assert s.p.vivo()


def recoge(programa):
    r = {}
    try:
        with programa('art-' + programa.__name__) as p:
            s = Sesion(p, 'art')
            r = s.r
            prueba(s)
    except (AssertionError, OSError, SystemExit, StopIteration, ValueError) as e:
        r['fallo'] = repr(e)
    return r


if __name__ == '__main__':
    a, b = recoge(praat), recoge(rust)
    diferencias = compara(a, b)
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
        if not diferencias:
            w.writerow(['Art', 'View & Edit', 'articulacion.py', len(a)])
    raise SystemExit(int(diferencias != 0))
