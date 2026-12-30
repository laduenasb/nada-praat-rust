# SPDX-License-Identifier: GPL-3.0-or-later
"""Como comparar.py, con muchos tipos de objeto: los botones y formularios de cada uno, y los avisos de los que no admiten sus propios valores."""
import difflib, sys
from ventanas import *
from comparar import *
NUEVOS = ['Create Sound as pure tone...', 'Create Table without column names...', 'Create TableOfReal (Pols 1973)...', 'Create simple Confusion...', 'Create simple Covariance...', 'Create simple Correlation...',
    'Create empty EditCostsTable...', 'Create Configuration...', 'Create simple Matrix...', 'Create simple Photo...', 'Create Polygon from values...', 'Create Strings from tokens...', 'Create simple Permutation...', 'Create Polynomial...', 'Create LegendreSeries...',
    'Create ChebyshevSeries...', 'Create MSpline...', 'Create ISpline...', 'Create KlattGrid...', 'Create Speaker...', 'Create Artword...', 'Create SpeechSynthesizer...', 'Create tongue-root grammar...', 'Create multi-level metrics grammar...',
    'Create rectangular Network...', 'Create PatternList...', 'Create Categories...', 'Create PitchTier...', 'Create IntensityTier...', 'Create DurationTier...', 'Create AmplitudeTier...', 'Create FormantGrid...', 'Create Poisson process...', 'Create Vocal Tract from phone...', 'Create TextGrid...']
DERIVADOS = [('Sound', 'Analyse periodicity', 'To Pitch (filtered autocorrelation)...'), ('Sound', None, 'To Intensity...'), ('Sound', 'Analyse spectrum', 'To Spectrum...'), ('Sound', 'Analyse spectrum', 'To Formant (burg)...'), ('Sound', 'Analyse spectrum', 'To LPC (burg)...'),
    ('Sound', 'Analyse spectrum', 'To Spectrogram...'), ('Sound', 'Analyse spectrum', 'To Cochleagram...'), ('Sound', 'Analyse periodicity', 'To PointProcess (periodic, cc)...'), ('Sound', 'Analyse periodicity', 'To Harmonicity (cc)...'), ('Sound', 'Analyse spectrum', 'To MFCC...'), ('Sound', 'Manipulate', 'To Manipulation...')]
SOLO = [int(x) for a in sys.argv if a.startswith('--solo=') for x in a[7:].split(',')]   # números de objeto
def acaba(p, h):
    """OK en el formulario abierto; si se queja, los avisos, y se cierra."""
    q = [x for a, x in p.tapa() if a not in ('Praat Objects', 'Praat Picture', '') and not a.startswith('UAC')]
    if q: p.calma(q[0]); pulsa(p, q[0], 'OK'); time.sleep(.1); p.calma(h)
    r = []
    for _ in range(4):
        q = [(a, x) for a, x in p.tapa() if a not in ('Praat Objects', 'Praat Picture', '') and not a.startswith('UAC')]
        if not q: break
        for a, x in q:
            if clase(x) == '#32770': r.append([a, [y[2] for y in arbol(x)]]); envia(x, WM_CLOSE)
            else: b = [y[5] for y in arbol(x) if y[2] == 'Cancel']; u.PostMessageW(u.GetParent(b[0]) if b else x, WM_COMMAND if b else WM_CLOSE, (u.GetDlgCtrlID(b[0]) & 0xFFFF) if b else 0, b[0] if b else 0)
        time.sleep(.15); p.calma(h)
    return r
def mira(f):
    r = {}
    with f() as p:
        h = p.ventana('Praat Objects'); time.sleep(1); p.calma(h)
        for t in NUEVOS: elige(p, h, 'New', t); time.sleep(.15); r['crea ' + t] = acaba(p, h)
        for o, b, t in DERIVADOS:
            selecciona(p, h, [1])
            if b: elige_boton(p, h, b, t)
            else: x = boton(h, t); u.PostMessageW(u.GetParent(x), WM_COMMAND, u.GetDlgCtrlID(x) & 0xFFFF, x)
            time.sleep(.2); r['deriva ' + t] = acaba(p, h)
        l = r['lista'] = [None] * envia(next(x[5] for x in arbol(h) if x[1] == 'ListBox'), 0x18B)
        r['número de objetos'] = len(l)
        for n in SOLO or range(1, len(l) + 1):
            selecciona(p, h, [n]); print(n, end=' ', file=sys.stderr, flush=True)
            r[f'botones {n}'] = limpia(arbol(h)); d = r[f'submenús {n}'] = dinamicos(p, h)
            r[f'Save {n}'] = [x for x in menus(h) if x[0] == ('Save',)]
            for b, m in d.items():
                for c, t, e, i in m:
                    if t.endswith('...') and 'apagado' not in e and not NO.search(t): r[f'formulario {n} > {b} > {t}'] = formulario(p, h, lambda: u.PostMessageW(u.GetParent(boton(h, b)), WM_COMMAND, i, 0), t)
            for _, c, t, _, _, x in arbol(h):
                if c == 'Button' and t.endswith('...') and t not in ('Rename...', 'Copy...') and u.IsWindowEnabled(x) and not NO.search(t): r[f'formulario {n} > {t}'] = formulario(p, h, lambda: u.PostMessageW(u.GetParent(x), WM_COMMAND, u.GetDlgCtrlID(x) & 0xFFFF, x), t)
        # Los que no admiten sus propios valores.
        red = 1 + next(i for i, t in enumerate(NUEVOS) if 'Network' in t); s, pi = 1, len(NUEVOS) + 1
        for que, sel, b, t in (('Network', [red], 'Query', 'Get activities...'), ('Sound y Pitch', [s, pi], None, 'Change speaker...')):
            selecciona(p, h, sel)
            for b, m in dinamicos(p, h).items():
                i = next((i for _, q, _, i in m if q == t), None)
                if i: u.PostMessageW(u.GetParent(boton(h, b)), WM_COMMAND, i, 0); time.sleep(.2); r['aviso ' + t] = acaba(p, h); break
            else: r['aviso ' + t] = 'no está ' + str([y[2] for y in arbol(h) if y[1] == 'Button'])
    return r
if __name__ == '__main__':
    a, b = mira(praat), mira(rust); n = 0
    if '-v' in sys.argv:
        for c in a:
            if c[:4] in ('crea', 'deri', 'avis') and a[c]: print(c, a[c])
    for c in dict.fromkeys(list(a) + list(b)):
        if a.get(c) == b.get(c) and c in a: n += 1; continue
        print('DISTINTO', c); x, y = a.get(c, []), b.get(c, [])
        if isinstance(x, dict): x, y = [(k, q) for k, v in x.items() for q in v], [(k, q) for k, v in (y or {}).items() for q in v]
        if isinstance(x, (int, str)): x, y = [x], [y]
        for l in [q for q in difflib.unified_diff([str(q) for q in x], [str(q) for q in y], lineterm='', n=0) if not q.startswith(('---', '+++', '@@'))][:8]: print('  ', l[:260])
    f = [c for c in a if c.startswith('formulario')]
    print(f'{n} de {len(set(a) | set(b))} apartados iguales; formularios {sum(a[c] == b.get(c) for c in f)} de {len(f)}')
