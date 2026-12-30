# SPDX-License-Identifier: GPL-3.0-or-later
"""Coteja Standards con Praat y prueba cambios y reinicio en un perfil temporal de Rust."""
from ventanas_editores import praat
from preferencias import (Path, TemporaryDirectory, inicia, Sesion, elige, guion, arbol,
                          envia, pulsa, espera, u, WM_CLOSE)


def comprueba(s, modo, esperado):
    antes = {h for _, h in s.p.tapa()}
    orden = f'Text {modo} settings...'
    elige(s.p, s.h, 'Settings', orden)
    h = s.nueva(antes, orden)
    opciones = {x[2] for x in arbol(h) if x[1] == 'Button' and envia(x[5], 0x00F0)}
    assert opciones == {esperado}, (modo, esperado, opciones)
    pulsa(s.p, h, 'Standards')
    s.p.calma(h)
    estandar = 'try UTF-8, then Windows Latin-1' if modo == 'reading' else 'UTF-8'
    marcados = {x[2] for x in arbol(h) if x[1] == 'Button' and envia(x[5], 0x00F0)}
    assert marcados == {estandar}, (modo, estandar, marcados)
    pulsa(s.p, h, 'Cancel')
    s.p.calma(s.h)


def prueba(d):
    f = d / 'Preferences.txt'
    f.write_text('TextEncoding.inputEncoding: MacRoman\nTextEncoding.outputEncoding.2: UTF-16\n',
                 encoding='ascii')
    cambios = ('Windows Latin-1', 'try ISO Latin-1, then UTF-16')
    for nombre, ajustes in [('inicial', ('MacRoman', 'UTF-16')), ('recarga', cambios),
                            ('sin', ('try UTF-8, then Windows Latin-1', 'UTF-8'))]:
        antes = f.read_bytes()
        with inicia(d, 'texto-' + nombre, nombre == 'sin') as p:
            s = Sesion(p, nombre)
            for modo, valor in zip(('reading', 'writing'), ajustes):
                comprueba(s, modo, valor)
            if nombre == 'inicial':
                guion(s, 'Text reading settings: "Windows Latin-1"\n'
                         'Text writing settings: "try ISO Latin-1, then UTF-16"\n')
                assert not s.r.get('avisos'), s.r
                for modo, valor in zip(('reading', 'writing'), cambios):
                    comprueba(s, modo, valor)
            u.PostMessageW(s.h, WM_CLOSE, 0, 0)
            espera(lambda: not p.vivo(), 'no terminó el proceso')
        if nombre == 'inicial':
            # El perfil sólo contiene ASCII. La codificación de exportación
            # de objetos no cambia la del archivo de preferencias.
            contenido = f.read_text(encoding='ascii')
            assert 'TextEncoding.inputEncoding: Windows Latin-1' in contenido
            assert 'TextEncoding.outputEncoding.2: try ISO Latin-1, then UTF-16' in contenido
        else:
            assert f.read_bytes() == antes
        print(nombre, 'correcto')


if __name__ == '__main__':
    with praat('estandar') as p:
        s = Sesion(p, 'estandar')
        comprueba(s, 'reading', 'try UTF-8, then Windows Latin-1')
        comprueba(s, 'writing', 'UTF-8')
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-codificacion-') as d:
        prueba(Path(d))
