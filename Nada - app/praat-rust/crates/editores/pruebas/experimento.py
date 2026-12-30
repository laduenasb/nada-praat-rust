# SPDX-License-Identifier: GPL-3.0-or-later
"""RunnerMFC sin salida de sonido. Sólo se pulsa el cartel de inicio."""
import csv
import wave
from pathlib import Path
from tempfile import TemporaryDirectory

from ventanas_editores import PRUEBAS, Sesion, compara, guion, praat, rust

# Sólo las respuestas tendrían sonido. No pulsarlas. Dos ensayos, sin aleatoriedad.
DATOS = '''File type = "ooTextFile"
Object class = "ExperimentMFC 7"

<no>
<no> "" "" "" "" 0 0 0
2
"uno" "Primera pregunta"
"dos" "Segunda pregunta"
1
0
<CyclicNonRandom>
"Inicio"
"Pregunta"
"Pausa"
"Fin"
0
0 0 0 0 "" ""
0.8 0.95 0.45 0.55 "OK" ""
0 0 0 0 "" ""
<yes> "" ".wav" "" "" 0 0 0
2
0.15 0.35 0.4 0.6 "A" 14 "" "a"
0.45 0.65 0.4 0.6 "B" 14 "" "b"
0
'''


def recoge(programa, ruta):
    r = {}
    try:
        with programa('mfc-' + programa.__name__) as p:
            s = Sesion(p, 'mfc-' + programa.__name__)
            r = s.r
            guion(s, f'Read from file: "{ruta.as_posix()}"\n')
            e = s.editor('Run')
            s.ventana(e, 'MFC')
            s.foto(e, 'inicio')
            s.pincha(e, 0, 0.08, 0.08)
            s.foto(e, 'pregunta')
            a, b = r['foto inicio 0'], r['foto pregunta 0']
            assert a[:2] == b[:2] and a[2] != b[2], 'no avanzó'
            for w, h, rgb in (a, b):
                assert w * h * 3 == len(rgb) and min(rgb) != max(rgb)
            assert p.vivo() and not r.get('avisos')
    except (AssertionError, OSError, SystemExit, StopIteration, KeyError, ValueError) as ex:
        r['fallo'] = repr(ex)
    return r


if __name__ == '__main__':
    Path(PRUEBAS).mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=PRUEBAS, prefix='mfc-') as d:
        ruta = Path(d, 'ejemplo.txt')
        ruta.write_text(DATOS, encoding='ascii')
        for nombre in ['a.wav', 'b.wav']:
            with wave.open(str(Path(d, nombre)), 'wb') as f:
                f.setparams((1, 2, 8000, 0, 'NONE', ''))
                f.writeframes(bytes(1600))
        a, b = recoge(praat, ruta), recoge(rust, ruta)
    diferencias = compara(a, b)
    with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['clases', 'orden', 'prueba', 'comparaciones'])
        if not diferencias:
            w.writerow(['ExperimentMFC', 'Run', 'experimento.py', len(a)])
    raise SystemExit(int(diferencias != 0))
