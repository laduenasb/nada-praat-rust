# SPDX-License-Identifier: GPL-3.0-or-later
"""Aperturas con listas nativas, Corpus y VowelEditor. Solo se usan objetos sintéticos."""
import argparse
import csv
import ctypes as C
from pathlib import Path
from ventanas_editores import (PRUEBAS, Sesion, arbol, compara, envia, guion,
                               haz_corpus, praat, rust, suelta)

VOCES = ['uno', 'dos', 'tres', 'cuatro', 'cinco']
CASOS = {
    'Strings': ('Strings', 'View & Edit'),
    'Categories': ('Categories', 'View & Edit'),
    'Corpus': ('?', 'View & Edit'),
    'Speakers': ('?', 'View & Edit speakers'),
    'VowelEditor': ('[Objects/New]', 'Create Sound from VowelEditor'),
}


def lista(h):
    # LB_GETCOUNT, LB_GETTEXTLEN y LB_GETTEXT de Win32, en la lista del editor.
    n = envia(h, 0x18B)
    assert n == len(VOCES), n
    filas = []
    for i in range(n):
        largo = envia(h, 0x18A, i)
        assert 0 < largo < 1024, largo
        texto = C.create_unicode_buffer(1025)
        leidos = envia(h, 0x189, i, C.addressof(texto))
        assert leidos == len(texto.value), leidos
        filas.append(texto.value)
    assert all(t.endswith(v) for t, v in zip(filas, VOCES)), filas
    return filas


def observa(s, caso):
    orden = CASOS[caso][1]
    if caso == 'VowelEditor':
        e = suelta(s, caso, 'New', orden + '...')
    else:
        if caso in ('Strings', 'Categories'):
            texto = 'Create Strings from tokens: "palabras", "' + ' '.join(VOCES) + '", " "\n'
            guion(s, texto + ('To Categories\n' if caso == 'Categories' else ''))
        else:
            guion(s, f'Read from file: "{haz_corpus()}"\n')
        e = s.editor(orden)
        s.ventana(e, caso)
        if caso in ('Strings', 'Categories'):
            listas = [x[5] for x in arbol(e) if x[1] == 'ListBox']
            assert len(listas) == 1, listas
            s.r['filas'] = lista(listas[0])
        else:
            s.foto(e, caso)
    titulo = s.r[caso + ': título']
    assert ('Corpus' if caso == 'Speakers' else caso) in titulo, titulo
    assert s.r[caso + ': menús'] and s.r[caso + ': controles']
    if caso not in ('Strings', 'Categories'):
        fotos = [v for k, v in s.r.items() if k.startswith('foto ')]
        assert fotos and all(min(rgb) != max(rgb) for _, _, rgb in fotos)
    assert s.p.vivo()


def recoge(programa, nombre, caso):
    r = {}
    try:
        with programa('otros-' + nombre) as p:
            s = Sesion(p, f'otros-{nombre}-{caso}')
            r = s.r
            observa(s, caso)
    except (AssertionError, SystemExit, OSError, StopIteration) as e:
        r['fallo'] = repr(e)
    return r


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('casos', nargs='*')
    args = parser.parse_args()
    casos = args.casos or CASOS
    Path(PRUEBAS).mkdir(parents=True, exist_ok=True)
    filas = []
    for caso in casos:
        print('==', caso, flush=True)
        a = recoge(praat, 'praat', caso)
        b = recoge(rust, 'rust', caso)
        if not compara(a, b):
            filas.append((*CASOS[caso], caso, len(a)))
    if not args.casos:
        with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
            escritor = csv.writer(f, delimiter='\t', lineterminator='\n')
            escritor.writerow(['clases', 'orden', 'escena', 'comparaciones'])
            escritor.writerows(filas)
    print(len(filas), 'de', len(casos), 'aperturas iguales')
    return int(len(filas) != len(casos))


if __name__ == '__main__':
    raise SystemExit(main())
