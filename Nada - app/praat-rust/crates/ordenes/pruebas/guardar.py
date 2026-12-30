# SPDX-License-Identifier: GPL-3.0-or-later
"""Las órdenes SAVE, en tres pasos. Aquí solo escribe praat-rust.
  python pruebas/guardar.py [regex]            praat-rust guarda y Praat lee lo guardado; escribe hecho_guardar.tsv.
  python pruebas/guardar.py --guion CARPETA    hace el guion con el que Praat guardaría los mismos archivos en CARPETA y dice cómo correrlo.
                                               Con otro número detrás empieza en ese archivo, por si Praat se cierra a medias.
                                               Pide --FULL-TRUST: lo decide y lo corre quien coordina, nunca este programa.
  python pruebas/guardar.py --bytes CARPETA    compara byte a byte los archivos de Praat de CARPETA con los de praat-rust; escribe hecho_guardar.tsv."""
from pathlib import Path
import concurrent.futures, json, re, shutil, subprocess, sys
from genera import lee, aqui, praat, nuestro, CREA, tmp
sys.stdout.reconfigure(encoding='utf8')
D = Path('D:/Nada-pruebas/ordenes/guardar')
SEM = 'random_initializeWithSeedUnsafelyButPredictably (5489)\n'
def son(n, f, dur='0.032', c=1, fs=8000): return f'Create Sound from formula: "{n}", {c}, 0, {dur}, {fs}, ~ {f}'
Q = '(col mod 7 - 3) / 8 * row'                        # múltiplos exactos de 1/128: caben en 8 bits
SONIDOS = [son('uno', Q), son('imp', Q, '0.001125'), son('tope', 'if col = 1 then -1 else 0.875 fi', '0.03125', 1, 8192), son('fino', 'sin (377 * x) / 1.7 + col / 1e7', '0.1', 1, 11025), son('corta', '1.3 * sin (377 * x)', '0.05')]
DOS = [son('dos', Q, c=2), son('tres', Q + ' * 0.75', c=3), son('seis', Q + ' / 3', c=6, dur='0.021')]
# Crea y deja elegido lo que se guarda; EXACTO: lo leído tiene que tener las mismas muestras.
# Lo que Praat 7.0.04 no puede volver a leer igual aunque lo haya guardado él: (clase, orden) -> causa. Solo quedan los bytes.
NO_VUELVE = {
    ('DataModeler', ''): 'sigmaY indefinido, que nunca es igual a sí mismo (oo_EQUAL.h:22); y status = 0, que no es un valor de kDataModelerData (DataModeler.cpp:1805)',
    ('LFCC', ''): 'c0 indefinido en los tramos sin sonido, que nunca es igual a sí mismo (oo_EQUAL.h:22)',
    ('ExperimentMFC', ''): 'leído de la versión 2: los campos nuevos no vuelven iguales',
    ('FormantModeler', ''): 'lee sus DataModeler como de la versión 0 (FormantModeler_def.h:23) y los ha escrito como de la 2',
    ('TextGridNavigator', ''): 'escribe la grada entera y la lee como Function (TextGridTierNavigator_def.h:36)',
    ('TextGridTierNavigator', ''): 'escribe la grada entera y la lee como Function (TextGridTierNavigator_def.h:36)',
    ('AnalyticSound', 'Binary'): 'es de la versión 0 (AnalyticSound.cpp:23): lee las muestras en 32 bits y las ha escrito en 64 (Matrix_def.h:29)',
    ('VocalTractTier', 'Binary'): 'lee sus VocalTract como de la versión 0, con 32 bits (VocalTractTier_def.h:21, Matrix_def.h:29)',
    ('ConstantQLog2FSpectrogram', 'Binary'): 'lee sus FrequencyBin como de la versión 0, con 32 bits (MultiSampledSpectrogram_def.h:29, Matrix_def.h:29)',
    ('GaborSpectrogram', 'Binary'): 'lee sus FrequencyBin como de la versión 0, con 32 bits (MultiSampledSpectrogram_def.h:29, Matrix_def.h:29)'}
