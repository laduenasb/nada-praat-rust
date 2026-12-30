# SPDX-License-Identifier: GPL-3.0-or-later
"""Sólo Rust. Cierre normal, recarga de audio y Picture, modo sin preferencias y entrega de TextGrid."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory

from ajustes_audio import abre, cierra, CASOS
from documentos import espera
from editores_combinados import SONIDO, MARCAS
from ventanas_editores import Programa, Sesion, elige, guion, pon, u, WM_CLOSE, menus, pulsa, arbol, envia

EXE = Path(os.environ['CARGO_TARGET_DIR'], 'release', 'praat.exe')


def inicia(d, nombre, ignorar=False):
    args = [f'"--pref-dir={d}"', '--no-plugins']
    if ignorar:
        args.append('--no-pref-files')
    return Programa(str(EXE), args, 'pref-' + nombre)


def preferencias(d):
    f = d / 'Preferences.txt'
    ajena = 'Otra.clave: हिन्दी'
    f.write_bytes(b'\xfe\xff' + (ajena + '\r\n').encode('utf-16-be'))
    for modo in ['editar', 'recargar', 'sin']:
        antes = f.read_bytes()
        with inicia(d, modo, modo == 'sin') as p:
            s = Sesion(p, modo)
            for nombre, (inicial, cambios, final) in CASOS.items():
                cuadro, campos = abre(s, nombre, nombre, final if modo == 'recargar' else inicial)
                if modo == 'editar':
                    for campo, valor in zip(campos, cambios):
                        pon(campo[5], valor)
                cierra(s, cuadro, 'OK')
            u.PostMessageW(s.h, WM_CLOSE, 0, 0)
            espera(lambda: not p.vivo(), 'no se cerró el proceso')
        despues = f.read_bytes()
        assert ajena in despues.decode('utf-16')
        assert (antes == despues) == (modo != 'editar')
        print(modo, 'correcto')


def picture(d):
    f = d / 'Preferences.txt'
    f.write_text('Picture.font: courier\nPicture.fontSize: 24\n'
                 'Picture.mouseSelectsInnerViewport: 1\n', encoding='ascii')

    def comprueba(h, fuente, tamano, interior):
        modo = 'inner' if interior else 'outer'
        marcados = {(c[-1], t.split('\t')[0].strip()) for c, t, estado, _ in menus(h)
                    if c and estado == 'marcado' and (c[-1] == 'Font' or t.startswith('Mouse selects '))}
        assert marcados == {('Font', fuente), ('Font', tamano),
                            ('Select', f'Mouse selects {modo} viewport')}, marcados

    for etapa, ajustes in [('editar', ('Courier', '24', True)),
                           ('recargar', ('Palatino', '18', False)),
                           ('sin', ('Times', '10', False))]:
        antes = f.read_bytes()
        with inicia(d, 'picture-' + etapa, etapa == 'sin') as p:
            s = Sesion(p, etapa)
            h = p.ventana('Praat Picture')
            comprueba(h, *ajustes)
            if etapa == 'editar':
                s.orden(h, 'Font', 'Palatino')
                s.orden(h, 'Font', '18')
                s.orden(h, 'Select', 'Mouse selects outer viewport')
                comprueba(h, 'Palatino', '18', False)
                assert not s.r.get('avisos'), s.r
            u.PostMessageW(s.h, WM_CLOSE, 0, 0)
            espera(lambda: not p.vivo(), 'no se cerró el proceso')
        if etapa == 'editar':
            datos = dict(linea.split(': ', 1) for linea in f.read_text(encoding='ascii').splitlines())
            assert (datos['Picture.font'], datos['Picture.fontSize'],
                    datos['Picture.mouseSelectsInnerViewport']) == ('Palatino', '18', 'no'), datos
        else:
            assert f.read_bytes() == antes, etapa
        print('Picture', etapa, 'correcto')


def botones(d):
    f = d / 'Buttons.txt'
    # La ruta de prueba no existe. El arranque sólo restaura los rótulos.
    ruta = str(d / 'mi guion.praat')
    f.write_text(f'Add menu command... "Objects" "New" "Vista propia" "" 0 {ruta}\n'
                 f'Add action command... Sound 1 "" 0 "" 0 "Accion propia" "" 0 {ruta}\n'
                 'Hide menu command... "Objects" "New" Create Sound as pure tone...\n', encoding='ascii')
    for etapa in ('cargar', 'volver', 'sin', 'desconocido'):
        if etapa == 'desconocido':
            with f.open('a', encoding='ascii') as salida:
                salida.write('writeInfoLine: "NO EJECUTAR"\n')
        antes = f.read_bytes()
        with inicia(d, etapa, etapa == 'sin') as p:
            s = Sesion(p, etapa)
            titulos = [t for _,t,_,_ in menus(s.h)]
            assert any('Vista propia' in t for t in titulos) == (etapa != 'sin'), etapa
            assert any('Create Sound as pure tone...' in t for t in titulos) == (etapa == 'sin'), etapa
            assert not s.info()
            u.PostMessageW(s.h, WM_CLOSE, 0, 0)
            espera(lambda: not p.vivo(), 'no se cerró el proceso')
        assert b'Accion propia' in f.read_bytes()
        if etapa != 'cargar':
            assert f.read_bytes() == antes, etapa
        print('botones', etapa, 'correcto')


def cambia(d):
    # Sólo cambia el menú y las preferencias del proceso Rust aislado.
    with inicia(d, 'cambia') as p:
        s = Sesion(p, 'cambia')
        guion(s, '''CJK font style settings: "Japanese"
PostScript settings: "no", "photocopyable", "Monotype"
Add menu command: "Objects", "New", "Prueba adicional", "", 0, "C:/no/hay.praat"
''')
        assert not s.r.get('avisos'), s.r
        u.PostMessageW(s.h, WM_CLOSE, 0, 0)
        cerrado = espera(lambda: (not p.vivo()) or next((h for t,h in p.tapa() if 'Confirm Quit' in t), None),
                         'falta el cierre')
        if cerrado is not True:
            pulsa(p, cerrado, 'OK')
            espera(lambda: not p.vivo(), 'no se cerró la ventana')
    assert b'Prueba adicional' in (d / 'Buttons.txt').read_bytes()
    with inicia(d, 'verificar') as p:
        s = Sesion(p, 'verificar')
        assert any('Prueba adicional' in t for _, t, _, _ in menus(s.h))
        for h, menu, orden, seleccion in [
            (s.h, 'Settings', 'CJK font style settings...', {'Japanese'}),
            (p.ventana('Praat Picture'), 'File', 'PostScript settings...', {'photocopyable', 'Monotype'}),
        ]:
            antes = {v for _,v in p.tapa()}
            elige(p, h, menu, orden)
            cuadro = s.nueva(antes, orden)
            marcados = {x[2] for x in arbol(cuadro) if x[1] == 'Button' and envia(x[5], 0x00F0)}
            if menu == 'Settings':
                marcados = {x[2] for x in arbol(cuadro) if x[2] in ('Chinese', 'Japanese')}
            assert marcados == seleccion, marcados
            pulsa(p, cuadro, 'Cancel')
        print('cambios de menú y preferencias gráficas correctos')


def entrega(d):
    with inicia(d, 'retorno', True) as p:
        s = Sesion(p, 'retorno')
        guion(s, SONIDO + MARCAS + '''selectObject: s, t
View & Edit with callback: "pruebaLocal"
''')
        e = next(h for t, h in p.tapa() if '. TextGrid ' in t)
        destino = d / 'praat_backToCaller.Data'
        assert not destino.exists()
        elige(p, e, 'Send back to calling program')
        espera(lambda: destino.exists() and not u.IsWindowVisible(e), 'no se completó el retorno')
        datos = destino.read_text(encoding='utf8')
        assert 'TextGrid' in datos and all(t in datos for t in ('"uno"', '"ajeno"', '"tic"'))
        guion(s, f'''Read from file: "{destino.as_posix()}"
a$ = Get label of interval: 1, 2
b$ = Get label of point: 2, 1
writeInfoLine: a$, "/", b$
''')
        assert (s.info() or '').strip() == 'ajeno/tic', s.r
        print('retorno y relectura correctos')


if __name__ == '__main__':
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada prefs ') as d:
        preferencias(Path(d))
        botones(Path(d))
        entrega(Path(d))
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada picture ') as d:
        picture(Path(d))
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada menus ') as d:
        cambia(Path(d))
