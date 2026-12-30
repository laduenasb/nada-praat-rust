# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara CPP en dos modos, la preferencia CJK y la pista de PitchTier."""
import csv
import math
from pathlib import Path
import sys
import wave
from tempfile import TemporaryDirectory
from ventanas_editores import Sesion, arbol, compara, elige, guion, praat, pulsa, rust

CASOS = {
    'cpp': ('[Objects/Settings]', 'CPP compatibility settings'),
    'cjk': ('[Objects/Settings]', 'CJK font style settings'),
    'pista': ('PitchTier', '& Manipulation: Replace?'),
    'concatenar': ('LongSound', 'Concatenate?'),
}


def cpp(s):
    # Un pico aislado y una ventana de 2,5 muestras distinguen las dos medias.
    guion(s, '''Create Sound as pure tone: "prueba", 1, 0, 0.128, 8000, 220, 0.2, 0.01, 0.01
To Spectrum: "yes"
origen = To PowerCepstrum
Formula: "if col = 7 then 10 else 1 fi"
resultado$ = ""
for i from 1 to 3
    if i = 2
        CPP compatibility settings: "6.0.48"
    else
        CPP compatibility settings: "current"
    endif
    selectObject: origen
    Smooth: 0.0003125, 1
    a = Get value in bin: 6
    b = Get value in bin: 7
    resultado$ = resultado$ + " " + string$(a) + " " + string$(b)
endfor
writeInfoLine: "CPP", resultado$
''')
    salida = (s.info() or '').strip()
    assert salida.startswith('CPP '), (salida, [x[2] for _, h in s.p.tapa() for x in arbol(h) if x[1] == 'Static'])
    nums = list(map(float, salida.split()[1:]))
    assert len(nums) == 6 and all(map(math.isfinite, nums)), salida
    assert nums[:2] != nums[2:4] and nums[:2] == nums[4:], nums
    s.r['valores CPP'] = nums


def cjk(s):
    for estilo in ('Japanese', 'Chinese'):
        guion(s, f'CJK font style settings: "{estilo}"\n')
        antes = {h for _, h in s.p.tapa()}
        elige(s.p, s.h, 'Settings', 'CJK font style settings...')
        d = s.nueva(antes, 'CJK')
        s.ventana(d, estilo)
        etiquetas = [x[2] for x in arbol(d)]
        assert estilo in etiquetas, etiquetas
        pulsa(s.p, d, 'Cancel')
        s.p.calma(s.h)


def pista(s):
    guion(s, '''Create PitchTier: "prueba", 0, 1
texto$ = do$("& Manipulation: Replace?")
writeInfoLine: "PISTA ", texto$
''')
    t = (s.info() or '').strip()
    assert t.startswith('PISTA ') and 'Replace pitch' in t, t
    s.r['texto de la pista'] = t


def concatenar(s, archivo):
    guion(s, f'''Open long sound file: "{archivo.as_posix()}"
texto$ = do$("Concatenate?")
writeInfoLine: "UNA ", texto$
''')
    uno = (s.info() or '').strip()
    assert uno.startswith('UNA To concatenate LongSound') and 'Save as WAV file...' in uno, uno
    s.r['uno'] = uno
    guion(s, f'''primero = selected()
Open long sound file: "{archivo.as_posix()}"
plusObject: primero
texto$ = do$("Concatenate?")
writeInfoLine: numberOfSelected(), " ", texto$
''')
    dos = (s.info() or '').strip()
    assert dos == '2 ' + uno[4:], dos
    s.r['dos'] = dos


def observa(programa, caso, archivo=None):
    r = {}
    try:
        with programa('compatibilidad-' + programa.__name__) as p:
            s = Sesion(p, caso)
            r = s.r
            if caso == 'concatenar':
                concatenar(s, archivo)
            else:
                {'cpp': cpp, 'cjk': cjk, 'pista': pista}[caso](s)
            assert s.p.vivo()
    except (AssertionError, OSError, SystemExit, StopIteration, ValueError) as e:
        r['fallo'] = repr(e)
    return r


def main():
    filas = []
    casos = sys.argv[1:] or CASOS
    for caso in casos:
        print('==', caso, flush=True)
        if caso == 'concatenar':
            with TemporaryDirectory(dir='D:/Nada-pruebas', prefix='nada-concat-') as d:
                archivo = Path(d, 'silencio.wav')
                with wave.open(str(archivo), 'wb') as f:
                    f.setparams((1, 2, 8000, 0, 'NONE', ''))
                    f.writeframes(bytes(16000))
                a, b = observa(praat, caso, archivo), observa(rust, caso, archivo)
        else:
            a, b = observa(praat, caso), observa(rust, caso)
        if not compara(a, b):
            filas.append((*CASOS[caso], caso, len(a)))
    if not sys.argv[1:]:
        with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
            w = csv.writer(f, delimiter='\t', lineterminator='\n')
            w.writerow(['clases', 'orden', 'escena', 'comparaciones'])
            w.writerows(filas)
    print(len(filas), 'de', len(casos), 'casos iguales')
    return int(len(filas) != len(casos))


if __name__ == '__main__':
    raise SystemExit(main())
