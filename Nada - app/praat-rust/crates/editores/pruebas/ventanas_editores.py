# SPDX-License-Identifier: GPL-3.0-or-later
"""Abre los editores en Praat.exe y en el praat.exe de este crate, en un escritorio oculto (../../ventanas/pruebas/ventanas.py), y compara menús, controles,
lo que miden en la ventana Info y los píxeles. Uso: python ventanas_editores.py [escenas] ; las capturas quedan en D:/Nada-pruebas/lead-ventanas."""
import os, re, sys
os.environ.setdefault('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-editores')
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), *['..'] * 2, 'ventanas', 'pruebas'))
from ventanas import *
from comparar import selecciona, limpia
from comparar_dibujo import pon, rellena, difiere, marca
FIJAS = ('Praat Objects', 'Praat Picture', 'Praat Info', '')
# Los rótulos de los submenús llevan sangría.
rotulo = lambda t: t.split('\t')[0].strip()
class Sesion:
    """Un programa abierto. `r` guarda lo visto, por su nombre."""
    def __init__(s, p, nombre):
        s.p, s.nombre, s.r = p, nombre, {}; s.h = p.ventana('Praat Objects'); p.ventana('Praat Picture'); time.sleep(1); p.calma(s.h)
    def nueva(s, antes, camino):
        t = time.time()
        while time.time() - t < 20:
            q = [x for a, x in s.p.tapa() if x not in antes and a not in FIJAS and not a.startswith('UAC') and clase(x) != '#32768']
            if q: time.sleep(.1); s.p.calma(q[0]); return q[0]
            time.sleep(.03)
        raise SystemExit(f'{s.nombre}: {camino} no abre nada')
    def orden(s, v, *camino, c=None, desde=None, acaba=True):
        """Elige una orden del menú de `v`; con `c`, rellena el formulario y pulsa OK. Lo que sale, si no es formulario, queda en `avisos`."""
        antes = {x for _, x in s.p.tapa()}
        if desde: elige_boton(s.p, v, desde, camino[-1])
        else: elige(s.p, v, *camino)
        if c is not None:
            d = s.nueva(antes, camino); c = dict(c)
            for k in c.pop('marca', []): marca(s.p, d, k)
            rellena(s.p, d, c); pulsa(s.p, d, 'OK')
        if acaba:
            s.p.calma(v); time.sleep(.15); s.p.calma(v)
            for a, x in s.p.tapa():
                if x not in antes and a not in FIJAS and clase(x) == '#32770': s.r.setdefault('avisos', []).append((camino, a, [y[2] for y in arbol(x)])); envia(x, WM_CLOSE)
    def objeto(s, *camino, **k): s.orden(s.h, *camino, **k)
    def elige(s, *n): selecciona(s.p, s.h, list(n))
    def editor(s, boton='View && Edit'):
        """Pulsa un botón de la ventana de objetos y espera el editor."""
        antes = {x for _, x in s.p.tapa()}; b = [x[2] for x in arbol(s.h) if x[1] == 'Button' and x[2].replace('&&', '&') == boton.replace('&&', '&')]
        assert b, f'no hay botón {boton}'
        pulsa(s.p, s.h, b[0]); e = s.nueva(antes, boton); s.p.calma(e); return e
    def info(s):
        for a, x in s.p.tapa():
            if a == 'Praat Info': return next(y[2] for y in arbol(x) if y[1].startswith(('Edit', 'Rich')))
        return None
    def mide(s, v, *camino, **k): s.orden(v, *camino, **k); s.r['info: ' + ' > '.join(camino)] = re.sub(r'Date: .*', 'Date:', s.info() or '')
    def foto(s, v, nombre):
        s.p.calma(v)
        for i, x in enumerate([x for x in arbol(v) if x[3][2] > 60 and x[1] not in ('Edit', 'Static', 'Button', 'ScrollBar', 'ListBox', 'Internet Explorer_Server') and not [y for y in arbol(x[5])]]):
            envia(x[5], 0xF); s.p.calma(v); k = f'foto {nombre} {i}'; s.r[k] = captura(x[5]); png(f'{PRUEBAS}/{s.nombre}-{k.replace(" ", "-")}.png', s.r[k])
    def ventana(s, v, nombre): s.r[nombre + ': título'], s.r[nombre + ': sitio'], s.r[nombre + ': menús'], s.r[nombre + ': controles'] = texto(v), sitio(v)[2:], [x[:3] for x in menus(v)], limpia(arbol(v))
    def pincha(s, v, i, x, y, x2=None, mensajes=(0x201, 0x200, 0x202)):
        """Un clic, o un arrastre hasta x2, en la zona de dibujo i, en fracciones de su tamaño."""
        z = [x for x in arbol(v) if x[3][2] > 60 and 'DrawingArea' in x[1]]; assert z, [x[1:4] for x in arbol(v)]; z = z[i]; a, b = z[3][2:]
        q = lambda x: int(x * a) | int(y * b) << 16
        for m, f in zip(mensajes, (x, x2 or x, x2 or x)): u.PostMessageW(z[5], m, 0 if m == 0x202 else 1, q(f))
        s.p.calma(v)
def escena_sonido(s):
    s.objeto('New', 'Create Sound as tone complex...', c={'End time': '0.6'}); s.elige(1)
    e = s.editor(); s.ventana(e, 'SoundEditor'); s.foto(e, 'sonido')
    for m in ('Show spectrogram', 'Show pitch', 'Show intensity', 'Show formants', 'Show pulses'):
        q = [x for x in menus(e) if rotulo(x[1]) == m]
        if q and q[0][2] != 'marcado': s.orden(e, m)
    s.foto(e, 'análisis')
    s.orden(e, 'Select...', c={'Start of selection': '0.2137', 'End of selection': '0.3711'}); s.foto(e, 'selección')
    for m in ('Pitch listing', 'Get pitch', 'Get minimum pitch', 'Get maximum pitch', 'Get intensity', 'Get minimum intensity', 'Get maximum intensity', 'Formant listing', 'Get first formant', 'Get first bandwidth', 'Get second formant', 'Voice report', 'Spectrogram info', 'Get start of selection', 'Get end of selection', 'Get length of selection'):
        if [x for x in menus(e) if rotulo(x[1]) == m]: s.mide(e, m)
        else: s.r['falta ' + m] = True
    s.orden(e, 'Zoom to selection'); s.foto(e, 'ampliada'); s.orden(e, 'Zoom out'); s.orden(e, 'Show all')
    s.orden(e, 'Move cursor to...', c={'Position': '0.31'}); s.mide(e, 'Get pitch'); s.mide(e, 'Get frequency at frequency cursor') if [x for x in menus(e) if rotulo(x[1]) == 'Get frequency at frequency cursor'] else None
    s.foto(e, 'cursor'); s.pincha(e, 0, .3, .3, .55); s.foto(e, 'arrastre'); s.ventana(e, 'SoundEditor al final')
