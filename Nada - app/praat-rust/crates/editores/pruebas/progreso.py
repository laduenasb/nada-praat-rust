# SPDX-License-Identifier: GPL-3.0-or-later
"""Interrumpe solo el diálogo de la prueba en el escritorio aislado."""
from ventanas_editores import C, Sesion, arbol, elige, praat, rust, u

SONDA = '''Debug multi-threading: 0, 1, 1, 0
Create Sound from formula: "sonda", 1, 0, 20, 8000, ~ 0.3*sin(2*pi*220*x)
nocheck To Pitch: 0.00025, 75, 600
assert numberOfSelected("Sound") = 1
assert numberOfSelected("Pitch") = 0
noprogress To Pitch: 0.01, 75, 600
assert numberOfSelected("Pitch") = 1
writeInfoLine: "recuperado"
'''


def prueba(programa, paralelo=False):
    with programa('progreso-' + programa.__name__) as p:
        s = Sesion(p, 'progreso')
        antes = {h for _, h in p.tapa()}
        elige(p, s.h, 'Praat', 'New Praat script')
        editor = s.nueva(antes, 'guion')
        campo = next(x[5] for x in arbol(editor) if 'edit' in x[1].lower())
        pon = C.WINFUNCTYPE(C.c_ssize_t, C.c_void_p, C.c_uint, C.c_void_p, C.c_wchar_p)(('SendMessageW', u))
        sonda = SONDA.replace('0, 1, 1, 0', '1, 3, 1, 0') if paralelo else SONDA
        pon(campo, 12, None, sonda.replace('\n', '\r\n'))
        elige(p, editor, 'Run')
        dialogo = p.ventana('Work in progress', 10)
        assert u.PostMessageW(dialogo, 0x100, 0x1b, 0)  # WM_KEYDOWN, VK_ESCAPE
        p.ventana('Praat Info', 15)
        p.calma(s.h)
        assert (s.info() or '').strip() == 'recuperado'
        assert all(h != dialogo for _, h in p.tapa())
        print(programa.__name__, 'paralelo' if paralelo else 'serie', 'Escape, cierre y segundo análisis correctos')


if __name__ == '__main__':
    for programa in (praat, rust):
        prueba(programa)
        prueba(programa, True)
