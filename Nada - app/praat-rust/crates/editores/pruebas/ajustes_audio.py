# SPDX-License-Identifier: GPL-3.0-or-later
"""Comprueba Settings en procesos de prueba aislados. Sin reproducir ni grabar."""
import csv
from pathlib import Path
import sys
import time
from ventanas_editores import (Sesion, arbol, compara, elige, pon, praat, pulsa,
                               rust, texto, u)

CASOS = {
    'LongSound settings': (['600'], ['3'], ['10']),
    'Sound recording settings': (['60'], ['21'], ['21']),
    'Sound playing settings': (['0.0', '0.1'], ['0.125', '0.375'], ['0.125', '0.375']),
}


def abre(s, nombre, etiqueta, esperados):
    antes = {x for _, x in s.p.tapa()}
    elige(s.p, s.h, 'Settings', nombre + '...')
    d = s.nueva(antes, nombre)
    s.ventana(d, etiqueta)
    assert nombre in texto(d), texto(d)
    campos = sorted((x for x in arbol(d) if x[1] == 'Edit'), key=lambda x: x[3][1])
    assert [float(x[2]) for x in campos] == list(map(float, esperados)), campos
    return d, campos


def cierra(s, d, boton):
    pulsa(s.p, d, boton)
    s.p.calma(s.h)
    time.sleep(.15)
    assert not u.IsWindowVisible(d), f'{boton} no ha cerrado el formulario'
    assert s.p.vivo()


def observa(programa, nombre):
    r = {}
    inicial, nuevos, al_volver = CASOS[nombre]
    try:
        with programa('ajustes-' + programa.__name__) as p:
            s = Sesion(p, 'ajustes')
            r = s.r
            d, campos = abre(s, nombre, 'inicial', inicial)
            for x, v in zip(campos, nuevos):
                pon(x[5], v)
            cierra(s, d, 'OK')
            d, campos = abre(s, nombre, 'aceptado', al_volver)
            pon(campos[0][5], '2')
            cierra(s, d, 'Cancel')
            d, _ = abre(s, nombre, 'cancelado', al_volver)
            cierra(s, d, 'Cancel')
    except (AssertionError, OSError, SystemExit, StopIteration, ValueError) as e:
        r['fallo'] = repr(e)
    return r


def main():
    filas = []
    casos = sys.argv[1:] or CASOS
    for nombre in casos:
        print('==', nombre, flush=True)
        a, b = observa(praat, nombre), observa(rust, nombre)
        if not compara(a, b):
            filas.append(('[Objects/Settings]', nombre, 'ajustes_audio.py', len(a)))
    if len(sys.argv) == 1:
        with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
            escritor = csv.writer(f, delimiter='\t', lineterminator='\n')
            escritor.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
            escritor.writerows(filas)
    print(len(filas), 'de', len(casos), 'formularios iguales')
    return int(len(filas) != len(casos))


if __name__ == '__main__':
    raise SystemExit(main())