def escena_medidas(s):
    # Los casos de comparar.py, pero contra el editor de Praat y no contra sus órdenes de guion.
    for a, T, t, x, y in ((1, 60, .25, .12, .38), (.125, 101, .137, .05, .43), (2, 30, .33, .25, .45)):
        s.objeto('New', 'Create Sound from formula...', c={'End time': '0.5', 'Sampling frequency': '12000', 'Formula': f'{a} * ((col mod {T}) / {T} - 0.5)'}); e = s.editor()
        def m(q, k): s.orden(e, q); s.r[f'medida {a} {T} {k} {q}'] = s.info()
        s.orden(e, 'Move cursor to...', c={'Position': str(t)}); m('Get pitch', 'en t'); m('Get intensity', 'en t')
        s.orden(e, 'Select...', c={'Start of selection': str(x), 'End of selection': str(y)})
        for q in ('Get pitch', 'Get minimum pitch', 'Get maximum pitch', 'Pitch listing'): m(q, 'en la selección')
        s.orden(e, 'Close', acaba=False); time.sleep(.3)
def escena_texto(s):
    s.objeto('New', 'Create Sound as tone complex...', c={'End time': '0.6'}); s.elige(1); s.objeto('To TextGrid...', desde='Annotate', c={'All tier names': 'palabra puntos', 'Which of these are point tiers?': 'puntos'}); s.elige(1, 2)
    e = s.editor(); s.ventana(e, 'TextGridEditor'); s.foto(e, 'texto')
    s.orden(e, 'Move cursor to...', c={'Position': '0.2'}); s.orden(e, 'Add on tier 1'); s.orden(e, 'Move cursor to...', c={'Position': '0.4'}); s.orden(e, 'Add on tier 1'); s.orden(e, 'Add on tier 2'); s.foto(e, 'límites')
    s.orden(e, 'Select previous tier'); s.orden(e, 'Select next interval'); s.foto(e, 'otro'); s.mide(e, 'Get starting point of interval') if [x for x in menus(e) if rotulo(x[1]) == 'Get starting point of interval'] else None
    s.orden(e, 'Undo', acaba=True) if [x for x in menus(e) if rotulo(x[1]) == 'Undo'] else None; s.foto(e, 'deshecho'); s.ventana(e, 'TextGridEditor al final')
def tono(s): s.objeto('New', 'Create Sound as tone complex...', c={'End time': '0.6'}); s.elige(1)
def abre(s, nombre, *ordenes, boton='View && Edit', cierra=True):
    """Abre el editor de lo seleccionado, lo retrata, da esas órdenes y lo vuelve a retratar. Una orden: su título, o el título y los campos."""
    try: e = s.editor(boton)
    except AssertionError as x: s.r[nombre] = f'no abre: {x}'; return
    s.ventana(e, nombre); s.foto(e, nombre)
    for o in ordenes:
        o, c = o if isinstance(o, tuple) else (o, None)
        if not [x for x in menus(e) if rotulo(x[1]) == o]: s.r[f'{nombre}: falta {o}'] = [x[1] for x in menus(e)]; continue
        if o.startswith('Get '): s.mide(e, o)
        else: s.orden(e, o, c=c)
        s.foto(e, f'{nombre}, {o}')
    if cierra: s.orden(e, 'Close', acaba=False); time.sleep(.3)
    return e
SELECCION = ('Select...', {'Start of selection': '0.2137', 'End of selection': '0.3711'})
def escena_analisis(s):
    tono(s); s.objeto('To Pitch (filtered autocorrelation)...', desde='Analyse periodicity', c={}); abre(s, 'PitchEditor', SELECCION, 'Octave up', 'Unvoice', 'Undo Unvoice', 'Path finder...')
    s.elige(1); s.objeto('To PointProcess (periodic, cc)...', desde='Analyse periodicity', c={}); abre(s, 'PointEditor', SELECCION, 'Remove point(s)', 'Add point at cursor')
    s.elige(1); s.objeto('To Spectrum...', desde='Analyse spectrum', c={}); abre(s, 'SpectrumEditor', ('Set dynamic range...', {'Dynamic range': '80.0'}))
    s.elige(1); s.objeto('To Spectrogram...', desde='Analyse spectrum', c={}); abre(s, 'SpectrogramEditor', boton='View')
    s.elige(1); s.objeto('To Formant (burg)...', desde='Analyse spectrum', c={}); guion(s, 'Down to FormantGrid'); abre(s, 'FormantGridEditor', SELECCION, 'Show bandwidths')
def escena_puntos(s):
    for clase, v in (('PitchTier', '120'), ('IntensityTier', '60'), ('DurationTier', '1.5'), ('AmplitudeTier', '0.5'), ('RealTier', '3')):
        s.objeto('New', f'Create {clase}...', c={'End time': '1.0'})
        for t, x in ((.2, v), (.7, str(float(v) * 1.2))): s.objeto('Add point...', desde='Modify', c={'Time (s)': str(t), VALOR[clase]: x})
        abre(s, clase + 'Editor', ('Move cursor to...', {'Position': '0.45'}), 'Add point at cursor', SELECCION, 'Select nearest point' )
def escena_gramatica(s):
    guion(s, 'Create NoCoda grammar\n'); e = abre(s, 'OTGrammarEditor', 'Evaluate (zero noise)', ('Learn one...', {'Input string': 'pat', 'Output string': 'pa', 'Evaluation noise': '0.0', 'Rel. plasticity spreading': '0.0'}), ('Reset all rankings...', {'Ranking': '90'}), boton='View & Edit', cierra=False)
    s.pincha(e, 0, .117, .055); s.foto(e, 'restricción elegida'); s.orden(e, 'Edit constraint...', c={'Ranking value': '77'}); s.foto(e, 'restricción cambiada'); s.orden(e, 'Remove constraint'); s.foto(e, 'restricción quitada')
def carga_multinivel(s):
    lee(s, 'OTMulti 2', '<OptimalityTheory>', 0, 3, '"Parse"', 100, 100, 1, '"No\\s{Coda}"', 95, 95, 1, '"*Struc"', 90, 90, .5, 4, *(x for c, *m in (('/pat/ [pat]', 0, 1, 3), ('/pat/ [pa]', 1, 0, 2), ('/ta/ [ta]', 0, 0, 2), ('/ta/ [a]', 1, 0, 1)) for x in (f'"{c}"', *m)))
def escena_multinivel(s):
    carga_multinivel(s)
    e = abre(s, 'OTMultiEditor', 'Evaluate (tiny noise)', boton='View & Edit', cierra=False)
    s.pincha(e, 0, .117, .055); s.foto(e, 'multi elegida'); s.orden(e, 'Edit ranking...', c={'Ranking value': '120', 'Disharmony': '120'}); s.foto(e, 'multi cambiada')
    for h, v in zip([x[5] for x in arbol(e) if x[1] == 'Edit'], ('/pat/', '[pa]')): pon(h, v)
    pulsa(s.p, e, 'Partial forms:'); s.foto(e, 'multi formas'); s.orden(e, 'Learn one...', c={'Plasticity': '3', 'Rel. plasticity spreading': '0.0'}); s.foto(e, 'multi aprende')
    s.orden(e, 'Remove constraint'); s.foto(e, 'multi quitada'); s.orden(e, 'Reset all rankings...', c={'Ranking': '50'}); s.foto(e, 'multi de cero')
