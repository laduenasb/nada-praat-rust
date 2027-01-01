# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara ejes y rótulos del monitor de Learn slow y prueba Escape."""

import time
from pathlib import Path

from monitor_gramaticas import inicia, termina
from ventanas_editores import Sesion, arbol, captura, compara, praat, rust


def guion():
    datos = (Path(__file__).resolve().parents[2] / 'ordenes/pruebas/datos').as_posix()
    return (
        f'red = Read from file: "{datos}/fn.txt"\n'
        'patrones = Create PatternList: "pf", 3, 4\n'
        'Formula: ~ (row + col) / 8\n'
        f'activaciones = Read from file: "{datos}/af.txt"\n'
        'selectObject: red, patrones, activaciones\n'
        'Learn slow: 50000, 1e-18, 0.000001, 0, "minimum-squared-error"\n'
        'writeInfoLine: "Aprendizaje interrumpido"\n'
    )


def recoge(programa):
    with programa(f'monitor-minimizador-{programa.__name__}') as p:
        sesion = Sesion(p, 'monitor de FFNet')
        inicia(sesion, guion())
        monitor = p.ventana('Work in progress', 15)
        limite = time.monotonic() + 15
        while time.monotonic() < limite:
            assert monitor in {h for _, h in p.tapa()}, 'El aprendizaje terminó antes de capturar'
            areas = [h for _, clase, _, _, _, h in arbol(monitor) if 'DrawingArea' in clase]
            if areas:
                ancho, alto, rgb = captura(areas[0])
                negro = lambda x, y: rgb[3 * (y * ancho + x):3 * (y * ancho + x) + 3] == b'\0\0\0'
                horizontales = [(y, [x for x in range(ancho) if negro(x, y)]) for y in range(alto)]
                horizontales = [(y, xs) for y, xs in horizontales if len(xs) > ancho // 2]
                if len(horizontales) >= 2:
                    y1, xs = horizontales[0]
                    y2, _ = horizontales[-1]
                    x1, x2 = xs[0], xs[-1]
                    if any(negro(x, y) for y in range(y1 + 2, y2 - 1) for x in range(x1 + 2, min(x1 + 12, x2))):
                        # La longitud de la curva avanza a ritmos distintos en los dos programas.
                        estatico = bytearray(rgb)
                        for y in range(y1 + 2, y2 - 1):
                            i, j = (3 * (y * ancho + x) for x in (x1 + 2, x2 - 1))
                            estatico[i:j] = b'\xff' * (j - i)
                        termina(sesion, monitor)
                        print(programa.__name__, 'curva y cancelación comprobadas', flush=True)
                        return ancho, alto, bytes(estatico)
            time.sleep(0.04)
        raise AssertionError('No apareció la curva de coste dentro del plazo')


if __name__ == '__main__':
    a, b = (recoge(programa) for programa in (praat, rust))
    raise SystemExit(int(bool(compara({'foto de ejes y rótulos': a}, {'foto de ejes y rótulos': b}))))
