# SPDX-License-Identifier: GPL-3.0-or-later
"""Comprueba las cuatro estrategias de fuentes EPS con perfiles temporales de Rust."""
from pathlib import Path
from tempfile import TemporaryDirectory

from documentos import abre_archivo, espera
from preferencias import inicia
from ventanas_editores import Sesion, elige, guion


DIBUJO = 'Select outer viewport: 1, 4, 1, 3\nText top: "yes", "Texto EPS"\n'
DIBUJO += 'Create simple Matrix: "m", 3, 3, ~ 3 * (row - 1) + col - 1\nPaint cells: 0, 0, 0, 0, 0, 8\n'
CODIFICACION = {
    'automatic': [
        '/TimesNewRomanPSMT /Font resourcestatus',
        '{ pop pop /TimesNewRomanPSMT /Times-Roman-Praat PraatEncode }',
        '{ /Times-Roman /Times-Roman-Praat PraatEncode }',
        'ifelse',
    ],
    'Linotype': ['/Times-Roman /Times-Roman-Praat PraatEncode'],
    'Monotype': ['/TimesNewRoman /Times-Roman-Praat PraatEncode'],
    'PS Monotype': ['/TimesNewRomanPSMT /Times-Roman-Praat PraatEncode'],
}


def exporta(carpeta, estrategia, fuente='Times', tamano=10):
    perfil = carpeta / (estrategia + '-' + fuente)
    perfil.mkdir()
    gris = 'photocopyable' if estrategia in ('Linotype', 'Monotype') else 'finest'
    (perfil / 'Preferences.txt').write_text(
        f'Printer.fontChoiceStrategy: {estrategia}\nPrinter.spots: {gris}\n'
        f'Picture.font: {fuente}\nPicture.fontSize: {tamano}\n', encoding='ascii')
    ruta = perfil / 'dibujo.eps'
    assert not ruta.exists()
    with inicia(perfil, 'eps-' + estrategia.replace(' ', '-')) as p:
        s = Sesion(p, 'eps')
        h = p.ventana('Praat Picture')
        guion(s, DIBUJO)
        assert not s.r.get('avisos'), s.r
        antes = {v for _, v in p.tapa()}
        elige(p, h, 'File', 'Save as EPS file...')
        abre_archivo(s, ruta, antes, guardar=True)
        p.calma(h)
        espera(lambda: ruta.is_file() and ruta.stat().st_size > 100, 'falta el EPS')
        assert p.vivo()

    eps = ruta.read_text(encoding='ascii')
    assert eps.startswith('%!PS-Adobe-3.0 EPSF-3.0\n') and eps.endswith('%%EOF\n')
    _, cuerpo = eps.split('%%EndSetup\n', 1)
    codificacion = [linea for linea in cuerpo.splitlines()
                    if 'PraatEncode' in linea or 'resourcestatus' in linea or linea == 'ifelse']
    base, secundaria = {
        'Times': ('Times-Roman', 'TimesNewRomanPSMT'),
        'Helvetica': ('Helvetica', 'ArialMT'),
        'Palatino': ('Palatino-Roman', 'BookAntiquaPSMT'),
        'Courier': ('Courier', 'CourierNewPSMT'),
    }[fuente]
    esperado = [l.replace('Times-Roman', base).replace('TimesNewRomanPSMT', secundaria)
                for l in CODIFICACION[estrategia]]
    assert codificacion == esperado, (estrategia, codificacion)
    assert f'/{base}-Praat {int(tamano * 600 / 72)} selectfont\n' in cuerpo, cuerpo[:500]
    assert '(Texto EPS) show\n' in cuerpo
    matriz = 'ffe6cdb49b82695037' if gris == 'photocopyable' else 'ffdfbf9f7f5f3f1f00'
    assert '\n' + matriz + '\n' in cuerpo, (gris, cuerpo[-250:])
    print(estrategia, gris, fuente, tamano, 'correcto')


if __name__ == '__main__':
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-eps-') as d:
        for estrategia in CODIFICACION:
            exporta(Path(d), estrategia)
        for fuente, tamano in [('Helvetica', 12), ('Palatino', 18), ('Courier', 24)]:
            exporta(Path(d), 'automatic', fuente, tamano)