def lee(s, clase, *valores):
    """Un objeto escrito a mano en un archivo de texto corto."""
    r = f'D:/Nada-pruebas/lead-ventanas/amano.{clase.split()[0]}'; open(r, 'w', newline='\n', encoding='utf8').write(f'File type = "ooTextFile"\nObject class = "{clase}"\n\n' + '\n'.join(map(str, valores)) + '\n')
    guion(s, 'Read from file: "' + r.replace('/', '\\') + '"\n')
def escena_rejas(s):
    q = lambda *x: [f'"{y}"' for y in x]
    lee(s, 'CubeGrid', 0, 10, *q('rojo', 'verde', 'azul'), 1, 0, 10, 3, 0, 3, .9, .2, .1, 3, 6, .1, .8, .3, 6, 10, .2, .3, .7)
    e = abre(s, 'CubeGridEditor', ('Select...', {'Start of selection': '2', 'End of selection': '5'}), boton='View & Edit', cierra=False); s.mide(e, 'Info on selection'); s.orden(e, 'Close', acaba=False)
    lee(s, 'NoulliGrid', 0, 10, 5, *q('happy', 'sad', 'angry', 'scared', 'neutral'), 1, 0, 10, 5, *(x for i in range(5) for x in (2 * i, 2 * i + 2, 5, *(.8 if j == i else .05 for j in range(5)))))
    e = abre(s, 'NoulliGridEditor', boton='View & Edit', cierra=False)
    for i, c in enumerate(('contenta', 'triste', 'enfadada', 'asustada', 'neutra')): s.orden(e, 'Select...', c={'Start of selection': str(2 * i + .5), 'End of selection': str(2 * i + 1.5)}); s.foto(e, 'cara ' + c)
    s.orden(e, 'Select...', c={'Start of selection': '0', 'End of selection': '10'}); s.foto(e, 'sin ganadora')
    s.mide(e, 'Info on selection')
def klatt(s, desde, *partes):
    """Las ventanas de las partes de un KlattGrid: cada una, vacía y con un punto."""
    s.objeto('New', 'Create KlattGrid...', c={}); s.elige(1)
    for p in partes:
        c = {'Formant number': '1' if 'nasal' in p or 'tracheal' in p else '2'} if p.endswith('...') else None
        antes = {x for _, x in s.p.tapa()}; s.objeto(p, desde=desde, c=c, acaba=False)
        e = s.nueva(antes, p); s.p.calma(e); s.ventana(e, p); s.foto(e, p)
        t = next((x for x in menus(e) if rotulo(x[1]) == 'Add point at cursor'), None)
        if t: s.orden(e, 'Add point at cursor'); s.foto(e, p + ' con punto')
        s.orden(e, 'Close', acaba=False); time.sleep(.2)
def escena_klatt1(s): klatt(s, 'Edit phonation', *(f'Edit {x} tier' for x in ('pitch', 'voicing amplitude', 'flutter', 'power1', 'power2', 'open phase')))
def escena_klatt2(s): klatt(s, 'Edit phonation', *(f'Edit {x} tier' for x in ('collision phase', 'double pulsing', 'spectral tilt', 'aspiration amplitude', 'breathiness amplitude')))
def escena_klatt3(s): klatt(s, 'Edit filters', 'Edit oral formant grid', 'Edit nasal antiformant grid', 'Edit oral formant amplitude tier...', 'Edit delta formant grid', 'Edit tracheal formant grid')
def escena_klatt4(s): klatt(s, 'Edit filters', 'Edit nasal formant amplitude tier...', 'Edit frication formant grid', 'Edit frication formant amplitude tier...', 'Edit frication bypass tier')
def escena_klatt5(s):
    klatt(s, 'Edit filters', 'Edit nasal formant grid', 'Edit tracheal antiformant grid',
          'Edit tracheal formant amplitude tier...', 'Edit frication amplitude tier')
def carga_eeg(s):
    import math
    n = 1000; onda = lambda c: [f'{2e-5 * math.sin(i * .05 * (c + 1)) * math.sin(i * .003):.9g}' for i in range(n)]
    lee(s, 'EEG', 0, 5, 3, '"Fp1"', '"Cz"', '"O2"', '<exists>', 0, 5, n, .005, .0025, 1, 3, 3, 1, 1, *onda(0), *onda(1), *onda(2),
        '<exists>', 0, 5, '<exists>', 1, '"IntervalTier"', '"marcas"', 0, 5, 2, 0, 2, '"uno"', 2, 5, '"dos"')
def escena_eeg(s):
    carga_eeg(s)
    e = abre(s, 'EEGWindow', ('Select...', {'Start of selection': '1.2', 'End of selection': '2.4'}), ('Zoom...', {'From': '1', 'To': '3'}), 'Show spectrogram', boton='View & Edit', cierra=False)
    s.orden(e, 'Extract selected EEG (preserve times)', acaba=False); time.sleep(.5); s.r['lista'] = [x[2] for x in arbol(s.h) if 'EEG' in x[2]]
def escena_alinea(s):
    """«Align interval» con una frase sintetizada por espeak: compara la ventana y el TextGrid que queda."""
    guion(s, 'v = Create SpeechSynthesizer: "English (Great Britain)", "Female1"\na = To Sound: "hello my good friend", "no"\nt = To TextGrid: "frase", ""\nSet interval text: 1, 1, "hello my good friend"\nplusObject: a\n')
    e = abre(s, 'TextGrid con Sound', cierra=False); s.orden(e, 'Align interval'); time.sleep(3); s.p.calma(e); s.foto(e, 'alineado')
    s.r['ventanas'] = sorted(a for a, _ in s.p.tapa() if a)
    guion(s, 'select all\nselectObject: selected ("TextGrid")\nList: "no", 6, "yes", "no"\n'); s.r['intervalos'] = s.info()
def carga_erp(s):
    import math
    n = 200; onda = lambda c: [f'{1e-5 * math.sin(i * .05 + c * .7) * math.cos(c * .4):.9g}' for i in range(n)]
    lee(s, 'ERP', -.1, .9, n, .005, -.0975, 1, 32, 32, 1, 1, *(x for c in range(32) for x in onda(c)), *(f'"{x}"' for x in 'Fp1 AF3 F7 F3 FC1 FC5 T7 C3 CP1 CP5 P7 P3 Pz PO3 O1 Oz O2 PO4 P4 P8 CP6 CP2 C4 T8 FC6 FC2 F4 F8 AF4 Fp2 Fz Cz'.split()))
def escena_erp(s):
    carga_erp(s)
    abre(s, 'ERPWindow', ('Move cursor to...', {'Position': '0.3'}), ('Select...', {'Start of selection': '0.1', 'End of selection': '0.25'}), ('Zoom...', {'From': '0', 'To': '0.5'}), boton='View & Edit', cierra=False)
def sin_fecha(x): return re.sub(r'(?m)^Date: .*$', 'Date:', x)
def sendero(s, elegidos):
    """Una vocal sintética y su FormantPath, con un TextGrid."""
    guion(s, 'g = Create FormantGrid: "schwa", 0, 0.6, 6, 520, 1050, 60, 50\nt = Create Sound as tone complex: "voz", 0, 0.6, 16000, "cosine", 130, 0, 0, 0\nplusObject: g\nv = Filter\nr = To TextGrid: "nota", ""\nInsert boundary: 1, 0.3\nSet interval text: 1, 1, "a"\nselectObject: v\np = To FormantPath (burg): 0.005, 5, 5500, 0.025, 50, 0.05, 4\nselectObject: ' + elegidos + '\n')
