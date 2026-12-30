# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara la apertura de editores con varios objetos sintéticos.

Desde crates/editores, ejecutar python -B pruebas/editores_combinados.py.
Para repetir un caso, añadir su nombre (por ejemplo Sound+FormantPath).
El pase completo escribe el TSV con las aperturas comprobadas. Un pase
con filtro conserva el informe. Cada diferencia produce un código de salida 1.
"""

import argparse
import csv
import re
from pathlib import Path
from tempfile import TemporaryDirectory

from ventanas_editores import PRUEBAS, Sesion, clase, compara, guion, praat, rust, sendero


SONIDO = 's = Create Sound as pure tone: "muestra", 1, 0, 0.6, 8000, 220, 0.2, 0.01, 0.01\n'
MARCAS = '''t = To TextGrid: "palabra pulsos", "pulsos"
Insert boundary: 1, 0.3
Set interval text: 1, 1, "uno"
Set interval text: 1, 2, "ajeno"
Insert point: 2, 0.2, "tic"
'''
CORRECTOR = '''Create Strings from tokens: "vocabulario", "uno dos tres cuatro cinco", " "
To WordList
Up to SpellingChecker
c = selected()
'''
ORDEN = 'View & Edit'
VALORES = {
    'AmplitudeTier': (0.1, 0.4),
    'DurationTier': (1.5, 0.8),
    'IntensityTier': (55, 75),
    'PitchTier': (180, 260),
    'RealTier': (3, -1.5),
}
CASOS = {f'{tipo}+Sound': tipo for tipo in VALORES}
CASOS.update({
    'PointProcess+Sound': 'PointProcess',
    'CubeGrid+Sound': 'CubeGrid',
    'NoulliGrid+Sound': 'NoulliGrid',
    'SpellingChecker+TextGrid': 'TextGrid',
    'Sound+SpellingChecker+TextGrid': 'TextGrid',
    'Sound+FormantPath': 'FormantPath',
    'TextGrid+FormantPath': 'FormantPath',
    'Sound+TextGrid+FormantPath': 'FormantPath',
})


def rejilla(tipo, temporal):
    """Escribe las dos clases sin orden de creación, con intervalos artificiales."""
    if tipo == 'CubeGrid':
        cuerpo = """0
0.6
"rojo"
"verde"
"azul"
1
0
0.6
2
0
0.3
0.9
0.2
0.1
0.3
0.6
0.1
0.8
0.3
"""
    else:
        cuerpo = """0
0.6
2
"primera"
"segunda"
1
0
0.6
2
0
0.3
2
0.8
0.2
0.3
0.6
2
0.1
0.9
"""
    archivo = temporal / f'partes.{tipo}'
    archivo.write_text(f'File type = "ooTextFile"\nObject class = "{tipo}"\n\n{cuerpo}', encoding='utf8')
    return f'o = Read from file: "{archivo}"\nselectObject: o, s\n'


def prepara(s, caso, temporal):
    tipo = CASOS[caso]
    if tipo == 'FormantPath':
        seleccion = {
            'Sound+FormantPath': 'p, v',
            'TextGrid+FormantPath': 'p, r',
            'Sound+TextGrid+FormantPath': 'p, v, r',
        }
        sendero(s, seleccion[caso])
        return
    if tipo in VALORES:
        primero, segundo = VALORES[tipo]
        crea = (f'o = Create {tipo}: "curva", 0, 0.6\n'
                f'Add point: 0.13, {primero}\nAdd point: 0.41, {segundo}\n'
                'selectObject: o, s\n')
    elif tipo == 'PointProcess':
        crea = ('o = Create empty PointProcess: "pulsos", 0, 0.6\n'
                'Add point: 0.12\nAdd point: 0.21\nAdd point: 0.49\n'
                'selectObject: o, s\n')
    elif tipo == 'TextGrid':
        seleccion = 't, c, s' if caso.startswith('Sound+') else 't, c'
        crea = MARCAS + CORRECTOR + f'selectObject: {seleccion}\n'
    else:
        crea = rejilla(tipo, temporal)
    guion(s, SONIDO + crea)


def comprueba(s, caso, tipo=None, orden=ORDEN):
    assert not s.r.get('avisos'), s.r['avisos']
    antes = {h for _, h in s.p.tapa()}
    ventana = s.editor(orden)
    s.ventana(ventana, caso)
    s.foto(ventana, caso)

    titulo = s.r[f'{caso}: título']
    patron = rf'^\d+\. {tipo or CASOS[caso]} '
    assert re.match(patron, titulo), f'título inesperado: {titulo!r}'
    ventanas = [(t, h) for t, h in s.p.tapa() if h not in antes]
    assert ventanas == [(titulo, ventana)] and clase(ventana) != '#32770', ventanas
    assert s.r[f'{caso}: menús'], 'faltan los menús'
    assert s.r[f'{caso}: controles'], 'faltan los controles'
    if 'SpellingChecker' in caso:
        assert any(t.split('\t')[0].strip() == 'Check spelling in interval'
                   for _, t, _ in s.r[f'{caso}: menús']), 'falta el menú del corrector'
    fotos = [valor for clave, valor in s.r.items() if clave.startswith('foto ')]
    assert fotos, 'falta la captura del dibujo'
    for ancho, alto, rgb in fotos:
        assert ancho > 0 and alto > 0 and len(rgb) == ancho * alto * 3, 'captura incompleta'
        assert min(rgb) != max(rgb), 'captura de un solo color'
    assert s.p.vivo(), 'el programa se ha cerrado'


def recoge(programa, nombre, caso, temporal):
    observaciones = {}
    try:
        with programa(f'combinados-{nombre}') as p:
            sesion = Sesion(p, f'combinados-{nombre}-{caso}')
            observaciones = sesion.r
            prepara(sesion, caso, temporal)
            comprueba(sesion, caso)
    except (AssertionError, SystemExit, OSError, StopIteration) as error:
        observaciones['fallo'] = repr(error)
    return observaciones


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('caso', nargs='?', help='Combinación exacta de clases')
    parser.add_argument('--lista', action='store_true', help='Muestra las combinaciones disponibles')
    args = parser.parse_args()
    if args.lista:
        print(*CASOS, sep='\n')
        return 0
    if args.caso and args.caso not in CASOS:
        parser.error(f'combinación desconocida: {args.caso}; consulta --lista')
    casos = [args.caso] if args.caso else list(CASOS)
    filas = []
    carpeta = Path(PRUEBAS)
    carpeta.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=carpeta, prefix='combinados-') as temporal:
        for caso in casos:
            print(f'== {caso}', flush=True)
            original = recoge(praat, 'praat', caso, Path(temporal))
            traduccion = recoge(rust, 'rust', caso, Path(temporal))
            if compara(original, traduccion) == 0:
                filas.append((caso, ORDEN, 'editores_combinados.py', len(original)))
    if not args.caso:
        informe = Path(__file__).with_suffix('.tsv')
        with informe.open('w', encoding='utf8', newline='') as f:
            escritor = csv.writer(f, delimiter='\t', lineterminator='\n')
            escritor.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
            escritor.writerows(filas)
    print(f'{len(filas)} de {len(casos)} aperturas iguales')
    return int(len(filas) != len(casos))


if __name__ == '__main__':
    raise SystemExit(main())
