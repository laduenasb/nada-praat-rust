# SPDX-License-Identifier: GPL-3.0-or-later
"""Coteja la lectura de SpellingChecker con Praat usando datos sintéticos."""
from pathlib import Path
from struct import pack
from tempfile import TemporaryDirectory

from formantpath_v0 import corre  # Usa el límite de memoria de hilos.py.
from hilos import PRAAT, RUST

PALABRAS = "zoo\ncaf\\e'\ncaf\\e'\n"


def escribe_fixtures(carpeta, version):
    nombre = 'SpellingChecker' if version == 0 else 'SpellingChecker 1'
    texto = carpeta / f'v{version}_texto.SpellingChecker'
    texto.write_text(
        f'File type = "ooTextFile"\nObject class = "{nombre}"\n\n'
        '""\n<false>\n""\n<false>\n<false>\n""\n<false>\n<false>\n<false>\n'
        f'""\n""\n""\n<exists>\n"{PALABRAS}"\n1\n"extra"\n',
        encoding='ascii',
    )
    # Cadenas vacías, banderas falsas y una WordList presente.
    opciones = b'\0' * (6 * 2 + 6) + b'\1'
    if version == 0:
        # Los prefijos compartidos por la segunda y tercera palabra miden 0 y 6.
        lista = pack('>i', len(PALABRAS)) + b"zoo\x80caf\\e'\x86"
    else:
        lista = pack('>I', len(PALABRAS)) + PALABRAS.encode('ascii')
    diccionario = pack('>iH', 1, 5) + b'extra'
    binario = carpeta / f'v{version}_binario.SpellingChecker'
    binario.write_bytes(
        b'ooBinaryFile' + bytes([len(nombre)]) + nombre.encode('ascii')
        + opciones + lista + diccionario
    )
    return texto, binario


def coteja(carpeta, version):
    esperado = ['1' if version == 0 else '0', '1', '0', '2',
                'café' if version == 0 else "caf\\e'", 'zoo']
    guion = carpeta / 'consulta.praat'
    for fixture in escribe_fixtures(carpeta, version):
        guion.write_text(f'''Read from file: "{fixture.name}"
a = Is word allowed: "café"
b = Is word allowed: "extra"
c = Is word allowed: "otra"
writeInfoLine: a
appendInfoLine: b
appendInfoLine: c
Extract WordList
To Strings
n = Get number of strings
appendInfoLine: n
for i to n
    palabra$ = Get string: i
    appendInfoLine: palabra$
endfor
''', encoding='utf-8-sig')
        for exe in (PRAAT, RUST):
            salida = corre(exe, guion)
            assert salida == esperado, (exe.name, fixture.name, esperado, salida)
        print(f'{fixture.name}: seis consultas coinciden en ambos programas')


def main():
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-spelling-checker-') as tmp:
        carpeta = Path(tmp)
        for version in (0, 1):
            coteja(carpeta, version)


if __name__ == '__main__':
    main()