def escena_sendero1(s):
    sendero(s, 'p, v')
    e = abre(s, 'FormantPathEditor', ('Move cursor to...', {'Position': '0.3'}), SELECCION, 'Select candidate with lowest stress', 'Undo', 'Redo', ('Candidate modelling settings...', {'Coefficients by track': '4 4 3'}),
        ('Advanced candidate drawing settings...', {'Hor. grid lines every (Hz)': '500'}), 'Find path...', boton='View && Edit', cierra=False)
    s.pincha(e, 0, .9, .3); s.foto(e, 'candidato pinchado'); s.orden(e, 'Get ceiling of candidate'); s.r['techo'] = s.info(); s.orden(e, 'Stress of fits listing'); s.r['tensiones'] = s.info()
    s.orden(e, 'Formant listing'); s.r['formantes'] = s.info(); s.orden(e, 'Editor info'); s.r['informe'] = sin_fecha(s.info())
def escena_sendero2(s):
    sendero(s, 'p, v, r')
    e = abre(s, 'FormantPath con todo', ('Zoom...', {'From': '0.1', 'To': '0.5'}), ('Formant display settings...', {'Dot size (mm)': '2', 'Dots in F2, F4': 'blue'}), 'Show formants', 'Show formants', 'Show pitch', 'Show pulses',
        ('Formant analysis settings...', {'Middle formant ceiling (Hz)': '5000', 'Number of steps up / down': '2'}), cierra=False)
    s.orden(e, 'Editor info'); s.r['informe'] = sin_fecha(s.info()); s.orden(e, 'Extract resynthesis', acaba=False); time.sleep(1)
    guion(s, 'select all\ns# = selected# ("Sound")\nselectObject: s# [size (s#)]\nInfo\n'); s.r['resíntesis'] = sin_fecha(s.info())
def escena_sendero3(s):
    sendero(s, 'p'); abre(s, 'FormantPath solo', SELECCION, 'Select candidate with lowest stress', boton='View & Edit alone')
    guion(s, 'select all\np = selected ("FormantPath")\nr = selected ("TextGrid")\nselectObject: p, r\n'); abre(s, 'FormantPath con TextGrid', SELECCION)
def escena_vocales1(s):
    e = suelta(s, 'vocales', 'New', 'Create Sound from VowelEditor...')
    for o, c in (('New trajectory...', {'Start F1 (Hz)': '800', 'Duration (s)': '0.3'}), ('Extend trajectory...', {'To F1 (Hz)': '400', 'Colour': 'blue'}), ('Trajectory colour...', {'Time range (s)': ('0.1', '0.25'), 'Colour': 'red'}),
        ('Shift trajectory...', {'F1 (semitones)': '1'}), ('Reverse trajectory', None), ('Modify trajectory duration...', {'New duration (s)': '0.5'}), ('Trajectory time marks every...', {'Distance (s)': '0.03'}), ('Vowel marks from fixed set...', {'Font size (points)': '18', 'Colour': 'green'}),
        ('F1 && F2 range...', {'F1 range (Hz)': ('200', '1500'), 'F2 range (Hz)': ('400', '3500')}), ('Set f0...', {'Start f0 (Hz)': '120', 'Slope (oct/s)': '0.5'}), ('Settings...', {'F1 sharpness': '8'})): s.orden(e, o, c=c); s.foto(e, 'vocales, ' + o.strip('.'))
    s.r['rótulos'] = [x[1:3] for x in arbol(e)]; s.orden(e, 'Trajectory info'); s.r['trayectoria'] = s.info()
    for o in ('Publish Sound', 'Extract KlattGrid', 'Extract FormantGrid', 'Extract PitchTier', 'Extract Trajectory as Table'): s.orden(e, o, acaba=False); time.sleep(.4)
    s.r['objetos'] = [x[2] for x in arbol(s.h) if re.match(r'\d+\. ', x[2] or '')]
    guion(s, 'select all\nt = selected ("Table")\ns = selected ("Sound")\nf = selected ("FormantGrid")\nselectObject: s\na$ = Info\nselectObject: f\nb$ = Info\nselectObject: t\nc$ = List: "yes"\nwriteInfoLine: a$, b$, c$\n'); s.r['contenido'] = sin_fecha(s.info())
def escena_vocales2(s):
    e = suelta(s, 'vocales', 'New', 'Create Sound from VowelEditor...'); s.orden(e, 'Set f0...', c={'Start f0 (Hz)': '110'})
    s.r['árbol'] = [x[1:4] for x in arbol(e)]
    s.pincha(e, 0, .5, .4); time.sleep(.6); s.foto(e, 'clic'); s.pincha(e, 0, .7, .6, mensajes=(0x201, 0x202)); time.sleep(.6); s.foto(e, 'otro clic')
    for b in ('Reverse', 'Play', 'Publish'): pulsa(s.p, e, b); time.sleep(.6); s.foto(e, 'botón ' + b)
    s.r['rótulos'] = [x[1:3] for x in arbol(e)]; guion(s, 'select all\nInfo\n'); s.r['publicado'] = sin_fecha(s.info())
def inspecciona(s, *clases, hondo=3, abiertos=3):
    """Inspect sobre cada objeto de la lista, y los botones Open de cada ventana que sale."""
    def mira(v, camino, n):
        s.p.calma(v); s.r[camino] = [texto(v)] + [x[1:4] for x in arbol(v)]
        for i in range(min(abiertos, sum(x[1] == 'Button' and x[2] == 'Open' for x in arbol(v))) if n else 0):
            antes = {x for _, x in s.p.tapa()}; pulsa(s.p, v, 'Open', i); h = s.nueva(antes, (camino, i)); mira(h, f'{camino}/{i}', n - 1); envia(h, WM_CLOSE)
    lista = [x[2] for x in arbol(s.h) if re.match(r'\d+\. ', x[2] or '')]
    for i, c in enumerate(clases): s.elige(i + 1); e = s.editor('Inspect'); mira(e, c, hondo); s.orden(e, 'Close', acaba=False)
def escena_inspector1(s):
    guion(s, 'a = Create Sound as pure tone: "tono", 2, 0, 0.3, 8000, 220, 0.2, 0.01, 0.01\nTo Pitch: 0, 75, 600\nselectObject: a\nTo Formant (burg): 0, 3, 3500, 0.025, 50\nselectObject: a\nTo TextGrid: "uno dos", "dos"\nInsert boundary: 1, 0.1\nSet interval text: 1, 1, "hola"\nInsert point: 2, 0.2, "ñu"\nselectObject: a\nTo PointProcess (periodic, cc): 75, 600\n')
    inspecciona(s, 'Sound', 'Pitch', 'Formant', 'TextGrid', 'PointProcess')
def escena_inspector2(s):
    guion(s, 'Create Table with column names: "tabla", 3, "a b"\nSet string value: 1, "a", "x"\nCreate Strings as tokens: "uno dos tres", " "\nCreate NoCoda grammar\nCreate Artword: "hola", 1.0\nSet target: 0.2, 0.7, "Lungs"\nCreate KlattGrid: "k", 0, 1, 2, 1, 1, 1, 1, 1, 1\n')
    inspecciona(s, 'Table', 'Strings', 'OTGrammar', 'Artword', 'KlattGrid', abiertos=2)
