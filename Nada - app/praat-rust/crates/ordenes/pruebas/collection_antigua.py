# SPDX-License-Identifier: GPL-3.0-or-later
"""Coteja los nombres leídos de colecciones antiguas de texto y binarias."""
from pathlib import Path
from struct import pack
from tempfile import TemporaryDirectory

from formantpath_v0 import corre
from hilos import PRAAT, RUST


def main():
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-collection-antigua-') as tmp:
        carpeta = Path(tmp)
        texto = carpeta / 'texto.Collection'
        texto.write_text(
            'CollectionTextFile\n1\nObject 1:classStrings name té Strings name\n'
            '1\n"contenido"\n',
            encoding='utf-8-sig',
        )
        binario = carpeta / 'binario.Collection'
        contenido = b'contenido'
        binario.write_bytes(
            b'CollectionBinaryFile' + pack('>i', 1) + 'Strings té東京 '.encode('utf-8')
            + pack('>iH', 1, len(contenido)) + contenido
        )

        guion = carpeta / 'consulta.praat'
        for archivo, nombre in [(texto, 'té_Strings_name'), (binario, 'té東京')]:
            guion.write_text(f'''Read from file: "{archivo.name}"
writeInfoLine: numberOfSelected ("Strings")
appendInfoLine: selected$ ("Strings")
valor$ = Get string: 1
appendInfoLine: valor$
''', encoding='ascii')
            esperado = ['1', nombre, 'contenido']
            for exe in (PRAAT, RUST):
                salida = corre(exe, guion)
                assert salida == esperado, (exe.name, archivo.name, esperado, salida)
            print(f'{archivo.name}: nombre y contenido coinciden en ambos programas')


if __name__ == '__main__':
    main()
