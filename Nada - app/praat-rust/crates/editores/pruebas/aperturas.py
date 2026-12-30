# SPDX-License-Identifier: GPL-3.0-or-later
"""Aperturas adicionales en el escritorio aislado. Usar sin filtros para renovar el TSV."""
import argparse
import csv
import math
import struct
import wave
from pathlib import Path
from tempfile import TemporaryDirectory

from editores_combinados import CORRECTOR, MARCAS, ORDEN, SONIDO, comprueba, rejilla
from ventanas_editores import (PRUEBAS, Sesion, carga_eeg, carga_erp, carga_multinivel,
                               compara, guion, lee, praat, rust, sendero)

GUIONES = {
    'Artword': 'Create Artword: "aire", 1.0\nSet target: 0.2, 0.7, "Lungs"\n',
    'Manipulation': SONIDO + 'To Manipulation: 0.01, 75, 600\n',
    'OTGrammar': 'Create NoCoda grammar\n',
    'Table': 'Create Table with column names: "tabla", 3, "a b"\nSet string value: 1, "a", "x"\n',
}
CARGA = {'EEG': carga_eeg, 'ERP': carga_erp, 'OTMulti': carga_multinivel}
ORDENES = {'LongSound': 'View', 'FormantPath': 'View & Edit alone', 'TextGrid': 'View & Edit alone'}
CASOS = [*CARGA, *ORDENES, 'LongSound+TextGrid', 'LongSound+SpellingChecker+TextGrid',
         'CubeGrid', 'NoulliGrid', 'OptimalCeilingTier', *GUIONES]


def prepara(s, caso, temporal):
    if caso in CARGA:
        CARGA[caso](s)
    elif caso in GUIONES:
        guion(s, GUIONES[caso])
    elif caso == 'FormantPath':
        sendero(s, 'p')
    elif caso == 'TextGrid':
        guion(s, SONIDO + MARCAS)
    elif caso in ('CubeGrid', 'NoulliGrid'):
        guion(s, rejilla(caso, temporal).split('selectObject:')[0])
    elif caso == 'OptimalCeilingTier':
        lee(s, caso, 0, 1, 2, .2, 5000, .7, 5600)
    elif caso.startswith('LongSound'):
        ruta = temporal / 'larga.wav'
        if not ruta.exists():
            with wave.open(str(ruta), 'wb') as w:
                w.setparams((1, 2, 8000, 0, 'NONE', ''))
                w.writeframes(b''.join(struct.pack('<h', int(8000 * math.sin(i * .13))) for i in range(4800)))
        texto = f'l = Open long sound file: "{ruta}"\n'
        if '+' in caso:
            texto += MARCAS
            if 'SpellingChecker' in caso:
                texto += CORRECTOR + 'selectObject: l, t, c\n'
            else:
                texto += 'selectObject: l, t\n'
        guion(s, texto)
    else:
        raise ValueError(caso)


def recoge(programa, nombre, caso, temporal):
    r = {}
    try:
        with programa('apertura-' + nombre) as p:
            s = Sesion(p, f'apertura-{nombre}-{caso}')
            r = s.r
            prepara(s, caso, temporal)
            comprueba(s, caso, caso.split('+')[-1], ORDENES.get(caso, ORDEN))
    except (AssertionError, SystemExit, OSError, StopIteration) as e:
        r['fallo'] = repr(e)
    return r


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('casos', nargs='*')
    args = parser.parse_args()
    casos = args.casos or CASOS
    filas = []
    Path(PRUEBAS).mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=PRUEBAS, prefix='aperturas-') as temporal:
        for caso in casos:
            print('==', caso, flush=True)
            a = recoge(praat, 'praat', caso, Path(temporal))
            b = recoge(rust, 'rust', caso, Path(temporal))
            if not compara(a, b):
                filas.append((caso, ORDENES.get(caso, ORDEN), 'aperturas.py', len(a)))
    if not args.casos:
        with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
            escritor = csv.writer(f, delimiter='\t', lineterminator='\n')
            escritor.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
            escritor.writerows(filas)
    print(len(filas), 'de', len(casos), 'aperturas iguales')
    return int(len(filas) != len(casos))


if __name__ == '__main__':
    raise SystemExit(main())