def escena_inspector3(s):
    guion(s, 'a = Create Sound as pure tone: "tono", 1, 0, 0.3, 8000, 220, 0.2, 0.01, 0.01\nb = Create NoCoda grammar\nCreate simple Matrix: "m", 3, 5, "row + col / 10"\n')
    def cambia(e, cambios, nombre):
        s.p.calma(e); c = [y for y in arbol(e) if y[1] == 'Edit']; s.r['antes: ' + nombre] = [x[1:4] for x in arbol(e)]
        assert len(c) > max(cambios), (s.r['antes: ' + nombre], s.r.get('avisos'))
        for i, x in cambios.items(): pon(c[i][5], x)
        pulsa(s.p, e, 'Change'); s.p.calma(e); s.r[nombre] = [x[1:4] for x in arbol(e)]
    def baja(v, nombre):
        for x in [x for x in arbol(v) if x[1] == 'ScrollBar']: u.PostMessageW(u.GetParent(x[5]), 0x115, 3, x[5]); s.p.calma(v); s.r[nombre] = [x[1:4] for x in arbol(v)]
    s.elige(3); e = s.editor('Inspect'); cambia(e, {0: '2', 3: '0.7'}, 'matriz cambiada'); baja(e, 'matriz bajada'); antes = {x for _, x in s.p.tapa()}; pulsa(s.p, e, 'Open'); h = s.nueva(antes, 'z'); cambia(h, {0: '99', 6: '-1.5'}, 'celdas cambiadas'); s.mide(e, 'Editor info')
    baja(h, 'celdas bajadas')
    guion(s, 'selectObject: "Matrix m"\na$ = Info\nwriteInfoLine: a$, object ["Matrix m", 1, 1]\n'); s.r['Info de la matriz'] = sin_fecha(s.info())
    guion(s, 'selectObject: "Matrix m"\nFormula: "self * 2"\n'); s.r['tras Formula'] = [a for a, _ in s.p.tapa()], [x[1:4] for x in arbol(e)]
    s.elige(2); e = s.editor('Inspect'); cambia(e, {0: '<LinearOT>', 1: '0.25'}, 'gramática cambiada'); s.foto(e, 'inspector')
def escena_techo(s):
    r = 'D:/Nada-pruebas/lead-ventanas/techo.OptimalCeilingTier'   # Praat se cierra al calcularlo con «To OptimalCeilingTier...»: se lee uno escrito a mano
    open(r, 'w', newline='\n').write('File type = "ooTextFile"\nObject class = "OptimalCeilingTier"\n\n0\n1\n2\n0.2\n5000\n0.7\n5600\n')
    guion(s, 'Read from file: "D:\\Nada-pruebas\\lead-ventanas\\techo.OptimalCeilingTier"\n')
    abre(s, 'OptimalCeilingTierEditor', ('Move cursor to...', {'Position': '0.45'}), 'Add point at cursor', SELECCION, 'Select nearest point', boton='View & Edit')
VALOR = {'PitchTier': 'Pitch (Hz)', 'IntensityTier': 'Intensity (dB)', 'DurationTier': 'Relative duration', 'AmplitudeTier': 'Sound pressure (Pa)', 'RealTier': 'Y value'}
def escena_manipulacion(s): tono(s); s.objeto('To Manipulation...', desde='Manipulate', c={}); abre(s, 'ManipulationEditor', SELECCION, ('Move cursor to...', {'Position': '0.3'}), 'Add pitch point at cursor', 'Add duration point at cursor', 'Remove duration point(s)')
def escena_listas(s):
    s.objeto('New', 'Create Strings from tokens...', c={'Text': 'uno dos tres'}); e = abre(s, 'StringsEditor', cierra=False)
    s.r['botones'] = [x[:3] for x in limpia(arbol(e))]
def suelta(s, nombre, *camino, c=None):
    """Una orden que abre una ventana que no es editor de ningún objeto."""
    antes = {x for _, x in s.p.tapa()}; elige(s.p, s.h, *camino); e = s.nueva(antes, camino); s.p.calma(e); s.ventana(e, nombre); s.foto(e, nombre); return e
def escena_articulacion(s):
    guion(s, 'Create Artword: "hola", 1.0\nSet target: 0.2, 0.7, "Lungs"\nSet target: 0.6, -0.4, "Lungs"\n'); e = abre(s, 'ArtwordEditor', cierra=False)
    s.pincha(e, 0, .4, .3); s.r['tras pinchar'] = [x[:3] for x in limpia(arbol(e))]
    pulsa(s.p, e, 'Add target'); s.foto(e, 'añadido'); s.r['lista'] = [x[:3] for x in limpia(arbol(e))]
def escena_tabla(s):
    n = '\n'.join(f'Set string value: {i}, "a%b", "x{i * i}_{i % 7}"\nSet numeric value: {i}, "número", {i} / 8' for i in range(1, 31) if i != 4)
    guion(s, f'Create Table with column names: "tabla", 30, {{ "a%b", "número", "vacía", "d" }}\n{n}\nSet string value: 3, "d", "una celda ^bastante #larga"\n')
    e = abre(s, 'TableEditor', boton='View & Edit', cierra=False); s.mide(e, 'Editor info')
    antes = {x for _, x in s.p.tapa()}; elige(s.p, e, 'Preferences...'); d = s.nueva(antes, 'Preferences...'); s.r['formulario'] = [x[:3] for x in limpia(arbol(d))]
    elige_boton(s.p, d, 'are shown as typed', 'mean italic/bold/sub/super'); pulsa(s.p, d, 'OK'); time.sleep(.3); s.foto(e, 'con estilos')
    s.pincha(e, 0, .2, .3); s.foto(e, 'celda'); s.pincha(e, 0, .9, .9); s.foto(e, 'fuera')
    for x in [x for x in arbol(e) if x[1] == 'ScrollBar']: v = x[3][3] > x[3][2]; u.PostMessageW(u.GetParent(x[5]), 0x115 if v else 0x114, 3 if v else 1, x[5]); s.p.calma(e); s.foto(e, 'barra ' + 'hv'[v])
def textos_lista(h):
    # LB_GETCOUNT, LB_GETTEXTLEN y LB_GETTEXT en listas sintéticas de prueba.
    n = envia(h, 0x18B)
    assert 0 <= n <= 1000, n
    lineas = []
    for i in range(n):
        largo = envia(h, 0x18A, i)
        assert 0 < largo < 1024, largo
        texto = C.create_unicode_buffer(1025)
        leidos = envia(h, 0x189, i, C.addressof(texto))
        assert leidos == len(texto.value), leidos
        lineas.append(texto.value)
    return lineas


