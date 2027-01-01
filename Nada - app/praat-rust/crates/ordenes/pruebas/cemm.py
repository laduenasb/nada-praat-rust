# SPDX-License-Identifier: GPL-3.0-or-later
"""Coteja el informe CEMM de las dos ordenes, con datos sinteticos."""
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

BASE = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(BASE))
import tope

PRAAT = BASE.parents[1] / 'Praat.exe'
RUST = Path('D:/Rust/obra/nada-editores/release/praat-rust.exe')
DATOS = '''random_initializeWithSeedUnsafelyButPredictably (5489)
datos = Create TableOfReal: "datos", 24, {dimensiones}
Formula: ~ (if row <= 12 then -3 else 3 fi) * col + sin (row * col) + (row mod 4) / 10
'''
MODELO = '''To GaussianMixture: 2, 0.001, 1, 0, "{almacenamiento}", "Likelihood"
plusObject: datos
'''


def corre(exe, ruta):
    proceso = subprocess.run(
        [exe, '--run', '--utf8', '--no-pref-files', '--no-plugins', ruta],
        cwd=ruta.parent, capture_output=True, timeout=45, check=False,
    )
    if proceso.returncode:
        raise RuntimeError((str(exe), proceso.stderr.decode('utf8', 'replace')))
    salida = proceso.stdout.decode('utf-8-sig')
    return re.sub(r'(?m)(, ML = )([-0-9.eE+]+)',
                  lambda m: m[1] + f'{float(m[2]):.10f}', salida).splitlines()


def main():
    tope.pon()
    os.environ['NADA_SIN_AUDIO'] = '1'
    with TemporaryDirectory(prefix='nada-cemm-') as tmp:
        ruta = Path(tmp) / 'cemm.praat'
        # En Praat 7.0.04 la inversa diagonal multidimensional tiene filas sin inicializar.
        for dimensiones, almacenamiento in ((1, 'Diagonals'), (2, 'Complete')):
            for modo, preparacion, argumentos in (
                ('tabla', '', f'1, 2, "{almacenamiento}", 8, 0.001'),
                ('modelo', MODELO.format(almacenamiento=almacenamiento), '1, 0.001, 8'),
            ):
                for info in ('yes', 'no'):
                    ruta.write_text(
                        DATOS.format(dimensiones=dimensiones) + preparacion + 'writeInfoLine: "Antes"\n'
                        + f'To GaussianMixture (CEMM): {argumentos}, "{info}"\n'
                        + 'appendInfoLine: "Despues"\n', encoding='utf8',
                    )
                    a, b = [corre(exe, ruta) for exe in (PRAAT, RUST)]
                    assert a == b, (dimensiones, modo, info, a, b)
                    assert a[0] == 'Antes' and a[-1] == 'Despues', a
                    if info == 'yes':
                        assert a[1].startswith('iter = 0, ML = ') and a[1].endswith(' (1/n)*Messagelength'), a
                        assert any('removed' in linea for linea in a), a
                    else:
                        assert a == ['Antes', 'Despues'], a
                    print(f'{dimensiones}D, {modo}, informe={info}: {len(a) - 2} lineas de CEMM iguales')


if __name__ == '__main__':
    main()
