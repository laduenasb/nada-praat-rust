# SPDX-License-Identifier: GPL-3.0-or-later
"""Regresión de texto y celdas en EPS. No actualiza el recuento de órdenes."""
from comparar_eps import compara

MATRIZ = 'Create simple Matrix: "m", 3, 3, ~ row + col\n'
CASOS = {
    'izquierda': 'Text left: "yes", "Nada"',
    'derecha': 'Text right: "no", "Estudio"',
    'angulo': 'Text special: 0.5, "centre", 0.5, "half", "Helvetica", 12, "37", "Prueba"',
    'courier': 'Text special: 0.5, "right", 0.5, "bottom", "Courier", 14, "0", "fi fl"',
    'palatino': 'Text special: 0.5, "left", 0.5, "top", "Palatino", 11, "0", "Texto"',
    'caja': 'Rectangle text (wrap & truncate): 0, 0.19, "centre", 0, 0.4, "half", "Prueba de texto en caja con salto de linea"',
    'caja_ipa': r'Rectangle text (wrap & truncate): 0, 0.16, "left", 0, 0.4, "top", "a\sr\l~\sw a\sr\l~\sw a\sr\l~\sw"',
    'ajuste': 'Rectangle text (maximal fit): 0, 1, "centre", 0.1, 0.5, 0, 1, "half", 0.18, 0.25, "Prueba"',
    'imagen': MATRIZ + 'Paint image: 0, 0, 0, 0, 0, 6',
    'celdas': MATRIZ + 'Paint cells: 0, 0, 0, 0, 0, 6',
    'corte39': 'Create simple Matrix: "c", 3, 13, ~ row * col\nPaint cells: 0, 0, 0, 0, 3, 24',
    'vertical': 'Create simple Matrix: "v", 2, 1500, ~ row + col\nPaint image: 0, 0, 0, 0, 0, 1502',
    'horizontal': 'Create simple Matrix: "h", 1100, 2, ~ row + col\nPaint image: 0, 0, 0, 0, 0, 1102',
    'recorte': 'Blue\n' + MATRIZ + 'Paint image: 1, 3, 1, 3, 3, 5\nDraw inner box',
}

if __name__ == '__main__':
    raise SystemExit(compara(CASOS))