def escena_historial_categorias(s):
    """Llena el historial, retrocede hasta el límite y sustituye una rama."""
    guion(s, 'Create Strings from tokens: "palabras", "inicial base", " "\nTo Categories\n')
    e = s.editor()
    lista = next(x[5] for x in arbol(e) if x[1] == 'ListBox')
    campo = next(x[5] for x in arbol(e) if x[1] == 'Edit')

    def estado(nombre):
        s.p.calma(e)
        botones = [x[2] for x in arbol(e) if x[1] == 'Button' and x[2].startswith(('Undo', 'Redo'))]
        s.r[nombre] = (textos_lista(lista), filas(lista), botones)
        return botones

    for i in range(1, 24):
        pon(campo, f'fila {i}')
        pulsa(s.p, e, 'Insert at end')
        estado(f'inserción {i}')
        assert envia(lista, 0x18B) == i + 2
    for i in range(1, 21):
        pulsa(s.p, e, 'Undo "Insert"')
        botones = estado(f'deshacer {i}')
        assert envia(lista, 0x18B) == 25 - i
    assert 'Undo "Insert"' not in botones, botones
    for i in range(1, 4):
        pulsa(s.p, e, 'Redo "Insert"')
        estado(f'rehacer {i}')
        assert envia(lista, 0x18B) == 5 + i
    pon(campo, 'alternativa')
    pulsa(s.p, e, 'Insert at end')
    botones = estado('rama nueva')
    assert 'Redo "Insert"' not in botones and envia(lista, 0x18B) == 9, botones
    assert textos_lista(lista)[-1].endswith('alternativa')

def escena_categorias(s):
    guion(s, 'Create Strings from tokens: "palabras", "uno dos tres cuatro cinco seis", " "\nTo Categories\n'); e = abre(s, 'CategoriesEditor', boton='View & Edit', cierra=False)
    from comparar_dibujo import pon
    lista = next(x[5] for x in arbol(e) if x[1] == 'ListBox'); alto = envia(lista, 0x1A1, 0, 0); m = [0]
    def ve(n): s.p.calma(e); m[0] += 1; k = f'{m[0]:02} {n}'; s.r[k] = [x[:3] + x[4:5] for x in arbol(e)], filas(lista); s.r['foto ' + k] = captura(lista)
    def fila(*v):
        z = 5 | int((v[0] - .5) * alto) << 16; u.PostMessageW(lista, 0x201, 1, z); u.PostMessageW(lista, 0x202, 0, z); s.p.calma(e)
        for i in v[1:]: envia(lista, 0x185, 1, i - 1); envia(u.GetParent(lista), WM_COMMAND, u.GetDlgCtrlID(lista) & 0xFFFF | 1 << 16, lista)   # añadir filas, y su aviso
        ve(f'filas {v}')
    def da(b): pulsa(s.p, e, b); ve(b)
    def pon_texto(t): pon(next(x[5] for x in arbol(e) if x[1] == 'Edit'), t)
    pon_texto('nueva'); fila(3); da('Insert'); da('Insert at end'); fila(5); da('Replace'); da('Move selection up'); da('Move selection up'); da('Move selection down')
    fila(3, 5); da('Replace'); da('Remove'); da('Undo "Remove"'); da('Undo "Replace"'); fila(4, 5, 6); da('Move selection up'); da('Move selection down'); da('Move selection down')
    for x in ('Move down', 'Move down', 'Move up'): da(f'Undo "{x}"')
    da('Redo "Move up"'); da('Undo "Move up"'); da('Undo "Move down"'); da('Undo "Move up"'); da('Undo "Move up"'); da('Undo "Replace"'); da('Undo "Insert"'); da('Undo "Insert"')
    fila(1, 2, 3, 4, 5, 6); da('Remove'); da('Undo "Remove"')
def filas(h):
    """Las filas de una lista: elegidas y primera a la vista."""
    return [i for i in range(envia(h, 0x18B, 0, 0)) if envia(h, 0x187, i, 0) > 0], envia(h, 0x18E, 0, 0)
def haz_corpus(clase='Corpus'):
    """Un Corpus escrito a mano, con dos sonidos, un archivo que no es un sonido y otro que falta."""
    import math, struct
    r = 'D:/Nada-pruebas/lead-ventanas/corpus'; os.makedirs(r + '/comp-a/nl', exist_ok=True)
    for i in (1, 2):
        d = struct.pack(f'<{4000 * i}h', *(int(9000 * math.sin(j * .15 * i)) for j in range(4000 * i)))
        open(f'{r}/comp-a/nl/fn00000{i}.wav', 'wb').write(b'RIFF' + struct.pack('<I', 36 + len(d)) + b'WAVEfmt ' + struct.pack('<IHHIIHH', 16, 1, 1, 8000, 16000, 2, 16) + b'data' + struct.pack('<I', len(d)) + d)
    rejilla = lambda t: ['0', t, '<exists>', '1', '"IntervalTier"', '"N01"', '0', t, '2', '0', '0.2', '"hola"', '0.2', t, '"dos"']
    open(r + '/comp-a/nl/fn000003.wav', 'w').write('\n'.join(['File type = "ooTextFile"', 'Object class = "TextGrid"', ''] + rejilla('1')) + '\n')
    tabla = lambda n, *v: ['<exists>', str(len(n))] + [f'"{x}"' for x in n] + [str(len(v))] + [y for x in v for y in [str(len(n))] + [f'"{z}"' for z in x]]
    t = ['File type = "ooTextFile"', f'Object class = "{clase}"', '', '"' + r.replace('/', '\\') + '"', '""'] + tabla(('component', 'region', 'recording'), *(('comp-a', 'nl', f'fn00000{i}.wav') for i in (1, 2, 3, 4))) + ['4'] + rejilla('0.5') + rejilla('1') * 3 + tabla(('ID', 'sex'), ('N01', 'm'), ('N02', 'f'))
    open(r + '/prueba.' + clase, 'w').write('\n'.join(t) + '\n'); return (r + '/prueba.' + clase).replace('/', '\\')
def escena_corpus(s, clase='Corpus'):
    guion(s, f'Read from file: "{haz_corpus(clase)}"\n'); e = abre(s, 'CorpusEditor', boton='View & Edit', cierra=False)
    s.pincha(e, 0, .1, .112); s.foto(e, 'primera columna'); antes = {x for _, x in s.p.tapa()}
    def abre_grabacion(n):
        s.pincha(e, 0, .43, .112 + .044 * (n - 1)); g = s.nueva(antes, f'grabación {n}'); s.foto(e, f'fila {n}'); return g
    def da(g, q): s.orden(g, next(rotulo(x[1]) for x in menus(g) if x[1].startswith(q)))
    for vez in ('', ' otra vez'):
        g = abre_grabacion(2); s.ventana(g, 'grabación' + vez); s.foto(g, 'grabación' + vez)
        if vez: break
        s.orden(g, 'Move cursor to...', c={'Position': '0.6'}); s.orden(g, 'Add on tier 1'); s.foto(g, 'límite'); da(g, 'Undo'); s.foto(g, 'deshecho'); da(g, 'Redo'); s.foto(g, 'rehecho'); s.orden(g, 'Close', acaba=False); time.sleep(.5)
    s.orden(g, 'Close', acaba=False); time.sleep(.5)
    for n in (3, 4): g = abre_grabacion(n); s.r[f'aviso {n}'] = texto(g), [x[1:3] for x in arbol(g)]; envia(g, WM_CLOSE); time.sleep(.3)
    abre(s, 'hablantes', boton='View & Edit speakers')