MUESTRAS = '''a = {o}
selectObject: b
f = Get sampling frequency
n = Get number of samples
c = Get number of channels
selectObject: a
g = Get sampling frequency
m = Get number of samples
d = Get number of channels
Formula: "self - object [b, row, col]"
x = Get absolute extremum: 0, 0, "None"
appendInfoLine: if f = g and n = m and c = d and x <= {tol} then 1 else 0 fi, " ", f, " ", n, " ", c, " ", x
'''
def casos():
    """función, orden, extensión, guion que prepara, guion que lee ({a}: el archivo) o None."""
    F, A, _, _ = lee(); T = {}
    for a in A: T.setdefault(a['f'], a['t'].split(' || ')[0].removesuffix('...'))
    for n, t in T.items():
        if not n.startswith('SAVE') or 'LongSound' in n or 'MP3' in n: continue
        ext = re.sub(r'\W', '', F[n]['alt'] or '') or 'dat'
        def da(prepara, lector=None, e=ext): return n, t, e, prepara, lector
        def igual(p, l='Read from file'): return p, f'{p}\na = selected ()\nb = {l}: "{{a}}"\nappendInfoLine: objectsAreIdentical (a, b)\n'
        def suena(p, tol, original=None, l='Read from file: "{a}"'): return p, f'{p}\n{original or ""}\na0 = selected ()\nb = {l}\nselectObject: a0\n' + MUESTRAS.format(o='selected ()', tol=tol)
        if 'Sound_saveAsRaw' in n:
            for s in (SONIDOS[0], SONIDOS[2], SONIDOS[3], SONIDOS[4]):
                if '16bit' in n: yield da(*suena(s, '1 / 32768' if s in SONIDOS[:4] else 1, l=f'''Read Sound from raw 16-bit {'Little' if 'Little' in n else 'Big'} Endian file: "{{a}}"
z = Get sampling frequency
Override sampling frequency: {8192 if '8192' in s else 11025 if '11025' in s else 8000}
b = selected ()'''))
                else: yield da(s)
        elif 'Stereo' in n and 'Sound' in n:
            for u, d in ((son('uno', Q), son('dos', Q + ' / 2')), (SONIDOS[2], SONIDOS[2].replace('tope', 'dos'))):
                yield da(*suena(f'a1 = {u}\na2 = {d}\nselectObject: a1, a2', 0, 'Combine to stereo'))
            yield da(f'a1 = {SONIDOS[3]}\na2 = {SONIDOS[3].replace("fino", "dos")}\nselectObject: a1, a2')
        elif '__Sound_' in n:
            tol = '1 / 2^23' if '24' in n else '1 / 2^31' if '32' in n else '1 / 2^11' if 'Sesam' in n else '1 / 2^15'
            for s in SONIDOS + (DOS if 'Sesam' not in n else []): yield da(*suena(s, 1 if 'corta' in s else tol if 'fino' in s or 'seis' in s else 0))
            if n.startswith('SAVE_ALL'): yield da(f'a1 = {SONIDOS[0]}\na2 = {SONIDOS[1]}\nselectObject: a1, a2')
        elif n.startswith('SAVE_Data_'):
            for c, v in sorted(CREA.items()):
                if c in ('SpeechSynthesizer', 'SpeechRecognizer', 'FileInMemory', 'FileInMemorySet'): continue
                # Con «Add point», el punto tiene 10 formantes reservados y dice tener menos: Praat se cierra al guardarlo o copiarlo (praat_Tiers.cpp:562, oo_WRITE_TEXT.h:34).
                if c == 'FormantTier': v = [CREA['Formant'][0] + '\nDown to FormantTier']
                mal = any(c == a and b in n for a, b in NO_VUELVE)
                for p in v: yield da(p, None if mal else igual(p)[1], {'SAVE_Data_writeToBinaryFile': 'bin'}.get(n, 'txt'))
            yield da(f'a1 = {SONIDOS[0]}\na2 = {CREA["TextGrid"][0].replace(chr(10), chr(10) + "a2 = ", 0)}\na2 = selected ()\nselectObject: a1, a2')
        elif 'Photo' in n:
            for p in ('Create simple Photo: "ph", 9, 11, "x*y/255", "x/255", "(200 - y)/255"', CREA['Photo'][0]):
                yield da(p, 'a0 = ' + p + '\nb = Read from file: "{a}"\nd = 0\n' + '\n'.join(f'''selectObject: a0
{c}0 = Extract {c}
selectObject: b
{c}1 = Extract {c}
Formula: "round (self * 255) - round (object [{c}0, row, col] * 255)"
u = Get maximum
v = Get minimum
d = max (d, abs (u), abs (v))''' for c in ('red', 'green', 'blue')) + f'\nappendInfoLine: if d <= {0 if any(k in n for k in ("PNG", "TIFF", "Bitmap")) else 255} then 1 else 0 fi, " ", d\n' if any(k in n for k in ('PNG', 'TIFF', 'JPEG')) and '2000' not in n else None)
        elif 'Manipulation' in n:
            for p in CREA['Manipulation']: yield da(p, 'b = Read from file: "{a}"\nInfo\n' + p + '\na = selected ()\nExtract pulses\np = selected ()\nselectObject: b\nExtract pulses\nq = selected ()\nappendInfoLine: objectsAreIdentical (p, q)\n')
        else:
            c = n.split('_')[1] or n.split('_')[2]; c = {'ONE': n.split('__')[-1].split('_')[0], 'TableOfReal': 'TableOfReal'}.get(c, c)
            l = {'TextGrid': 'Read from file', 'Strings': 'Read Strings from raw text file', 'Table': 'Read Table from ' + t.removeprefix('Save as '), 'IntervalTier': None, 'OTGrammar': None}.get(c, 'Read from file')
            if 'Headerless' in n: l = {'Matrix': 'Read Matrix from raw text file', 'TableOfReal': 'Read TableOfReal from headerless spreadsheet file'}.get(c)
            clases = [c] if c != 'TableOfReal' else sorted({k for a in A if a['f'] == n for k, _ in a['c']})
            for k in clases:
                for p in CREA.get(k, []):
                    exacta = l and k == c and k != 'TableOfReal' and not (k == 'Matrix' and 'Headerless' in n)
                    if n == 'SAVE_IntervalTier_writeToXwaves': yield da(p, 'b = Read TextGrid from Xwaves: "{a}", "no", 0\nn = Get number of intervals: 1\n' + p + '\na = selected ()\nInfo\nselectObject: b\nb$ = Get label of interval: 1, 1\nappendInfoLine: b$, n\nappendInfoLine: if n >= 1 then 1 else 0 fi\n'); continue
                    yield da(*igual(p, l)) if exacta else da(p)
            # Una etiqueta vacía se guarda como «?» y vuelve distinta: con todas puestas vuelve igual.
            if c == 'TableOfReal': yield da(*igual('Create TableOfReal: "tt", 3, 2\nFormula: ~ sin (row) / col\n' + '\n'.join(f'Set {x} label (index): {i}, "{x[0]}{i}"' for x, k in (('row', 3), ('column', 2)) for i in range(1, k + 1)), l))
            if c == 'Matrix':
                for p in ('Create simple Matrix: "m", 3, 4, ~ row * col', 'Create simple Matrix: "m", 3, 4, ~ -32768 + col', 'Create simple Matrix: "m", 3, 4, ~ sin (row) / col'): yield da(*igual(p, l) if 'sin' not in p or 'Headerless' not in n else (p,))
