# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara el formato de matrices y el orden de los errores de solveSparse#."""
from pathlib import Path
from tempfile import TemporaryDirectory
from formantpath_v0 import corre
from hilos import PRAAT, RUST


def main():
    with TemporaryDirectory(prefix='nada-matrices-') as tmp:
        script = Path(tmp) / 'matrices.praat'
        for rows, cols in [(0, 3), (3, 0), (0, 0), (1, 1), (2, 3)]:
            script.write_text(f'''m## = zero## ({rows}, {cols})
writeInfoLine: "[", fixed$ (m##, 2), "]"
appendInfoLine: "[", m##, "]"
''', encoding='utf8')
            a, b = [corre(exe, script) for exe in (PRAAT, RUST)]
            assert a == b, (rows, cols, a, b)
        script.write_text('''d## = {{1, 2, 3}, {4, 5, 6}}
asserterror The number of rows in the matrix should equal the size of the vector.
x# = solveSparse# (d##, {1}, {0, 0}, undefined, 5, 0.001, 0)
asserterror The number of columns in the matrix should equal the size of start vector.
x# = solveSparse# (d##, {1, 2}, {0, 0}, undefined, 5, 0.001, 0)
asserterror When rounding the real value --undefined--, the result cannot be represented in an integer.
x# = solveSparse# (d##, {1, 2}, {0, 0, 0}, undefined, 5, 0.001, 0)
writeInfoLine: "OK"
''', encoding='utf8')
        for exe in (PRAAT, RUST):
            assert corre(exe, script) == ['OK']
        print('Cinco matrices y tres errores de solveSparse# coinciden')


if __name__ == '__main__':
    main()