def escena_manual(s):
    e = suelta(s, 'manual', 'Help', 'Praat Intro'); s.pincha(e, 0, .1, .5)
    for b in ('1 >', '< 1', '>', '<', 'Home'): pulsa(s.p, e, b); time.sleep(.6); s.foto(e, 'manual ' + b.replace('<', 'atrás').replace('>', 'adelante')); s.r['título ' + b] = texto(e)
    for t in ('18', '10'): s.orden(e, t); s.foto(e, 'letra ' + t)
def escena_busqueda(s):
    for nombre, orden in [('consulta', 'Search Praat manual: "pitch"'),
                          ('página', 'Go to manual page: "Manual"')]:
        guion(s, orden + '\n')
        h = next((h for t, h in s.p.tapa() if t == 'Praat Manual'), None)
        assert h, (orden, s.r.get('avisos'), s.p.tapa())
        s.foto(h, nombre)
        assert f'foto {nombre} 0' in s.r
        envia(h, WM_CLOSE)
    assert s.r['foto consulta 0'] != s.r['foto página 0']

def escena_duplicar(s):
    guion(s, '''a = Create TextGrid: 0, 1, "a", ""
b = Create TextGrid: 0, 1, "b c", "c"
selectObject: a, b
Duplicate tier: 2, 1, "copia"
selectObject: b
nombre$ = Get tier name: 1
esIntervalo = Is interval tier: 1
original = Is interval tier: 3
writeInfoLine: nombre$, "|", esIntervalo, "|", original
''')
    s.r['índice recortado entre objetos'] = s.info()
    assert (s.info() or '').strip() == 'copia|1|0', (s.info(), s.r.get('avisos'))

def escena_ventanas(s):
    suelta(s, 'grabadora', 'New', 'Record mono Sound...'); suelta(s, 'cuaderno', 'Praat', 'New Praat notebook'); suelta(s, 'guion', 'Praat', 'New Praat script'); suelta(s, 'botones', 'Settings', 'Buttons...')
def guion(s, texto, propietario=None):
    """Corre un guion en la ventana de guiones."""
    antes = {x for _, x in s.p.tapa()}
    if propietario is None:
        elige(s.p, s.h, 'Praat', 'New Praat script')
    else:
        elige(s.p, propietario, 'New editor script')
    e = s.nueva(antes, 'guion')
    pon = C.WINFUNCTYPE(C.c_ssize_t, C.c_void_p, C.c_uint, C.c_void_p, C.c_wchar_p)(('SendMessageW', C.WinDLL('user32')))
    pon(next(x[5] for x in arbol(e) if 'edit' in x[1].lower()), 12, None, texto.replace('\n', '\r\n'))
    s.orden(e, 'Run'); time.sleep(1); s.p.calma(s.h)
def escena_entorno(s):
    """Dos editores vivos, un entorno dinámico y vuelta a la lista de objetos."""
    guion(s, '''Create Sound as pure tone: "uno", 1, 0, 0.6, 8000, 220, 0.2, 0.01, 0.01
Create Sound as pure tone: "dos", 1, 0, 0.7, 8000, 330, 0.2, 0.01, 0.01
''')
    editores = []
    for i in (1, 2):
        s.elige(i)
        editores.append(s.editor())
    guion(s, '''editor Sound uno
Select: 0.1, 0.3
inicio = Get start of selection
endeditor
id = selected("Sound")
editor: id
Select: 0.4, 0.5
fin = Get end of selection
endeditor
ok = editor("1. Sound uno")
otro = Get end of selection
endeditor
duracion = Get total duration
writeInfoLine: "entornos ", inicio, "|", fin, "|", otro, "|", duracion, "|", ok
''')
    s.r['nombre, identificador, título y objetos'] = s.info()
    assert (s.info() or '').strip() == 'entornos 0.1|0.5|0.3|0.7|1', (s.info(), s.r.get('avisos'))
    guion(s, '''editor: "Sound dos"
inicio = Get start of selection
endeditor
writeInfoLine: "selección conservada ", inicio
''')
    s.r['segundo guion'] = s.info()
    assert (s.info() or '').strip() == 'selección conservada 0.4', (s.info(), s.r.get('avisos'))
    guion(s, '''a = Get start of selection
editor Sound dos
b = Get start of selection
editor
c = Get start of selection
endeditor
d = Get total duration
ok = editor()
fin = Get end of selection
writeInfoLine: "origen ", a, "|", b, "|", c, "|", d, "|", fin
''', editores[0])
    s.r['regreso al editor de origen'] = s.info()
    assert (s.info() or '').strip() == 'origen 0.1|0.4|0.1|0.7|0.3', (s.info(), s.r.get('avisos'))

def escena_entorno_pausa(s):
    """La espera en Demo debe conservar el editor dinámico y la selección."""
    guion(s, 'Create Sound as pure tone: "pausa", 1, 0, 0.6, 8000, 220, 0.2, 0.01, 0.01\n')
    s.elige(1)
    s.editor()
    guion(s, '''editor Sound pausa
Select: 0.1, 0.3
inicio = do("Get start of selection")
fin$ = do$("Get end of selection")
demoWindowTitle: "Espera del editor"
demoShow()
writeInfoLine: "antes ", inicio, "|", fin$
demoWaitForInput()
fin = Get end of selection
endeditor
total = Get total duration
writeInfoLine: "después ", fin, "|", total
''')
    s.r['do y do$'] = s.info()
    assert 'antes 0.1|0.3' in (s.info() or ''), (s.info(), s.r.get('avisos'))
    v = next((x for a, x in s.p.tapa() if a == 'Espera del editor'), None)
    assert v, s.p.tapa()
    s.pincha(v, 0, .5, .5)
    time.sleep(.5)
    s.r['regreso tras Demo'] = s.info()
    assert (s.info() or '').strip() == 'después 0.3|0.6', (s.info(), s.r.get('avisos'))

def escena_aviso_generado(s):
    guion(s, 'Create simple Matrix: "m", 3, 5, "row + col / 10"\n')
    s.elige(1)
    ventana = s.editor('Inspect')
    for x in arbol(ventana):
        if x[1] == 'ScrollBar':
            u.PostMessageW(u.GetParent(x[5]), 0x115, 3, x[5])
            s.p.calma(ventana)
    def abre_celdas():
        antes = {x for _, x in s.p.tapa()}
        pulsa(s.p, ventana, 'Open')
        return s.nueva(antes, 'celdas')
    hija = abre_celdas()
    guion(s, '''nocheck Set value: 4, 1, 80
writeInfoLine: "tras error ", object ["Matrix m", 1, 1]
''')
    s.r['tras error'] = s.info()
    assert (s.info() or '').strip() == 'tras error 1.1', s.info()
    assert hija in {x for _, x in s.p.tapa()}, 'se cerró sin modificar los datos'
    guion(s, '''Set value: 1, 1, 72
writeInfoLine: "tras cambio ", object ["Matrix m", 1, 1]
''')
    s.r['tras cambio'] = s.info()
    assert (s.info() or '').strip() == 'tras cambio 72', s.info()
    assert hija not in {x for _, x in s.p.tapa()}, 'quedó abierta la subventana antigua'
    nueva = abre_celdas()
    s.r['celdas actualizadas'] = [x[1:4] for x in arbol(nueva)]
    assert any(x[1] == 'Edit' and x[2] == '72' for x in arbol(nueva))

