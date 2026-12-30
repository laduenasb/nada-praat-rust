# SPDX-License-Identifier: GPL-3.0-or-later
"""Localiza diferencias de dibujo sin guardar capturas ni cambiar la cobertura."""
import csv
import hashlib
import sys
from pathlib import Path

import ayudas


def mide(programa, grupo):
    fotos = []
    captura = ayudas.captura

    def toma(area):
        foto = captura(area)
        fotos.append(foto)
        return foto

    ayudas.captura = toma
    try:
        resultados = list(ayudas.lote(programa, grupo))
        assert len(fotos) == len(grupo), resultados
        for (w, h, datos), resultado in zip(fotos, resultados, strict=True):
            assert resultado.startswith(f'{w}x{h} ') and len(datos) == w*h*3, resultado
        return fotos
    finally:
        ayudas.captura = captura


def diferencias(a, b):
    w, h, original = a
    assert (w, h) == b[:2]
    nuevo = b[2]
    cantidad, x0, y0, x1, y1 = 0, w, h, -1, -1
    for i in range(0, len(original), 3):
        if original[i:i+3] != nuevo[i:i+3]:
            y, x = divmod(i // 3, w)
            cantidad += 1
            x0, y0 = min(x0, x), min(y0, y)
            x1, y1 = max(x1, x), max(y1, y)
    return cantidad, (x0, y0, x1, y1) if cantidad else None


if __name__ == '__main__':
    with Path(__file__).with_name('ayudas.tsv').open(encoding='utf8') as f:
        casos = [(r['clases'], r['orden'], r['función']) for r in csv.DictReader(f, delimiter='\t')
                 if r['resultado'] == 'revisar']
    paso = 1 if '--aislar' in sys.argv else 10
    for i in range(0, len(casos), paso):
        grupo = casos[i:i+paso]
        originales = mide(ayudas.praat, grupo)
        nuevos = mide(ayudas.rust, grupo)
        for caso, a, b in zip(grupo, originales, nuevos, strict=True):
            huellas = [hashlib.sha256(foto[2]).hexdigest()[:10] for foto in (a, b)]
            print(*caso[:2], a[:2], *diferencias(a, b), *huellas)
