# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara INDSCAL con datos sint?ticos de casos.txt y memoria limitada."""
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
CASOS = Path(__file__).with_name('casos.txt')
ORDEN = 'CONVERT_ALL_TO_MULTIPLE__Distances_to_Configuration_indscal'
MARCA = 'COORDENADAS INDSCAL'
SEED = 'random_initializeWithSeedUnsafelyButPredictably (5489)\n'


def vuelca(clase, filas, columnas):
    return f'''selectObject: "{clase} indscal"
for fila to {filas}
    for columna to {columnas}
        valor = Get value: fila, columna
        assert valor <> undefined
        appendInfoLine: fixed$ (valor, 10)
    endfor
endfor
'''


def casos():
    for cabecera in CASOS.read_text(encoding='utf8').split('\n%% ')[1:]:
        nombre, guion = cabecera.split('\n', 1)
        if nombre == ORDEN:
            yield guion.rstrip()


def corre(exe, archivo, error_esperado=None):
    proceso = subprocess.run(
        [exe, '--run', '--utf8', '--no-pref-files', '--no-plugins', archivo],
        cwd=archivo.parent, capture_output=True, timeout=45, check=False,
    )
    error = proceso.stderr.decode('utf8', 'replace')
    if error_esperado:
        assert proceso.returncode and error_esperado in error, (str(exe), error)
        lineas = error.splitlines()
        inicio = next(i for i, linea in enumerate(lineas) if error_esperado in linea)
        return lineas[inicio:lineas.index('', inicio)]
    if proceso.returncode:
        raise RuntimeError((str(exe), error[-1000:]))
    bruto = proceso.stdout.decode('utf-8-sig').replace('\r\n', '\n')
    informe, separador, coordenadas = bruto.partition(MARCA + '\n')
    assert separador, (str(exe), bruto)
    informe = re.sub(
        r'(?m)^Variance Accounted For = ([0-9.eE+-]+)$',
        lambda m: f'Variance Accounted For = {float(m[1]):.10f}', informe,
    )
    return informe.strip(), coordenadas.splitlines()


def main():
    tope.pon()
    os.environ['NADA_SIN_AUDIO'] = '1'
    guiones = list(casos())
    assert len(guiones) == 2
    # El segundo caso original falla en ambos programas con tres dimensiones.
    # Con dos dimensiones, los mismos datos permiten comparar tres repeticiones.
    variante = guiones[1].replace('To Configuration (indscal): 3,', 'To Configuration (indscal): 2,')
    assert variante != guiones[1]
    guiones.append(variante)
    with TemporaryDirectory(prefix='nada-indscal-') as tmp:
        archivo = Path(tmp) / 'indscal.praat'
        for indice, (guion, dimensiones, pesos) in enumerate(zip(guiones, (2, 3, 2), (True, False, False)), 1):
            assert guion.endswith(', "no"')
            for progreso in (False, True):
                orden = guion[:-len('"no"')] + '"yes"' if progreso else guion
                salida = f'appendInfoLine: "{MARCA}"\n' + vuelca('Configuration', 6, dimensiones)
                if pesos:
                    salida += vuelca('Salience', 3, dimensiones)
                archivo.write_text(SEED + orden + '\n' + salida, encoding='utf8')
                error = 'Zero matrices ??' if indice == 2 else None
                a, b = [corre(exe, archivo, error) for exe in (PRAAT, RUST)]
                if error:
                    assert a == b, (indice, progreso, a, b)
                    print(f'Caso {indice}, progreso={progreso}: {len(a)} lineas de error iguales')
                    continue
                assert a == b, (indice, progreso, a, b)
                assert len(a[1]) == dimensiones * (9 if pesos else 6)
                assert bool(a[0]) == (progreso and pesos), (indice, progreso, a[0])
                if a[0]:
                    assert 'Variance Accounted For = ' in a[0] and 'iterations.' in a[0]
                print(f'Caso {indice}, progreso={progreso}: {len(a[1])} valores y {len(a[0].splitlines())} lineas de informe iguales')


if __name__ == '__main__':
    main()
