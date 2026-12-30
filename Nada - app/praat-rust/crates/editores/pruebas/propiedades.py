# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara el informe de Windows y las opciones PostScript sin imprimir."""
import csv
from pathlib import Path
from ventanas_editores import Sesion, arbol, compara, elige, envia, guion, praat, pulsa, rust


def pantalla(s):
    s.objeto('Technical', 'Report graphical properties')
    s.r['menú'] = s.info()
    assert 'Window positioning area: x =' in (s.r['menú'] or ''), s.r
    guion(s, '''informe$ = Report graphical properties
writeInfoLine: "PRUEBA ", informe$
''')
    s.r['guion'] = s.info()
    assert (s.r['guion'] or '').strip() == 'PRUEBA ' + s.r['menú'].strip(), s.r


def postscript(s):
    h = s.p.ventana('Praat Picture')
    for paso in ['inicio', 'aceptado', 'cancelado', 'guion']:
        if paso == 'guion':
            guion(s, 'PostScript settings: "yes", "finest", "Linotype"\n')
            assert not s.r.get('avisos'), s.r['avisos']
        antes = {x for _, x in s.p.tapa()}
        elige(s.p, h, 'File', 'PostScript settings...')
        d = s.nueva(antes, paso)
        s.ventana(d, paso)
        botones = {x[2]: x[5] for x in arbol(d) if x[1] == 'Button'}
        marcados = sorted(t for t, b in botones.items() if envia(b, 0x00F0))
        s.r[paso] = marcados
        if paso == 'inicio':
            for t in ['Allow direct PostScript', 'photocopyable', 'PS Monotype']:
                envia(botones[t], 0x00F5)
            pulsa(s.p, d, 'OK')
        else:
            assert marcados == (['Allow direct PostScript', 'Linotype', 'finest'] if paso == 'guion'
                                else ['PS Monotype', 'photocopyable']), marcados
            envia(botones['automatic'], 0x00F5)
            pulsa(s.p, d, 'Cancel')
        s.p.calma(h)


def recoge(programa, caso):
    r = {}
    try:
        with programa('propiedades-' + programa.__name__) as p:
            s = Sesion(p, 'propiedades')
            r = s.r
            caso(s)
            assert p.vivo()
    except (AssertionError, OSError, SystemExit, StopIteration, KeyError) as ex:
        r['fallo'] = repr(ex)
    return r


if __name__ == '__main__':
    filas = []
    for caso, clase, orden in [(pantalla, '[Objects/Technical]', 'Report graphical properties'),
                               (postscript, '[Picture/File]', 'PostScript settings')]:
        a, b = recoge(praat, caso), recoge(rust, caso)
        if not compara(a, b):
            filas.append([clase, orden, 'propiedades.py', len(a)])
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
        w.writerows(filas)
    raise SystemExit(int(len(filas) != 2))
