# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara el título y el último fotograma de cuatro órdenes Play movie sin altavoz.

Desde crates/editores: python -B pruebas/peliculas_matriz.py
Usa escritorios ocultos y objetos sintéticos en memoria.
"""
import hashlib
from pathlib import Path
import time

from ventanas_editores import Sesion, WM_CLOSE, arbol, captura, clase, elige, envia, pon, praat, rust

SONIDO = (
    'Create Sound from formula: "prueba", 1, 0, 0.15, 8000, '
    '~ 0.4 * sin (2*pi*(180*x + 400*x*x)) + 0.15 * sin (2*pi*1100*x)'
)
CASOS = {
    'Matrix': 'Create simple Matrix: "prueba", 4, 5, ~ (6 - col) * row + sin (col + row)',
    'Spectrogram': SONIDO + '\nTo Spectrogram: 0.01, 4000, 0.02, 80, "Gaussian"',
    'Cochleagram': SONIDO + '\nTo Cochleagram: 0.02, 0.2, 0.03, 0.03',
    'Artword+Speaker': ('art = Create Artword: "prueba", 0.15\n'
                        'Set target: 0.12, 0.5, "Stylohyoid"\n'
                        'sp = Create Speaker: "modelo", "female", "2"\n'
                        'selectObject: art, sp\nassert numberOfSelected("Sound") = 0'),
}


def ultimo_fotograma(s, editor, campo, tipo, crea):
    titulo = tipo.replace('+', ' & ') + ' movie'
    fin = f'Fin de {titulo}'
    script = f'{crea}\nPlay movie\nwriteInfoLine: "{fin}"\n'
    pon(campo, script.replace('\n', '\r\n'))
    elige(s.p, editor, 'Run')

    limite = time.monotonic() + 6
    while time.monotonic() < limite:
        for nombre, h in s.p.tapa():
            if clase(h) == '#32770':
                aviso = ' '.join(x[2] for x in arbol(h) if x[1] == 'Static')
                raise AssertionError(f'{tipo}: {aviso or nombre}')
        if fin in (s.info() or ''):
            break
        assert s.p.vivo(), f'{tipo}: se cerró el programa'
        time.sleep(.05)
    else:
        raise AssertionError(f'{tipo}: no terminó el guion')

    h = s.p.ventana(titulo, espera=2)
    area, = (x[5] for x in arbol(h) if 'drawingarea' in x[1].lower())
    envia(area, 0x000F)  # WM_PAINT
    s.p.calma(h)
    ancho, alto, rgb = captura(area)
    negro = sum(rgb[i] == rgb[i + 1] == rgb[i + 2] == 0 for i in range(0, len(rgb), 3))
    blanco = sum(rgb[i] == rgb[i + 1] == rgb[i + 2] == 255 for i in range(0, len(rgb), 3))
    assert negro > 100 and blanco > ancho * alto // 2, f'{tipo}: dibujo vacío o captura inválida'
    envia(h, WM_CLOSE)
    s.p.calma(editor)
    return titulo, ancho, alto, negro, hashlib.sha256(rgb).hexdigest()


def recoge(programa):
    with programa(f'peliculas-matriz-{programa.__name__}') as p:
        s = Sesion(p, 'peliculas-matriz')
        antes = {h for _, h in p.tapa()}
        elige(p, s.h, 'Praat', 'New Praat script')
        editor = s.nueva(antes, 'guion')
        campo = next(x[5] for x in arbol(editor) if 'edit' in x[1].lower())
        return {tipo: ultimo_fotograma(s, editor, campo, tipo, crea) for tipo, crea in CASOS.items()}


if __name__ == '__main__':
    registro = Path(__file__).with_suffix('.tsv')
    filas = 'clases\torden\tprueba\tcomparaciones\n'
    registro.write_bytes(filas.encode())
    a, b = recoge(praat), recoge(rust)
    for tipo in CASOS:
        if a[tipo] == b[tipo]:
            titulo, ancho, alto, negro, _ = a[tipo]
            filas += f'{tipo}\tPlay movie\tpeliculas_matriz.py\t1\n'
            print(f'{titulo}: {ancho} × {alto}, {negro} píxeles negros, captura idéntica', flush=True)
        else:
            print(f'{tipo}: Praat {a[tipo]!r}, Rust {b[tipo]!r}', flush=True)
    registro.write_bytes(filas.encode())
    raise SystemExit(int(a != b))
