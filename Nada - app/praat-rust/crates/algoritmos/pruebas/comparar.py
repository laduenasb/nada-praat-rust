# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara praat-algoritmos con Praat.exe por sus órdenes de menú. Rust calcula cada caso y lo guarda como objeto de Praat;
Praat lee los mismos datos de partida, hace la orden y compara con objectsAreIdentical (objetos) o con string$ (números).
Uso: python comparar.py [filtro]   (antes: cargo build --release --offline --example compara). El filtro es una expresión regular sobre
«archivo de casos + orden + función de Rust», por ejemplo «casos_6». En hecho.tsv solo se renuevan las filas cuyos casos se han pasado todos.
«idéntico (12 hilos)»: la función reparte los cuadros entre hilos y en Praat el resultado puede depender de cuántos procesadores haya."""
import collections, concurrent.futures as cf, os, pathlib, re, shutil, subprocess, sys, tempfile, time
sys.stdout.reconfigure(encoding='utf-8')
aqui = pathlib.Path(__file__).resolve().parent
raiz = aqui.parents[4]
praat = raiz / 'Praat.exe'
audios = raiz / 'Laboratorio/Nada-praat-rust/audios'
exe = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', aqui.parent / 'target')) / 'release/examples/compara.exe'
import argparse
parser = argparse.ArgumentParser()
parser.add_argument('filtro', nargs='?', default='')
parser.add_argument('--parte', help='k/n, distribuye por parejas de orden y funcion')
opciones = parser.parse_args()
filtro = opciones.filtro
base = pathlib.Path('D:/Nada-pruebas/astra-algoritmos')
base.mkdir(parents=True, exist_ok=True)
dir = pathlib.Path(tempfile.mkdtemp(dir=base, prefix='casos-'))
print(dir)
filas, casos, usados = [], [], collections.Counter()

def a_praat(x):
    if isinstance(x, bool): return '"yes"' if x else '"no"'
    if isinstance(x, str): return '"' + x.replace('"', '""') + '"'
    if x is None: return 'undefined'
    if isinstance(x, (list, tuple)): return '{ ' + ', '.join(map(a_praat, x)) + ' }' if x else 'zero# (0)'
    return repr(x)
def a_rust(x):
    if isinstance(x, bool): return 'yes' if x else 'no'
    if x is None: return 'undefined'
    if isinstance(x, (list, tuple)): return ' '.join(map(a_rust, x))
    return x if isinstance(x, str) else repr(x)
def dato(nombre, op, *args):
    """Objeto de partida hecho por Rust, sin comparar."""
    filas.append('\t'.join([nombre, op, *map(a_rust, args)])); return nombre
def caso(orden, rust, objetos, praat_, args=(), rust_args=None, tipo='objeto', antes='', despues='', rust_objs=None, repite=0, error=False):
    """`orden`: función de Praat en cobertura/ordenes.tsv. `praat_`: texto de la orden. `rust_args`: si no son los de Praat."""
    objetos = [objetos] if isinstance(objetos, str) else list(objetos)
    nombre = f'c{len(filas)}'
    filas.append('\t'.join([nombre, rust, *('@' + x for x in rust_objs or objetos), *map(a_rust, args if rust_args is None else rust_args)]))
    casos.append(dict(archivo=archivo, n=nombre, orden=orden, rust=rust, objs=objetos, praat=praat_, args=[a_praat(x) for x in args], tipo=tipo, antes=antes, despues=despues, repite=repite, error=error))
    return nombre
def cambia(orden, rust, objetos, praat_, args=(), rust_args=None, **k): return caso(orden, rust, objetos, praat_, args, rust_args, tipo='cambia', **k)
def lista(orden, rust, objetos, praat_, args=(), rust_args=None, **k): return caso(orden, rust, objetos, praat_, args, rust_args, tipo=k.pop('tipo', 'lista'), **k)
def valor(orden, rust, objetos, praat_, args=(), rust_args=None, **k): return caso(orden, rust, objetos, praat_, args, rust_args, tipo='valor', **k)

for f in sorted(aqui.glob('casos_*.py'), key=lambda f: int(f.stem.split('_')[1])):
    archivo = f.stem; exec(compile(f.read_text(encoding='utf-8'), str(f), 'exec'))

conocidas = {l.split('\t')[3] for l in (raiz / 'Nada - app/praat-rust/cobertura/ordenes.tsv').read_text(encoding='utf-8').splitlines()}
for o in sorted({c['orden'] for c in casos} - conocidas): print('No está en ordenes.tsv:', o)
# --- los casos pedidos y todo aquello de lo que dependen
fila = {f.split('\t')[0]: f for f in filas}
if len(fila) != len(filas):
    raise ValueError([n for n, k in collections.Counter(f.split('\t')[0] for f in filas).items() if k > 1])
elegidos = [c for c in casos if re.search(filtro, c['archivo'] + ' ' + c['orden'] + ' ' + c['rust'])]
clave = lambda c: (c['orden'], c['rust'])
if opciones.parte:
    k, n = map(int, opciones.parte.split('/'))
    if not 1 <= k <= n: parser.error('Se requiere 1 <= k <= n')
    pesos = [0] * n
    parte = {}
    for par, peso in collections.Counter(map(clave, elegidos)).most_common():
        j = min(range(n), key=pesos.__getitem__)
        parte[par] = j + 1
        pesos[j] += peso
    elegidos = [c for c in elegidos if parte[clave(c)] == k]
pasados = collections.Counter(map(clave, elegidos))
hacen = set()
def pide(n):
    if n in hacen: return
    for x in fila[n].split('\t')[2:]:
        if x.startswith('@'): pide(x[1:])
    hacen.add(n)
for c in elegidos: pide(c['n'])

(dir / 'casos.tsv').write_text('\n'.join(fila[n] for n in fila if n in hacen) + '\n', encoding='utf-8', newline='\n')
padres = {c['n']: c['objs'][0] for c in casos if c['tipo'] in ('cambia', 'primero') and c['objs']}   # si la orden falla, el objeto sigue como estaba
(dir / 'padres.tsv').write_text(''.join(f'{a}\t{b}\n' for a, b in padres.items() if a in hacen), encoding='utf-8', newline='\n')
def vigente(x):
    while x in padres and (b := (dir / f'{x}.txt').read_bytes()[:14]).startswith(b'ERROR') and b != b'ERROR PANIC': x = padres[x]
    return x
t0 = time.time()
ps = [subprocess.Popen([str(exe), str(dir), str(i)], stdout=open(dir / f'sale{i}', 'wb'), stderr=open(dir / f'err{i}', 'wb')) for i in range(3 if len(hacen) > 40 else 1)]
while any(p.poll() is None for p in ps):
    if any(p.poll() for p in ps): [p.kill() for p in ps]   # uno ha fallado y los demás lo esperarían siempre
    time.sleep(0.05)
sale = [l.split('\t') for i in range(len(ps)) for l in (dir / f'sale{i}').read_text(encoding='utf-8').splitlines()]
for i, p in enumerate(ps):
    if p.returncode and (e := (dir / f'err{i}').read_text(encoding='utf-8', errors='replace')): sys.exit(e[-1500:])
con_hilos = {l[0] for l in sale if l[2] == '1'}
lentos = sorted(((float(l[1]), l[0]) for l in sale), reverse=True)[:3]
print(f'Rust: {time.time() - t0:.1f} s; lo más lento: ' + ', '.join(f'{fila[n].split(chr(9))[1]} {t:.2f}' for t, n in lentos))

for c in elegidos:
    c['objs'] = [vigente(x) for x in c['objs']]
    sale = (dir / f'{c["n"]}.txt').read_bytes()[:20]
    c['error'] = c['error'] or sale.startswith(b'ERROR')   # si Rust da error, Praat tiene que dar el mismo
    c['salta'] = sale.startswith((b'ERROR DEPENDENCIA', b'ERROR PANIC'))
    if c['salta']: print(c['n'], c['rust'], (dir / f'{c["n"]}.txt').read_text(encoding='utf-8'))
incompletos = {(c['orden'], c['rust']) for c in elegidos if c['salta']}
omitidos = sum(c['salta'] for c in elegidos)
elegidos = [c for c in elegidos if not c['salta']]
def corre(texto, k):
    g = dir / f'g{k}.praat'; g.write_text(texto, encoding='utf-8', newline='\n')
    try: p = subprocess.run([str(praat), '--run', '--utf8', '--no-pref-files', str(g)], capture_output=True, timeout=60)
    except subprocess.TimeoutExpired as e:
        return (e.stdout or b'').decode('utf-8', 'replace'), 'Praat se detiene: tiempo agotado' 
    if 0x80000000 <= (p.returncode & 0xffffffff) < 0xffff0000 or b'Crashing bug' in p.stderr:
        return p.stdout.decode('utf-8', 'replace'), f'Praat se detiene: {p.returncode}'
    return p.stdout.decode('utf-8', 'replace').lstrip('\ufeff'), p.stderr.decode('utf-8', 'replace').lstrip('\ufeff')
ruta = lambda n: str(dir / f'{n}.txt').replace('\\', '/')
A_MATRIZ = {'LPC': 'Down to Matrix (lpc)', 'Sound': 'Down to Matrix', 'Spectrogram': 'To Matrix', 'Spectrum': 'To Matrix', 'LineSpectralFrequencies': 'Down to Matrix', 'PowerCepstrum': 'To Matrix', 'LFCC': 'To Matrix', 'MFCC': 'To Matrix', 'Cepstrumc': 'To Matrix'}
caso_de = {c['n']: c for c in casos}
def dtw_vivo(x, var):
    """Praat estropea la memoria si busca un camino en un DTW leído de un archivo o copiado: hay que crearlo con su orden."""
    c = caso_de[x]; s = []; vs = []
    for i, y in enumerate(c['objs']): vs.append(f'{var}_{i}'); s += [f'{var}_{i} = Read from file: "{ruta(y)}"', f'Rename: "{y}"']
    return [*s, 'selectObject: ' + ', '.join(vs), f'{var} = {c["praat"]}: ' + ', '.join(c['args']), f'Rename: "{x}"', 'removeObject: ' + ', '.join(vs)]
def es_dtw(x): return x in caso_de and caso_de[x]['rust'].endswith('to_DTW')
def guion(cs):
    s = ['v$ = ""']; leidos = {}
    for c in cs:
        vs = []
        for x in c['objs']:
            if x not in leidos:
                y = fila[x].split('\t')
                if y[1] == 'Formant_to_FormantModeler': s += [f'f_ = Read from file: "{ruta(y[2][1:])}"', f'o{len(leidos)} = To FormantModeler: ' + ', '.join(y[3:]), 'removeObject: f_']; leidos[x] = f'o{len(leidos)}'
                elif es_dtw(x): leidos[x] = f'o{len(leidos)}'; s += dtw_vivo(x, leidos[x])
                else: leidos[x] = f'o{len(leidos)}'; s.append(f'{leidos[x]} = Read from file: "{ruta(x)}"')
                s.append(f'Rename: "{x}"')
            vs.append(leidos[x])
            if c['rust'].startswith(('OTMulti_', 'OTGrammar_')) or 'cumulativeDistances' in c['rust'] or c['rust'] == 'Net_PatternList_to_ActivationList' or 'KlattGrid_to' in c['rust'] or 'KlattGrid_extractPoint' in c['rust'] or c['rust'].startswith('Sound_KlattGrid'): leidos[len(leidos) + 0.5] = leidos.pop(x)   # cambia el camino de su DTW, o las opciones de síntesis del KlattGrid
        if len(vs) == 2 and vs[0] == vs[1]: s += [f'doble_ = Read from file: "{ruta(c["objs"][0])}"', f'Rename: "{c["objs"][0]}"']; vs[1] = 'doble_'
        elif len(vs) > 1 and len(set(vs)) == len(vs) and [int(v[1:]) for v in vs] != sorted(int(v[1:]) for v in vs):   # Praat los toma en el orden en que se crearon
            for j, x in enumerate(c['objs'][1:], 1):
                if not fila[x].split('\t')[1] == 'Formant_to_FormantModeler': vs[j] = f'o{len(leidos)}'; leidos[len(leidos)] = vs[j]; s += [f'{vs[j]} = Read from file: "{ruta(x)}"', f'Rename: "{x}"']
        s.append('selectObject: ' + ', '.join(vs)) if vs else s.append('selectObject ()')
        if c['antes']: s.append(c['antes'])
        args = ', '.join(c['args'])
        if c['repite'] and not c['error']:   # Praat sortea y a veces falla: vale si alguna de las veces sale idéntico
            s += ['cuenta_ = 0', 'repeat', 'cuenta_ += 1', 'selectObject: ' + ', '.join(vs)]
            if c['tipo'] == 'valor': s += ['v = do (' + ', '.join([a_praat(c['praat']), *c['args']]) + ')', f'until cuenta_ = {c["repite"]} or v = ' + (dir / f'{c["n"]}.txt').read_text(), f'appendInfoLine: "{c["n"]}", tab$, "V", tab$, string$ (v)', f'appendInfoLine: "# {c["n"]} a la vez ", cuenta_']; continue
            s += [f'r = Read from file: "{ruta(c["n"])}"', 'selectObject: ' + ', '.join(vs)]
            s += ['res = Copy: "x"', c['praat'] + ': ' + args] if c['tipo'] == 'cambia' else [f'selectObject: {vs[0]}', f'res = Copy: "{c["objs"][0]}"', 'plusObject: ' + ', '.join(vs[1:]), c['praat'] + ': ' + args] if c['tipo'] == 'primero' else [f'res = {c["praat"]}: {args}']
            s += ['i = objectsAreIdentical (res, r)', 'if i = 0 and cuenta_ < ' + str(c['repite']), 'removeObject: r, res', 'endif', f'until i or cuenta_ = {c["repite"]}', f'appendInfoLine: "# {c["n"]} a la vez ", cuenta_']
            s += [f'appendInfoLine: "{c["n"]}", tab$, "O", tab$, i, tab$, "", tab$, 1e300', 'removeObject: r, res']; continue
        orden = f'{c["praat"]}' + (f': {args}' if args else '')
        if c['praat'].startswith('='): orden = f'do ("{c["praat"][1:]}", {args})'   # título sin puntos pero con argumentos
        if c['tipo'] == 'valor':
            s += ['v = do (' + ', '.join([a_praat(c['praat']), *c['args']]) + ')', 'v$ = string$ (v)', f'appendInfoLine: "{c["n"]}", tab$, "V", tab$, v$']
        elif c['tipo'] == 'info':
            s += ['v$ = ' + orden.replace('...', ''), f'appendInfoLine: "{c["n"]}", tab$, "V", tab$, replace$ (v$, newline$, " ", 0)']
        elif c['tipo'] == 'informe': s += ['v$ = ' + orden.replace('...', ''), f'appendInfoLine: "{c["n"]}", tab$, "V", tab$, replace$ (replace$ (v$, newline$, "¶", 0), tab$, "§", 0)']
        elif c['tipo'] in ('texto', 'textos'):
            s += ['v$ = ' + orden.replace('...', '')] if c['tipo'] == 'texto' else ['v$# = ' + orden.replace('...', ''), 'v$ = ""', 'for i to size (v$#)', 'v$ += if i > 1 then "|" else "" fi + v$# [i]', 'endfor']
            s.append(f'appendInfoLine: "{c["n"]}", tab$, "V", tab$, v$')
        elif c['tipo'] in ('lista', 'tabla'):
            a = c['tipo'] == 'tabla'
            s += [('m## = ' if a else 'v# = ') + orden.replace('...', ''), f'v$ = "{c["n"]}" + tab$ + "V" + tab$']
            s += ['nr = numberOfRows (m##)', 'nc = numberOfColumns (m##)', 'for i to nr', 'for j to nc', 'v$ += string$ (m## [i, j]) + " "', 'endfor', 'endfor'] if a else ['n = size (v#)', 'for i to n', 'v$ += string$ (v# [i]) + " "', 'endfor']
            s.append('appendInfoLine: v$')
        else:
            if c['tipo'] in ('cambia', 'primero') and es_dtw(c['objs'][0]):
                s += dtw_vivo(c['objs'][0], 'res') + (['plusObject: ' + ', '.join(vs[1:])] if vs[1:] else []) + [orden]
            elif c['tipo'] == 'cambia': s += [f'res = Read from file: "{ruta(c["objs"][0])}"' if c['rust'].startswith('FormantPath') else f'res = Copy: "{c["objs"][0]}"', orden]   # Copy pierde el camino de un FormantPath
            elif c['tipo'] == 'primero': s += [f'selectObject: {vs[0]}', f'res = Copy: "{c["objs"][0]}"', 'plusObject: ' + ', '.join(vs[1:]), orden]
            else: s.append(f'res = {orden}')
            if c['despues']: s.append(c['despues'])
            if c['error']: continue  # si la orden tuvo exito, no leer el mensaje Rust como objeto
            if (dir / f'{c["n"]}.txt').read_bytes().startswith(b'FormantModeler'):   # Praat no puede leerlos de un archivo: se comparan los modelos de cada formante
                n = int((dir / f'{c["n"]}.txt').read_text().split()[1]); s += ['selectObject: res', 'i = Get number of tracks', f'i = i = {n}']
                for k in range(1, n + 1): s += ['selectObject: res', f'a_ = Extract DataModeler: {k}', f'b_ = Read from file: "{ruta(c["n"] + "_" + str(k))}"', 'i = i and objectsAreIdentical (a_, b_)', 'removeObject: a_, b_']
                s += [f'appendInfoLine: "{c["n"]}", tab$, "O", tab$, i, tab$, "", tab$, 1e300', 'removeObject: res']; continue
            s.append(f'r = Read from file: "{ruta(c["n"])}"')
            if (dir / f'{c["n"]}.txt').read_bytes()[:80].find(b'"DataModeler') > 0:   # para objectsAreIdentical, indefinido es distinto de indefinido
                s += ['for k_ to 2', 'selectObject: if k_ = 1 then res else r fi', 'n_ = Get number of data points', 'for i_ to n_', 's_ = Get data point y sigma: i_', 'if s_ = undefined', 'Set data point y sigma: i_, 123.4567', 'endif', 'endfor', 'endfor']
            s += ['selectObject: res', 't$ = extractWord$ (selected$ (), "")', 'i = objectsAreIdentical (res, r)', 'd$ = ""',
                  'if i = 0', f'r2 = Read from file: "{ruta(c["n"])[:-4]}.bin"', 'i = objectsAreIdentical (res, r2)', 'removeObject: r2', 'selectObject: res', 'endif', 'if i = 0', 'dif = 1e300', 'm$ = "?"']
            for k, v in A_MATRIZ.items(): s += [f'if t$ = "{k}"', f'm$ = "{v}"', 'endif']
            s += ['if t$ = "Matrix" or m$ <> "?"', 'if t$ = "Matrix"', 'ma = res', 'mb = r', 'else', 'selectObject: res', 'ma = do (m$)', 'selectObject: r', 'mb = do (m$)', 'endif',
                  'selectObject: ma', 'nr = Get number of rows', 'nc = Get number of columns', 'selectObject: mb', 'nr2 = Get number of rows', 'nc2 = Get number of columns',
                  'if nr = nr2 and nc = nc2', 'selectObject: ma', 'f = Copy: "f"', 'Formula: ~ if self = object [mb, row, col] then 0 else abs (self - object [mb, row, col]) / max (abs (self), abs (object [mb, row, col])) fi',
                  'dif = Get maximum', *(['ny_ = Get number of rows', 'nx_ = Get number of columns', 'cuenta_ = 0', 'for iy_ to ny_', 'for ix_ to nx_', 'if object [f, iy_, ix_] > 0 and cuenta_ < 4000', 'cuenta_ += 1', f'appendInfoLine: "# {c["n"]} fila ", iy_, " columna ", ix_, " ", object [ma, iy_, ix_], " ", object [mb, iy_, ix_]', 'endif', 'endfor', 'endfor'] if os.environ.get('DETALLE') else []), 'removeObject: f', 'endif', 'endif', 'd$ = string$ (dif)', 'endif',
                  f'appendInfoLine: "{c["n"]}", tab$, "O", tab$, i, tab$, t$, tab$, d$', 'removeObject: r, res']
    return '\n'.join(s) + '\n'
normales = [c for c in elegidos if not c['error']]
solos = [c for c in normales if c['rust'] in ('KlattTable_to_Sound', 'Index_extractPart', 'Index_to_Permutation_permuteRandomly', 'Formant_formula')]   # usa rand() y variables estáticas de Praat: un proceso para cada uno
aislados = {c['n'] for c in solos}
normales = [c for c in normales if c['n'] not in aislados]
grupos = [normales[i:i + 25] for i in range(0, len(normales), 25)] + [[c] for c in solos]
def tanda(k, individual=None):
    """Si Praat se para en un caso, se anota y se sigue con los siguientes."""
    cs, res, vuelta = individual or grupos[k], {}, 0
    if individual: k = individual[0]["n"]
    while cs:
        sal, err = corre(guion(cs), f'{k}_{vuelta}'); vuelta += 1
        if os.environ.get('DETALLE'): print(*(l for l in sal.splitlines() if l.startswith('# ')), sep='\n')
        nuevos = {l.split('\t')[0]: l.split('\t') for l in sal.splitlines() if '\t' in l}
        res.update(nuevos)
        i = next((i for i, c in enumerate(cs) if c['n'] not in nuevos), None)
        if i is None: break
        # Si Praat no alcanzo a vaciar Info, repetir de a uno antes de atribuir el cierre.
        if not nuevos and len(cs) > 1:
            for single in cs:
                res.update(tanda(k, [single]))
            break
        m = re.search(r'Assertion failed.*?target.size == x.size|Assertion failed.{0,150}', err, re.S)
        res[cs[i]['n']] = [cs[i]['n'], 'X', 'Praat se detiene: ' + re.sub(r' Formula not run.*| Script line.*', '', ' '.join(m[0].split())[:150]) if m else 'Praat se detiene: sin mensaje' if not err.strip() else 'Praat: ' + ' '.join(err.split())[:260]]
        cs = cs[i + 1:]
    return res
T = collections.defaultdict(lambda: [0, 0, 0.0, []])   # orden -> casos, iguales, mayor diferencia, notas
with cf.ThreadPoolExecutor(3) as ex: salidas = list(ex.map(tanda, range(len(grupos))))
detenidos = collections.Counter()
for g, res in zip(grupos, salidas):
    for c in g:
        if res[c['n']][1] == 'X' and 'se detiene' in res[c['n']][2]:
            print('Cierre:', c['n'], c['rust'], c['objs'], c['args'])
            detenidos[c['orden'] + ' ' + res[c['n']][2]] += 1
            incompletos.add((c['orden'], c['rust']))
            continue
        t = T[(c['orden'], c['rust'])]; t[0] += 1
        mio = (dir / f'{c["n"]}.txt').read_text(encoding='utf-8')
        x = res.get(c['n'])
        nota = None
        if mio.startswith('ERROR'): nota = 'Rust: ' + mio[:300]
        elif x[1] == 'X': nota = x[2]
        elif x[1] == 'O':
            # Praat no recupera -inf de un archivo (ni de texto ni binario): si lo hay, basta con que las matrices sean iguales.
            if x[2] == '1' or float(x[4]) == 0 and '--undefined--' in mio + ''.join((dir / f'{y}.txt').read_text(encoding='utf-8') for y in c['objs']): t[1] += 1
            else: nota = 'distinto'; t[2] = max(t[2], float(x[4]))
        elif c['tipo'] in ('texto', 'textos', 'informe'):
            if x[2:] == [mio] or not mio and not ''.join(x[2:]): t[1] += 1
            else: nota = f'Praat {x[2:]} y Rust {mio}'; t[2] = 1e300
        else:
            if c['tipo'] == 'info': x[2] = ' '.join(re.findall(r'[-+]?\d[\d.]*(?:e[-+]\d+)?|--undefined--', re.sub(r'Derivative \d+:', '', ' '.join(x[2:]))))
            a, b = ([float('nan') if z in ('--undefined--', 'undefined', 'NaN', 'inf', '-inf') else float(z) for z in y.split()] for y in (x[2], mio))
            if len(a) == len(b) and all(p == q or (p != p and q != q) for p, q in zip(a, b)): t[1] += 1
            elif len(a) != len(b) or len(a) > 1: nota = f'listas distintas: {len(a)} y {len(b)}'; t[2] = max(t[2], max((abs(p - q) / max(abs(p), abs(q)) if p == p and q == q else 1e300 for p, q in zip(a, b) if p != q), default=0) if len(a) == len(b) else 1e300)
            elif not a: pass
            else: nota = f'Praat {x[2]} y Rust {mio}'; a, b = a[0], b[0]; t[2] = max(t[2], abs(a - b) / max(abs(a), abs(b)) if a == a and b == b else 1e300)
        if nota: t[3].append(f'{c["n"]} {c["praat"]}: {", ".join(c["args"])} [{", ".join(c["objs"])}]: {nota}')
def fallo(c):
    sal, err = corre(guion([c]), 'e' + c['n']); mio = (dir / f'{c["n"]}.txt').read_text(encoding='utf-8')
    return c, err.replace('\r', ''), mio
cierres_error = 0
fallos = [c for c in elegidos if c['error']]; bien = 0
with cf.ThreadPoolExecutor(3) as ex:
    for c, err, mio in ex.map(fallo, fallos):
        primera = mio[6:].split('\n')[0].strip() if mio.startswith('ERROR') else None
        if 'se detiene' in err or 'Assertion failed' in err:
            cierres_error += 1
            detenidos[c['orden'] + ' se detiene'] += 1
            incompletos.add((c['orden'], c['rust']))
        elif primera and primera.replace('\u201c', '"') in err.replace('\u201c', '"'): bien += 1
        else: incompletos.add((c['orden'], c['rust'])); print('  error distinto:', c['praat'], c['args'], '| Praat:', err.strip()[:200].replace('\n', ' / '), '| Rust:', mio[:200].replace('\n', ' / '))
print(f'Sin comparar por dependencia o panic: {omitidos}. Praat detenido: {sum(detenidos.values())}.')
for k, x in detenidos.items(): print(f'{k}: {x} casos sin contar')
tot = ig = 0; lineas = []
for (orden, rust), (n, i, dif, notas) in sorted(T.items()):
    tot += n; ig += i
    if i < n:
        print(f'{orden} ({rust}): {i} de {n} idénticos; mayor diferencia relativa {dif:.3g}')
        for x in notas[:int(os.environ.get('NOTAS', 3))]: print('    ', x.replace('\n', ' / ')[:230])
    lineas.append((orden, rust, f'pruebas/comparar.py: {n} casos', ('idéntico (12 hilos)' if any(c['n'] in con_hilos for c in elegidos if (c['orden'], c['rust']) == (orden, rust)) else 'idéntico') if i == n else f'{i} de {n} idénticos; máx. dif. relativa {dif:.2g}', i == n or 0 < dif < 1e-6))
print(f'{ig} de {tot} idénticos en {len(T)} órdenes; errores {bien} de {len(fallos)-cierres_error}; {time.time() - t0:.0f} s')
hecho = aqui.parent / 'hecho.tsv'; cabeza = 'función de Praat\tRust\tprueba\tresultado'
todos = collections.Counter(map(clave, casos))
renueva = {k for k in todos if todos[k] == pasados[k]}
filas_ = {tuple(l.split('\t')[:2]): l for l in hecho.read_text(encoding='utf-8').splitlines()[1:]} if hecho.exists() else {}
filas_ = {k: l for k, l in filas_.items() if k in todos and k not in renueva}
filas_.update({(o, ru): f'{o}\t{ru}\t{p}\t{re_}' for o, ru, p, re_, vale in lineas if vale and (o, ru) in renueva - incompletos})
hecho.write_text('\n'.join([cabeza, *(filas_[k] for k in sorted(filas_))]) + '\n', encoding='utf-8', newline='\n')
if not filtro and not os.environ.get('GUARDA'): shutil.rmtree(dir, ignore_errors=True)