def lista(): return [(f'{i:04d}.{e}', n, t, p, l) for i, (n, t, e, p, l) in enumerate(casos())]
def guion(L, d, f):
    # Los números de objeto de un caso cuentan desde su principio: así valen también en un solo guion con todos.
    def r(p): return re.sub(r'(?m)^((?:select|plus|minus|remove)Object: )(\d[\d, ]*)$', lambda m: m[1] + re.sub(r'\d+', r'base + \g<0>', m[2]), p)
    f.write_text(''.join(f'base = Create simple Matrix: "base", 1, 1, "0"\nRemove\n{SEM}{r(p)}\nnocheck {t}: "{d.as_posix()}/{a}"\nnocheck select all\nnocheck Remove\n' for a, n, t, p, l in L), encoding='utf8', newline='\n')
def escribe(L, ajuste=''):
    r = D / 'rust'
    if r.exists(): shutil.rmtree(r)
    r.mkdir(parents=True)
    # Un guion por archivo: uno que falle no estropea los demás.
    def uno(x):
        g = tmp / f'guarda-{x[0]}.praat'; guion([x], r, g); s = subprocess.run([str(nuestro), '--FULL-TRUST', '--run', '--utf8', str(g)], capture_output=True, stdin=subprocess.DEVNULL, timeout=60); g.unlink()
        return s.stderr.decode('utf8', 'replace').strip()[:200] if s.returncode else ''
    with concurrent.futures.ThreadPoolExecutor(2) as h:
        for x, e in zip(L, h.map(uno, L)):
            if e: print('no se guarda', x[0], x[1], e.replace('\n', ' | '))
