# SPDX-License-Identifier: GPL-3.0-or-later
"""Carga objetos de texto efímeros. Ninguno de los dos programas guarda archivos."""
from pathlib import Path
from tempfile import TemporaryDirectory
from ventanas_editores import Sesion, guion, praat, rust

MODOS = {
    'UTF-8': 'utf8',
    'try UTF-8, then ISO Latin-1': 'latin1',
    'ISO Latin-1': 'latin1',
    'try UTF-8, then Windows Latin-1': 'cp1252',
    'Windows Latin-1': 'cp1252',
    'try UTF-8, then MacRoman': 'mac_roman',
    'MacRoman': 'mac_roman',
}


def casos(d):
    lineas = ['resultado$ = ""']
    esperado = ''
    datos = [b'\xc3\xa9', b'\x80\xe9', b'\xfe\xff']
    for i, valor in enumerate(datos):
        ruta = d / f'prueba{i}.Strings'
        if i == 2:
            cuerpo = 'File type = "ooTextFile"\nObject class = "Strings"\n\n1\n"Nāda"\n'
            ruta.write_bytes(valor + cuerpo.encode('utf-16-be'))
        else:
            ruta.write_bytes(b'File type = "ooTextFile"\nObject class = "Strings"\n\n1\n"' + valor + b'"\n')
        for modo, cod in MODOS.items():
            if i == 1 and cod == 'utf8':
                continue  # el rechazo del UTF-8 inválido se comprueba en objetos
            lineas += [f'Text reading settings: "{modo}"', f'Read from file: "{ruta}"',
                       'valor$ = Get string: 1', 'resultado$ = resultado$ + valor$ + "|"',
                       'Remove']
            if i == 2:
                esperado += 'Nāda|'
            elif i == 0 and modo.startswith('try '):
                esperado += 'é|'
            else:
                esperado += valor.decode(cod) + '|'
    return '\n'.join(lineas + ['writeInfoLine: resultado$', '']), esperado


if __name__ == '__main__':
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-lectura-') as carpeta:
        script, esperado = casos(Path(carpeta))
        for programa in (praat, rust):
            with programa('lectura-' + programa.__name__) as p:
                s = Sesion(p, 'lectura')
                guion(s, script)
                obtenido = (s.info() or '').rstrip('\r\n')
                assert obtenido == esperado, (obtenido, esperado, s.r.get('avisos'))
                print(programa.__name__, obtenido.count('|'), 'lecturas correctas')
