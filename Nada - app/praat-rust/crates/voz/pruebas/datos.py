"""external/espeak/espeak_praat_FileInMemorySet_add*.cpp (Praat 7.0.04).
Copyright 2005-2014 Jonathan Duddington, 2015-2023 Reese Dunn,
2012-2024 David Weenink, 2024,2026 Paul Boersma. GPL-3.0-or-later.
"""
import codecs, re, sys
from pathlib import Path
base = Path(__file__).resolve().parents[1]
src = base.parents[3] / 'Laboratorio/praat-fuente'
def convertir():
    indice = []
    for grupo in ('Dicts','Languages','Phon','Voices'):
        archivo = src / f'external/espeak/espeak_praat_FileInMemorySet_add{grupo}.cpp'
        partes = archivo.read_bytes().split(b'static unsigned char fim')
        assert len(partes)-1 == archivo.read_bytes().count(b'FileInMemory_createWithData')
        bloque = bytearray()
        for i, parte in enumerate(partes[1:],1):
            cab, resto = parte.split(b'=',1)
            assert cab.strip().startswith(f'{i}_data['.encode())
            literales, llamada = resto.split(b'autoFileInMemory',1)
            n, ident, ruta = re.search(rb'createWithData \((\d+), fim(\d+)_data, true, U"([^"]+)"\)',llamada).groups()
            assert int(ident)==i and cab.strip().endswith(f'[{int(n)+1}]'.encode())
            lineas = literales.strip().removesuffix(b';').strip().splitlines()
            assert all(l.startswith(b'"') and l.endswith(b'"') for l in lineas)
            datos = b''.join(codecs.escape_decode(re.sub(rb'\\\\|\\\?', lambda m: b'?' if m[0]==rb'\?' else m[0], l[1:-1]))[0] for l in lineas)
            ruta = ruta.decode()
            assert len(datos)==int(n), (ruta,len(datos),n)
            original = src/'generate/espeak'/ruta
            referencia = original.read_bytes()
            if ruta == './data/voices/!v/Mr serious':
                # Segunda decodificación de la única voz que difiere de generate.
                import ast
                segunda = b''.join(ast.literal_eval('b'+l.decode('ascii')) for l in lineas)
                assert segunda == datos and referencia[:776]+b'a'+referencia[777:] == datos
            else:
                assert referencia == datos, ruta
            indice.append(f'{ruta}\t{grupo}\t{len(bloque)}\t{n.decode()}\n')
            bloque.extend(datos+b'\0')
        print(grupo,i,len(bloque)-i)
        yield grupo+'.bin', bloque
    assert len(set(l.split('\t')[0] for l in indice))==len(indice)
    yield 'indice.tsv',''.join(sorted(indice)).encode()

if __name__=='__main__':
    for nombre, datos in convertir():
        destino = base/'datos'/nombre
        if sys.argv[1:]==['--generar']:
            destino.write_bytes(datos)
        if destino.read_bytes()!=datos:
            raise ValueError(nombre)

