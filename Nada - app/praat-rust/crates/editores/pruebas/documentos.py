# SPDX-License-Identifier: GPL-3.0-or-later
"""Abre guiones y cuadernos efímeros. No ejecuta los textos ni guarda desde Praat."""
import csv
import ctypes as C
from ctypes import wintypes as W
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import time
from ventanas_editores import (PRUEBAS, Sesion, arbol, clase, compara, elige, pon,
                               praat, rust, texto, u)

u.GetDlgCtrlID.argtypes = [W.HWND]
u.GetParent.argtypes = [W.HWND]
u.GetParent.restype = W.HWND
CASOS = {
    'guion': ('Praat', 'New Praat script'),
    'cuaderno': ('Praat', 'New Praat notebook'),
    'abre_guion': ('Praat', 'Open Praat script...'),
    'abre_cuaderno': ('Praat', 'Open Praat notebook...'),
    'botones': ('Settings', 'Buttons...'),
}


def espera(funcion, motivo):
    inicio = time.monotonic()
    while time.monotonic() - inicio < 12:
        valor = funcion()
        if valor:
            return valor
        time.sleep(.1)
    raise AssertionError(motivo)


def abre_archivo(s, ruta, antes, *, guardar=False):
    # edt1 y cmb13 son los identificadores estándar del nombre de archivo.
    d = espera(lambda: next((h for _, h in s.p.tapa() if h not in antes
                               and clase(h) == '#32770'), None), 'falta el diálogo Abrir')
    def controles():
        if guardar:
            return [x[5] for x in arbol(d) if x[1] == 'Edit' and u.GetDlgCtrlID(x[5]) == 1001]
        return [x[5] for x in arbol(d) if x[1] == 'Edit' and
                (u.GetDlgCtrlID(x[5]) == 1152 or u.GetDlgCtrlID(u.GetParent(x[5])) == 1148)]
    campos = espera(controles, 'no se encontró el nombre de archivo')
    assert len(campos) == 1, len(campos)
    pon(campos[0], str(ruta))
    assert texto(campos[0]) == str(ruta)
    u.PostMessageW(d, 0x111, 1, 0)
    espera(lambda: not u.IsWindowVisible(d), 'no se cerró el diálogo Abrir')


def observa(s, caso, carpeta):
    menu, orden = CASOS[caso]
    antes = {h for _,h in s.p.tapa()}
    abre = caso.startswith('abre_')
    contenido = '# Prueba de lectura — á, ñ, ऊ' if abre else ''
    if abre:
        ruta = carpeta / ('estudio.praatnb' if 'cuaderno' in caso else 'estudio.praat')
        ruta.write_text(contenido, encoding='utf8')
    elige(s.p, s.h, menu, orden)
    if abre:
        abre_archivo(s, ruta, antes)
    e = s.nueva(antes, orden)
    assert clase(e) != '#32770', texto(e)
    s.p.calma(e)
    s.ventana(e, caso)
    assert s.r[caso + ': menús'] and s.r[caso + ': controles']
    if caso == 'botones':
        s.foto(e, caso)
        imagenes = [x for k,x in s.r.items() if k.startswith('foto ')]
        assert imagenes and all(min(rgb) != max(rgb) for _,_,rgb in imagenes)
        elige(s.p, s.h, menu, orden)
        s.p.calma(e)
        assert [h for _,h in s.p.tapa() if h not in antes] == [e]
        s.r['reutiliza ventana'] = True
    else:
        campos = [x for x in arbol(e) if 'edit' in x[1].lower()]
        assert len(campos) == 1 and campos[0][2] == contenido, [x[2] for x in campos]
        if abre:
            assert ruta.name in texto(e) and ruta.read_bytes() == contenido.encode('utf8'), texto(e)
        s.r['texto'] = campos[0][2]
    assert s.p.vivo()


def recoge(programa, caso, carpeta):
    r = {}
    try:
        with programa('documentos-' + programa.__name__) as p:
            s = Sesion(p, caso + '-' + programa.__name__)
            r = s.r
            observa(s, caso, carpeta)
    except (AssertionError, OSError, SystemExit, StopIteration, ValueError) as e:
        r['fallo'] = repr(e)
    return r


def main():
    filas = []
    casos = sys.argv[1:] or CASOS
    Path(PRUEBAS).mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=PRUEBAS, prefix='textos-') as carpeta:
        for caso in casos:
            print('==', caso, flush=True)
            a, b = (recoge(programa, caso, Path(carpeta)) for programa in (praat, rust))
            if not compara(a, b):
                menu, orden = CASOS[caso]
                filas.append((f'[Objects/{menu}]', orden.removesuffix('...'), caso, len(a)))
    if not sys.argv[1:]:
        with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
            w = csv.writer(f, delimiter='\t', lineterminator='\n')
            w.writerow(['clases', 'orden', 'escena', 'comparaciones'])
            w.writerows(filas)
    print(len(filas), 'de', len(casos), 'casos iguales')
    return int(len(filas) != len(casos))


if __name__ == '__main__':
    raise SystemExit(main())