def escena_aviso_pareja(s):
    """Scale times debe refrescar sólo el primer objeto de la pareja."""
    guion(s, '''Create TextGrid: 0, 1, "marcas", ""
Create Sound from formula: "base", 1, 2, 4, 8000, "0"
''')
    s.elige(1)
    rejilla = s.editor('Inspect')
    antes = {x for _, x in s.p.tapa()}
    pulsa(s.p, rejilla, 'Open')
    niveles = s.nueva(antes, 'niveles')
    s.elige(2)
    sonido = s.editor('Inspect')
    for x in arbol(sonido):
        if x[1] == 'ScrollBar':
            u.PostMessageW(u.GetParent(x[5]), 0x115, 3, x[5])
            s.p.calma(sonido)
    antes = {x for _, x in s.p.tapa()}
    pulsa(s.p, sonido, 'Open')
    muestras = s.nueva(antes, 'muestras')
    guion(s, '''selectObject: 1, 2
Scale times
selectObject: 1
a = Get start time
b = Get end time
writeInfoLine: a, "|", b
''')
    s.r['límites'] = s.info()
    assert (s.info() or '').strip() == '2|4', (s.info(), s.r.get('avisos'))
    vivas = {x for _, x in s.p.tapa()}
    assert niveles not in vivas, 'sigue abierto el subeditor de la rejilla'
    assert muestras in vivas, 'se cerró el subeditor del sonido sin cambiarlo'
    assert {rejilla, sonido} <= vivas
    s.r['rejilla actualizada'] = [x[1:4] for x in arbol(rejilla)]

def escena_demo(s):
    guion(s, '''demoWindowTitle: "Prueba de Demo"
demo Axes: 0, 1, 0, 1
demo Paint rectangle: "red", 0.2, 0.8, 0.3, 0.7
demoShow()
sondeo = demoPeekInput()
writeInfoLine: "esperando ", demoClicked(), " ", demoKeyPressed(), " ", sondeo
demoWaitForInput()
writeInfoLine: "clic ", demoClicked(), " ", demoClickedIn(0, 1, 0, 1), " ", demoKeyPressed(), " ", demoKey$(), " ", demoInput("•")
demoWaitForInput()
writeInfoLine: "segundo ", demoClicked(), " ", demoX() < 0.5, " ", demoY() > 0.5, " ", demoShiftKeyPressed(), demoCommandKeyPressed(), demoOptionKeyPressed()
''')
    v = next((x for a, x in s.p.tapa() if a == 'Prueba de Demo'), None)
    assert v, (s.p.tapa(), s.r.get('avisos'))
    s.r['antes del clic'] = s.info()
    assert 'esperando' in (s.info() or ''), s.info()
    s.foto(v, 'demo')
    assert 'foto demo 0' in s.r, 'no se capturó el dibujo'
    # El rojo de Praat en Windows es (220, 8, 6). Comprueba que el centro tenga tinta.
    ancho, alto, rgb = s.r['foto demo 0']
    centro = 3 * ((alto // 2) * ancho + ancho // 2)
    rojo, verde, azul = rgb[centro:centro + 3]
    assert rojo > 180 and max(verde, azul) < 50, (rojo, verde, azul)
    s.pincha(v, 0, .5, .5)
    time.sleep(.5)
    s.r['después del clic'] = s.info()
    assert 'clic 1' in (s.info() or ''), s.info()
    s.pincha(v, 0, .3, .3)
    time.sleep(.5)
    s.r['segunda reanudación'] = s.info()
    assert 'segundo 1' in (s.info() or ''), s.info()

def escena_inspector4(s):
    guion(s, 'Create Sound as pure tone: "tono", 1, 0, 0.3, 8000, 220, 0.2, 0.01, 0.01\n')
    s.elige(1)
    e = s.editor('Inspect')
    for x in arbol(e):
        if x[1] == 'ScrollBar':
            u.PostMessageW(u.GetParent(x[5]), 0x115, 3, x[5])
            s.p.calma(e)
    antes = {x for _, x in s.p.tapa()}
    pulsa(s.p, e, 'Open')
    h = s.nueva(antes, 'muestras')
    for orden in ('Shift times by: 2', 'Scale times by: 3'):
        guion(s, orden + '\n')
        s.r[orden] = [x[1:4] for x in arbol(e)]
        assert h not in {x for _, x in s.p.tapa()}, 'sigue abierto el subeditor'
        assert s.r[orden], 'desapareció el inspector'

def escena_largo(s):
    import math, struct
    n, fs = 60 * 8000, 8000   # 60 s en estéreo: el editor enseña 30 al abrir
    d = b''.join(struct.pack('<hh', int(9000 * math.sin(i * .11) * math.sin(i * 7e-5)), int(14000 * math.sin(i * .37 + i * i * 1e-9) * (i % 9000) / 9000)) for i in range(n))
    r = 'D:/Nada-pruebas/lead-ventanas/largo.wav'; open(r, 'wb').write(b'RIFF' + struct.pack('<I', 36 + len(d)) + b'WAVEfmt ' + struct.pack('<IHHIIHH', 16, 1, 2, fs, 4 * fs, 4, 16) + b'data' + struct.pack('<I', len(d)) + d)
    guion(s, 'Open long sound file: "D:\\Nada-pruebas\\lead-ventanas\\largo.wav"\n')
    abre(s, 'LongSound', ('Zoom...', {'From': '20.1', 'To': '20.14'}), ('Select...', {'Start of selection': '20.11', 'End of selection': '20.12'}), ('Zoom...', {'From': '3.0', 'To': '9.0'}), 'Show all', boton='View')
    s.elige(1); s.objeto('To TextGrid...', desde='Annotate', c={'Tier names': 'a b', 'Point tiers': 'b'}); s.elige(1, 2); abre(s, 'TextGrid con LongSound', ('Zoom...', {'From': '10.0', 'To': '10.5'}))
ESCENAS = {k[7:]: v for k, v in list(globals().items()) if k.startswith('escena_')}
def corre(f, nombre, e):
    with f(nombre) as p:
        s = Sesion(p, nombre + '-' + e)
        try: ESCENAS[e](s)
        except (SystemExit, AssertionError) as x: s.r['fallo'] = f'{x!r}'; print(nombre, 'fallo:', x, [a for a, _ in p.tapa()])
        return s.r
def compara(a, b):
    mal = 0
    for k in a | b:
        x, y = a.get(k), b.get(k)
        if k == 'fallo': q = f'Praat {x!r}, Rust {y!r}'
        elif k.startswith('foto') and x and y: q = difiere(x, y)
        elif x == y: q = ''
        elif isinstance(x, list) and isinstance(y, list): q = '\n'.join(f'    {i}: P {m}\n       R {n}' for i, (m, n) in enumerate(zip(x + [None] * len(y), y + [None] * len(x))) if m != n and (m or n))[:1500]
        else: q = f'\n    P {str(x)[:9000]!r}\n    R {str(y)[:9000]!r}'
        mal += bool(q)
        print(k, ':', q or 'igual')
    print(len(a | b) - mal, 'de', len(a | b), 'iguales')
    return mal
if __name__ == '__main__':
    diferencias = 0
    for e in sys.argv[1:] or ESCENAS:
        print('==', e, flush=True)
        diferencias += compara(corre(praat, 'praat', e), corre(rust, 'rust', e))
    sys.exit(int(diferencias != 0))
