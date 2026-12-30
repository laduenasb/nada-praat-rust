# SPDX-License-Identifier: GPL-3.0-or-later
"""Cancelación en el monitor de Praat y Rust. Solo objetos sintéticos en memoria."""
from ventanas_editores import C, W, Sesion, arbol, elige, praat, rust, u

CASOS = {
    'GNE': '''Create Sound from formula: "prueba", 1, 0, 6, 10000, ~ 0.4*sin(2*pi*182*x)+0.1*sin(2*pi*777*x)
nocheck To Harmonicity (gne): 500, 4500, 1000, 50
assert numberOfSelected("Sound") = 1
assert numberOfSelected("Matrix") = 0
noprogress To Harmonicity (gne): 500, 800, 1000, 100
assert numberOfSelected("Matrix") = 1
''',
    'tracto': '''a = Create Artword: "aire", 2
Set target: 0.2, 0.7, "Lungs"
b = Create Speaker: "modelo", "female", "2"
selectObject: a, b
nocheck To Sound: 22050, 25, 0, 0, 0, 0, 0, 0, 0, 0, 0
assert numberOfSelected("Sound") = 0
a = Create Artword: "breve", 0.03
selectObject: a, b
noprogress To Sound: 22050, 25, 0, 0, 0, 0, 0, 0, 0, 0, 0
assert numberOfSelected("Sound") = 1
'''
}


def prueba(programa, nombre):
    with programa('monitor-' + programa.__name__) as p:
        s = Sesion(p, 'monitor')
        antes = {h for _, h in p.tapa()}
        elige(p, s.h, 'Praat', 'New Praat script')
        e = s.nueva(antes, 'guion')
        campo = next(x[5] for x in arbol(e) if 'edit' in x[1].lower())
        pon = C.WINFUNCTYPE(C.c_ssize_t, C.c_void_p, C.c_uint, C.c_void_p, C.c_wchar_p)(('SendMessageW', u))
        texto = CASOS[nombre] + 'writeInfoLine: "recuperado"\n'
        pon(campo, 12, None, texto.replace('\n', '\r\n'))
        elige(p, e, 'Run')
        d = p.ventana('Work in progress', 15)
        rect = W.RECT()
        assert u.GetWindowRect(d, C.byref(rect))
        altura = rect.bottom - rect.top
        assert altura > 450, altura
        assert u.PostMessageW(d, 0x100, 0x1b, 0)
        p.ventana('Praat Info', 30)
        p.calma(s.h)
        assert (s.info() or '').strip() == 'recuperado'
        assert all(h != d for _, h in p.tapa())
        print(programa.__name__, nombre, altura, 'Escape y reanudación correctos')
        return altura


if __name__ == '__main__':
    a, b = [prueba(programa, 'tracto') for programa in (praat, rust)]
    assert a == b, (a, b)
    # En esta máquina se cerró Praat.exe al interrumpir GNE. No repetir
    # esa ruta del original ni acreditarla como una comparación.
    prueba(rust, 'GNE')