def anota(R, que):
    F = lee()[0]
    # Lo que esta vez no se ha podido comparar conserva lo que hubiera.
    antes = [l for l in (aqui / 'hecho_guardar.tsv').read_text(encoding='utf8').splitlines(True) if (r := R.get(l.split('\t')[0])) is None or r == [0, 0]] if (aqui / 'hecho_guardar.tsv').exists() else []
    (aqui / 'hecho_guardar.tsv').write_text(''.join(antes) + ''.join(f'{n}\t{F[n]["archivo"]}:{F[n]["linea"]}\tcrates/ordenes/pruebas/guardar.py: {que(*r)}\n' for n, r in R.items() if r[0] and not r[1]), encoding='utf8', newline='\n')
    print(len(R), 'órdenes;', sum(1 for r in R.values() if r[0] and not r[1]), 'bien,', sum(1 for r in R.values() if r[1]), 'con diferencias')
if __name__ == '__main__':
    a = sys.argv[1:]; L = lista()
    if a[:1] == ['--guion']:
        d = Path(a[1]).resolve(); d.mkdir(parents=True, exist_ok=True); g = tmp / 'guardar_con_praat.praat'; guion(L[int(a[2]) if a[2:] else 0:], d, g)
        print(f'{len(L)} archivos. Falta correr, y solo si se decide así:\n"{praat}" --FULL-TRUST --run --utf8 --no-pref-files --no-plugins "{g}"\nDespués: python pruebas/guardar.py --bytes "{d}"'); sys.exit()
    if a[:1] == ['--bytes']:
        d = Path(a[1]); escribe(L); R = {}
        for f, n, t, p, l in L:
            r = R.setdefault(n, [0, 0]); x, y = d / f, D / 'rust' / f
            # Los dos sin archivo: la misma falta de codificador (iconos y JPEG-2000).
            b, c = (z.read_bytes() if z.exists() else None for z in (x, y))
            if 'Kay' in n and b and c: b, c = (z[:20] + z[40:] for z in (b, c))   # la fecha
            if b is None and c is not None: print('FALTA el de Praat', n, f)
            elif b == c: r[0] += 1
            else:
                r[1] += 1; k = next((i for i, (u, v) in enumerate(zip(b or b'', c or b'')) if u != v), min(len(b or b''), len(c or b'')))
                print('DISTINTO', n, f, 'Praat', b and len(b), 'Rust', c and len(c), 'byte', k, (b or b'')[max(0, k - 20):k + 20], (c or b'')[max(0, k - 20):k + 20], p.split('\n')[0][:80])
        anota(R, lambda x, y: f'{x} archivos iguales byte a byte a los de Praat'); sys.exit()
    L = [x for x in L if not a or re.search(a[0], x[1])]
    escribe(L); R = {}; sin = set()
    def lee_(x):
        f, n, t, p, l = x
        if not l: return None
        v = []
        for k, exe in enumerate((praat, nuestro)):
            g = tmp / f'lee-{f}-{k}.praat'; g.write_text(SEM + l.replace('{a}', (D / 'rust' / f).as_posix()), encoding='utf8')
            s = subprocess.run([str(exe), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(g)], capture_output=True, stdin=subprocess.DEVNULL, timeout=60); g.unlink()
            v.append((re.sub(r'(?m)^(Object id|Date).*$', '', s.stdout.decode('utf8', 'replace').replace('\r\n', '\n')), s.stderr.decode('utf8', 'replace').replace('\r\n', '\n').replace(g.name, '')))
        return v
    with concurrent.futures.ThreadPoolExecutor(2) as h:
        for x, v in zip(L, h.map(lee_, L)):
            n = x[1]; r = R.setdefault(n, [0, 0])
            if v is None: sin.add(n); continue
            if v[0][0].strip().split('\n')[-1][:1] == '1' and v[0][0] == v[1][0]: r[0] += 1
            else: r[1] += 1; print('MAL', n, x[0], x[3].split('\n')[0][:70], *[(u[0][-100:], u[1][:150]) for u in v])
    if not a: anota(R, lambda x, y: f'{x} casos, leído por Praat; faltan los bytes')
    else: print(R)
    print('Con archivos que Praat no sabe leer, solo comparables por bytes:', ', '.join(sorted(n for n in sin if not R[n][0])))
