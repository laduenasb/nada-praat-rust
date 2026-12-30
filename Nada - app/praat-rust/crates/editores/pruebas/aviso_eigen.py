# SPDX-License-Identifier: GPL-3.0-or-later
"""El comando retirado muestra el mismo aviso en Eigen y Discriminant."""
import csv
from pathlib import Path
from ventanas_editores import Sesion, compara, guion, praat, rust

CASOS = {
    'PCA': '''Create simple Covariance: "cov", "1 0.2 0.1 2 0 3", "1 2 3", 50
To PCA
''',
    'Eigen': '''Create simple Matrix: "diagonal", 3, 3, "if row = col then row else 0 fi"
To Eigen
''',
    'Discriminant': '''Create TableOfReal: "tg", 9, 3
Formula: ~ (row mod 3) * col + sin (row * col * 7)
for i to 9
    Set row label (index): i, mid$ ("abcabcabc", i, 1)
endfor
To Discriminant
''',
}


def recoge(programa, crea):
    r = {}
    try:
        with programa('eigen-' + programa.__name__) as p:
            s = Sesion(p, 'eigen')
            r = s.r
            guion(s, crea + '''nowarn Draw eigenvalues (scree)...
Draw eigenvalues (scree)...
writeInfoLine: "terminado ", numberOfSelected()
''')
            avisos = r.get('avisos', [])
            assert len(avisos) == 1 and 'Cumulative' in str(avisos), avisos
            r['después'] = (s.info() or '').strip()
            assert r['después'] == 'terminado 1', r
    except (AssertionError, OSError, SystemExit, StopIteration) as ex:
        r['fallo'] = repr(ex)
    return r


if __name__ == '__main__':
    filas = []
    for tipo, crea in CASOS.items():
        a, b = recoge(praat, crea), recoge(rust, crea)
        if not compara(a, b):
            filas.append(tipo)
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
        for tipo, clases in [('?', {'PCA', 'Eigen'}), ('Discriminant', {'Discriminant'})]:
            if clases.issubset(filas):
                w.writerow([tipo, 'Draw eigenvalues (scree)', 'aviso_eigen.py', 2 * len(clases)])
    raise SystemExit(int(len(filas) != len(CASOS)))
