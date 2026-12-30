# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara el teclado y el cierre de Demo en un escritorio oculto.

Uso: python -B pruebas/demo_interactivo.py [demo_teclado demo_cierre]
"""
import sys
import time

from ventanas_editores import (
    ESCENAS, WM_CLOSE, arbol, clase, compara, corre, envia, guion, pon, praat, rust, u,
)

WM_CHAR = 0x0102
WM_KEYDOWN = 0x0100
VK_LEFT = 0x25


def espera(s, condicion, descripcion):
    plazo = time.monotonic() + 10
    while time.monotonic() < plazo:
        assert s.p.vivo(), 'el programa se ha cerrado'
        valor = condicion()
        if valor:
            return valor
        time.sleep(.05)
    raise AssertionError((descripcion, s.info(), s.p.tapa(), s.r.get('avisos')))


def info(s, prefijo):
    def lee():
        valor = (s.info() or '').strip()
        return valor if valor.startswith(prefijo) else None
    return espera(s, lee, prefijo)


def recibe(s, titulo):
    return espera(s, lambda: next((h for t, h in s.p.tapa() if t == titulo), None), titulo)


def escena_demo_teclado(s):
    guion(s, '''demoWindowTitle: "Demo de teclado"
demoShow()
writeInfoLine: "esperando"
demoWaitForInput()
writeInfoLine: "letra ", demoKey$(), "|", demoKeyPressed(), demoClicked(), demoInput("añ"), demoInput("ab"), "|", demoShiftKeyPressed(), demoCommandKeyPressed(), demoOptionKeyPressed()
demoWaitForInput()
writeInfoLine: "flecha ", demoKey$(), "|", demoKeyPressed(), demoClicked(), demoInput("←"), demoInput("→")
''')
    v = recibe(s, 'Demo de teclado')
    s.r['antes de teclear'] = info(s, 'esperando')
    dibujo = next((x[5] for x in arbol(v) if 'DrawingArea' in x[1]), None)
    assert dibujo, arbol(v)
    # Praat entrega WM_CHAR de la zona de dibujo como carácter Unicode.
    # La flecha izquierda llega por WM_KEYDOWN y Praat la convierte en «←».
    assert u.PostMessageW(dibujo, WM_CHAR, ord('ñ'), 1)
    s.r['letra'] = info(s, 'letra ')
    assert s.r['letra'] == 'letra ñ|1010|000', s.r['letra']
    assert u.PostMessageW(dibujo, WM_KEYDOWN, VK_LEFT, 1)
    s.r['flecha'] = info(s, 'flecha ')
    assert s.r['flecha'] == 'flecha ←|1010', s.r['flecha']


def escena_demo_cierre(s):
    guion(s, '''demoWindowTitle: "Demo para cerrar"
demoShow()
writeInfoLine: "esperando al cierre"
demoWaitForInput()
writeInfoLine: "esta línea no debe ejecutarse"
''')
    v = recibe(s, 'Demo para cerrar')
    assert info(s, 'esperando al cierre') == 'esperando al cierre'
    antes = {h for _, h in s.p.tapa()}
    assert u.PostMessageW(v, WM_CLOSE, 0, 0)
    s.r['ventana destruida'] = espera(s, lambda: not u.IsWindow(v), 'cerrar Demo durante la espera')
    s.p.calma(s.h)
    s.r['info tras cerrar'] = (s.info() or '').strip()
    assert s.r['info tras cerrar'] == 'esperando al cierre', s.r['info tras cerrar']
    s.r['avisos del cierre'] = [t for t, h in s.p.tapa() if h not in antes and clase(h) == '#32770']
    assert not s.r['avisos del cierre'], s.r['avisos del cierre']
    guion(s, '''demoWindowTitle: "Demo recreada"
demoShow()
writeInfoLine: "sigue ", demoClicked(), demoKeyPressed(), "|", demoKey$()
''')
    recibe(s, 'Demo recreada')
    s.r['nueva ventana'] = info(s, 'sigue ')
    assert s.r['nueva ventana'] == 'sigue 00|', s.r['nueva ventana']


def escena_demo_sin_guion(s):
    guion(s, '''demoWindowTitle: "Espera"
demoShow()
writeInfoLine: "inicio"
demoWaitForInput()
writeInfoLine: "fin"
''')
    demo = recibe(s, 'Espera')
    editor = recibe(s, 'untitled script')
    assert info(s, 'inicio') == 'inicio'
    assert u.PostMessageW(editor, WM_CLOSE, 0, 0)
    espera(s, lambda: not u.IsWindow(editor), 'cerrar guion')
    s.pincha(demo, 0, .5, .5)
    aviso = espera(s, lambda: next((h for _, h in s.p.tapa() if clase(h) == '#32770'), None),
                   'aviso de guion cerrado')
    s.r['mensaje de guion cerrado'] = [x[2] for x in arbol(aviso) if x[1] == 'Static']
    assert any('no longer exists' in t for t in s.r['mensaje de guion cerrado'])
    envia(aviso, WM_CLOSE)
    s.r['sin reanudar'] = (s.info() or '').strip()
    assert s.r['sin reanudar'] == 'inicio'


def escena_demo_otro_guion(s):
    guion(s, '''demoWindowTitle: "Original"
demoShow()
writeInfoLine: "uno"
demoWaitForInput()
writeInfoLine: "continúa el primero"
''')
    demo = recibe(s, 'Original')
    primero = recibe(s, 'untitled script')
    guion(s, 'writeInfoLine: "dos"\n')
    segundo = next(h for t, h in s.p.tapa() if t == 'untitled script' and h != primero)
    assert u.PostMessageW(segundo, WM_CLOSE, 0, 0)
    espera(s, lambda: not u.IsWindow(segundo), 'cerrar el otro guion')
    s.pincha(demo, 0, .5, .5)
    s.r['sigue el guion original'] = info(s, 'continúa el primero')


def resultado(s, demo, antes):
    s.pincha(demo, 0, .5, .5)
    def aviso_o_fin():
        dialogo = next((h for _, h in s.p.tapa() if clase(h) == '#32770'), None)
        if dialogo:
            return dialogo
        return (s.info() or '').strip() != antes
    estado = espera(s, aviso_o_fin, 'respuesta de Demo')
    if estado is not True:
        s.r['mensaje'] = [x[2] for x in arbol(estado) if x[1] == 'Static' and x[2]]
        envia(estado, WM_CLOSE)
    s.p.calma(s.h)
    s.r['resultado'] = (s.info() or '').strip()


def escena_demo_sin_editor(s):
    guion(s, 'Create Sound as pure tone: "pausa", 1, 0, 0.6, 8000, 220, 0.2, 0.01, 0.01\n')
    s.elige(1)
    editor = s.editor()
    guion(s, '''editor Sound pausa
Select: 0.1, 0.3
demoWindowTitle: "Pausa sin editor"
demoShow()
writeInfoLine: "esperando"
demoWaitForInput()
fin = Get end of selection
writeInfoLine: "selección ", fin
''')
    demo = recibe(s, 'Pausa sin editor')
    assert info(s, 'esperando') == 'esperando'
    assert u.PostMessageW(editor, WM_CLOSE, 0, 0)
    espera(s, lambda: not u.IsWindow(editor), 'cerrar el editor dinámico')
    resultado(s, demo, 'esperando')
    assert s.r.get('mensaje') and s.r['resultado'] == 'esperando', s.r


def escena_demo_reemplazo(s):
    guion(s, '''demoWindowTitle: "Espera anterior"
demoShow()
writeInfoLine: "inicial"
demoWaitForInput()
writeInfoLine: "continuó el anterior"
''')
    demo = recibe(s, 'Espera anterior')
    editor = recibe(s, 'untitled script')
    campo = next(x[5] for x in arbol(editor) if 'edit' in x[1].lower())
    pon(campo, 'writeInfoLine: "sustituto"\r\n')
    s.orden(editor, 'Run')
    s.r['segundo'] = (s.info() or '').strip()
    assert s.r['segundo'] == 'sustituto', s.r
    resultado(s, demo, 'sustituto')
    assert s.r.get('mensaje') and s.r['resultado'] == 'sustituto', s.r


INTERACTIVAS = {'demo_sin_editor': escena_demo_sin_editor, 'demo_reemplazo': escena_demo_reemplazo,
                'demo_teclado': escena_demo_teclado, 'demo_cierre': escena_demo_cierre,
                'demo_sin_guion': escena_demo_sin_guion, 'demo_otro_guion': escena_demo_otro_guion}
ESCENAS.update(INTERACTIVAS)

if __name__ == '__main__':
    diferencias = 0
    for e in sys.argv[1:] or INTERACTIVAS:
        if e not in INTERACTIVAS:
            sys.exit(f'Escena desconocida: {e}')
        print('==', e, flush=True)
        diferencias += compara(corre(praat, 'praat', e), corre(rust, 'rust', e))
    sys.exit(int(diferencias != 0))
