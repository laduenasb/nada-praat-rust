# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara el texto de las órdenes HINT en dos escritorios ocultos.
Desde crates/editores ejecutar python -B pruebas/pistas.py [filtro].
"""
import csv
import hashlib
import re
import sys
import tempfile
from pathlib import Path

from ayudas import RAIZ, CREA, guion_para
from ventanas_editores import Sesion, arbol, clase, elige, envia, pon, praat, rust, WM_CLOSE


def guion(k, orden, tmp):
    if k == 'Label':
        f = tmp / 'antigua.Label'
        f.write_text('File type = "ooTextFile"\nObject class = "Label"\n\n0\n', encoding='utf8')
        crea = f'Read from file: "{f}"'
    elif k == 'SpellingChecker+Strings':
        crea = CREA['SpellingChecker'][0] + '\ncorrector = selected()\n' + CREA['Strings'][0] + '\nplusObject: corrector'
    else:
        crea = guion_para(k, '', tmp)
        assert crea, k
    # Los nombres de menú pueden contener dos puntos o empezar por &.
    return crea + '\ntexto$ = do$("' + orden + '")\nwriteInfoLine: "PISTA ", texto$\n'


def resultados(programa, casos):
    with tempfile.TemporaryDirectory(dir='D:/Nada-pruebas', prefix='pistas-') as tmp, programa('pistas') as p:
        s = Sesion(p, 'pistas')
        antes = {h for _, h in p.tapa()}
        elige(p, s.h, 'Praat', 'New Praat script')
        editor = s.nueva(antes, 'guion')
        campo = next(x[5] for x in arbol(editor) if 'edit' in x[1].lower())
        for n, (k, orden, _) in enumerate(casos):
            marca = f'PISTA {n} '
            texto = guion(k, orden, Path(tmp)).replace('"PISTA "', f'"{marca}"')
            pon(campo, texto.replace('\n', '\r\n'))
            elige(p, editor, 'Run')
            p.calma(editor)
            errores = []
            for titulo, h in p.tapa():
                if clase(h) == '#32770':
                    errores.append(' '.join(x[2] for x in arbol(h) if x[1] == 'Static'))
                    envia(h, WM_CLOSE)
            info = s.info() or ''
            if errores or not info.startswith(marca) or not info[len(marca):].strip():
                print(programa.__name__, k, orden, 'sin respuesta válida', str(errores)[:140])
                yield None
            else:
                yield info[len(marca):]


if __name__ == '__main__':
    filtro = sys.argv[1] if len(sys.argv) > 1 else ''
    with (RAIZ / 'cobertura/ordenes.tsv').open(encoding='utf8') as f:
        casos = [(r['clases'], r['orden'], r['función de Praat'])
                 for r in csv.DictReader(f, delimiter='\t')
                 if r['función de Praat'].startswith('HINT_') and re.search(filtro, r['función de Praat'])]
    if not casos:
        sys.exit('Sin casos')
    originales = list(resultados(praat, casos))
    nuevos = list(resultados(rust, casos))
    filas = []
    for caso, a, b in zip(casos, originales, nuevos, strict=True):
        if a is not None and a == b:
            filas.append((*caso, hashlib.sha256(a.encode('utf8')).hexdigest()))
        else:
            print('pendiente', caso[0], caso[1])
    if not filtro:
        with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
            w = csv.writer(f, delimiter='\t', lineterminator='\n')
            w.writerow(['clases', 'orden', 'función', 'SHA256 del texto coincidente'])
            w.writerows(filas)
    print(len(filas), 'de', len(casos), 'iguales')
    sys.exit(int(len(filas) != len(casos)))
