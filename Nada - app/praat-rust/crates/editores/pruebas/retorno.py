# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara la apertura oculta de TextGrid. No invoca el envío de datos."""
import csv
from pathlib import Path
from editores_combinados import SONIDO, MARCAS
from ventanas_editores import Sesion, compara, guion, praat, rust, rotulo


def recoge(programa):
    r = {}
    try:
        with programa('retorno-' + programa.__name__) as p:
            s = Sesion(p, 'retorno-' + programa.__name__)
            r = s.r
            guion(s, SONIDO + MARCAS + '''selectObject: s, t
View & Edit with callback: "pruebaLocal"
''')
            assert not r.get('avisos'), r
            editores = [h for t, h in p.tapa() if '. TextGrid ' in t]
            assert len(editores) == 1, p.tapa()
            e = editores[0]
            s.ventana(e, 'TextGrid')
            s.foto(e, 'rejilla')
            menus = [rotulo(t) for _, t, _ in r['TextGrid: menús']]
            assert menus.count('Send back to calling program') == 1, 'falta la orden de retorno'
            assert r['TextGrid: controles'] and p.vivo()
            w, h, rgb = r['foto rejilla 0']
            assert w * h * 3 == len(rgb) and min(rgb) != max(rgb)
    except (AssertionError, OSError, SystemExit, StopIteration, KeyError) as ex:
        r['fallo'] = repr(ex)
    return r


if __name__ == '__main__':
    a, b = recoge(praat), recoge(rust)
    diferencias = compara(a, b)
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
        if not diferencias:
            w.writerow(['Sound+TextGrid', 'View & Edit with callback', 'retorno.py', len(a)])
    raise SystemExit(int(diferencias != 0))
