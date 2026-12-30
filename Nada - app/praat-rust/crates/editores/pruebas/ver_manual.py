# SPDX-License-Identifier: GPL-3.0-or-later
"""View sobre un objeto ManPages seleccionado, no la apertura directa de un .man."""
from pathlib import Path
from tempfile import TemporaryDirectory
import hashlib
import sys
from ventanas_editores import Sesion, arbol, captura, clase, envia, guion, menus, praat, rust, texto

COLECCION = '''File type = "ooTextFile"
Object class = "Collection"

1
"ManPages"
"prueba"
"Manual de prueba"
"Astra"
20261229
0
<normal>
"Contenido de la pagina."
'''


def observa(programa, ruta):
    with programa('manual-' + programa.__name__) as p:
        s = Sesion(p, 'manual')
        guion(s, f'Read from file: "{ruta}"\nassert numberOfSelected("ManPages") = 1\n')
        for _, h in p.tapa():
            if clase(h) == '#32770':
                raise AssertionError([x[2] for x in arbol(h) if x[1] == 'Static'])
        assert not s.r.get('avisos'), s.r
        h = s.editor('View')
        area = next(x[5] for x in arbol(h) if 'DrawingArea' in x[1])
        envia(area, 0xF)
        p.calma(h)
        w, alto, rgb = captura(area)
        assert len(set(rgb)) > 1 and rgb.count(b'\xff\xff\xff') < w * alto - 100
        huella = hashlib.sha256(rgb).hexdigest()
        print(programa.__name__, texto(h), w, alto, huella)
        return texto(h), [m[:3] for m in menus(h)], w, alto, huella


if __name__ == '__main__':
    registro = Path(__file__).with_suffix('.tsv')
    cabecera = 'clases\torden\tprueba\tcomparaciones\n'
    if '--referencia' not in sys.argv:
        registro.write_bytes(cabecera.encode())
    with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-manual-') as d:
        ruta = Path(d) / 'manual.Collection'
        ruta.write_text(COLECCION, encoding='ascii')
        a = observa(praat, ruta)
        if '--referencia' not in sys.argv:
            b = observa(rust, ruta)
            assert a == b, 'diferencia en título, menús o dibujo'
            registro.write_bytes((cabecera + 'ManPages\tView\tver_manual.py\t1\n').encode())
            print('ManPages View igual')
