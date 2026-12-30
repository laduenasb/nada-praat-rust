# SPDX-License-Identifier: GPL-3.0-or-later
"""Repite las cinco escenas KlattGrid y registra solo las comparaciones completas."""
import csv
from pathlib import Path
from ventanas_editores import compara, corre, praat, rust

if __name__ == '__main__':
    filas = []
    for i in range(1, 6):
        escena = f'klatt{i}'
        a = corre(praat, 'praat', escena)
        b = corre(rust, 'rust', escena)
        if compara(a, b) or not a or 'avisos' in a:
            raise SystemExit(f'Diferencias en {escena}. Se conserva el informe anterior.')
        for clave in a:
            if not clave.endswith(': título'):
                continue
            titulo = clave.removesuffix(': título')
            necesarias = [titulo + ': ' + k for k in ('título', 'sitio', 'menús', 'controles')]
            necesarias += ['foto ' + titulo + sufijo for sufijo in (' 0', ' con punto 0')]
            if not all(a.get(k) and b.get(k) for k in necesarias):
                raise SystemExit(f'Faltan datos en {escena} para {titulo}')
            filas.append(('KlattGrid', titulo.removesuffix('...'), escena, len(necesarias)))
    if len({f[1] for f in filas}) != 24 or len(filas) != 24:
        raise SystemExit('Se esperaban 24 ventanas distintas.')
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'escena', 'comparaciones'])
        w.writerows(filas)
