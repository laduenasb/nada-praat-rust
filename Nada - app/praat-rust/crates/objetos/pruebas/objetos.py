"""Compara la lectura y escritura de objetos con Praat, sin que Praat guarde nada.

1. Archivos de prueba de Praat: el original y lo que escribe Rust (texto, corto, binario) deben ser idénticos para Praat.
2. Archivos rotos: el mensaje de error debe ser el mismo.
3. Un objeto de muestra por clase (3 semillas): Praat y Rust deben coincidir en si se lee y en si los tres formatos son idénticos.
Uso: objetos.py CARPETA_TEMPORAL [-v]
"""
import collections, concurrent.futures as cf, os, pathlib, re, shutil, subprocess, sys
p = pathlib.Path(__file__).resolve().parents[1]; root = p.parents[3]
tmp = pathlib.Path(sys.argv[1]); verbose = '-v' in sys.argv
exe = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', p / 'target')) / 'release/examples'
def run(*a): return subprocess.run([str(x) for x in a], capture_output=True, encoding='utf8', errors='replace', timeout=60)
def praat(script, *a): return run(root / 'Praat.exe', '--run', '--utf8', '--no-pref-files', script, *a)
def compare(name, group):
    lst = tmp / f'{name}.lista'; lst.write_text('\n'.join(map(str, group)) + '\n', encoding='utf8')
    a = run(exe / 'identicos.exe', *group).stdout.split('\n')[:-1]
    r = praat(p / 'pruebas/identicos.praat', lst); b = r.stdout.lstrip('\ufeff').split('\n')[:-1]
    lst.unlink()
    return name, a, b, r.returncode
tmp.mkdir(parents=True, exist_ok=True)
source = root / 'Laboratorio/praat-fuente/test'
real = [f for f in source.rglob('*') if re.fullmatch(r'\.(Discriminant|FormantTier|Artword|OTGrammar|Sound|TextGrid|ExperimentMFC|LogisticRegression|Table|PairDistribution|FujisakiPitch)', f.suffix)]
(tmp / 'reales').mkdir(exist_ok=True)
run(exe / 'ida_vuelta.exe', '--salida', tmp / 'reales', *real)
run(exe / 'muestras.exe', tmp)
# ExperimentMFC compara también su carpeta: el original se copia junto a los demás.
for f in real: shutil.copyfile(f, tmp / 'reales' / f.name)
jobs = [(f.name, [tmp / 'reales' / f.name] + [tmp / 'reales' / f'{f.name}.{k}' for k in ('text', 'short', 'binary')]) for f in real if (tmp / 'reales' / f'{f.name}.binary').exists()]
nreal = len(jobs)
classes = sorted({tuple(f.name.split('.')[:2]) for f in tmp.glob('*.*.binary')})
jobs += [(f'{c}.{s}', [tmp / f'{c}.{s}.{k}' for k in ('text', 'short', 'binary')]) for c, s in classes]
with cf.ThreadPoolExecutor(5) as ex:
    res = list(ex.map(lambda j: compare(*j), jobs))
    broken = [f for f in real if not any(j[0] == f.name for j in jobs)]
    one = p / 'pruebas/leer.praat'
    errors = list(ex.map(lambda f: (f, run(exe / 'identicos.exe', f).stderr, praat(one, f).stderr), broken))
# En binario, ExperimentMFC guarda decimales de 32 bits: el texto original (0.35) no vuelve igual, tampoco en Praat.
ok = [r for r in res[:nreal] if r[1] == r[2] and all(x.endswith('\t1') for x in r[2][:3])]
full = sum(r[2][3].endswith('\t1') for r in ok)
print(f'Archivos reales: {len(ok)} de {nreal} idénticos para Praat en texto y texto corto; {full} también en binario (el resto pierde decimales igual en Praat y en Rust)')
lf = lambda f: f.read_bytes().replace(b'\r\n', b'\n').rstrip(b'\n')
exact = [f.name for f in real if any((q := tmp / 'reales' / f'{f.name}.{k}').exists() and lf(q) == lf(f) for k in ('text', 'short', 'binary'))]
print(f'Escritos por Praat y reproducidos byte a byte (salvo finales de línea): {len(exact)}: {exact}')
for r in res[:nreal]:
    if r not in ok: print('  ', *r)
norm = lambda s: [l.strip() for l in s.split('\n') if l.strip() and not re.match(r'(Error: )?(Data not read|Script|Praat:|File|«|»)|.*(not completed|Read from file)', l)]
def crashed(r):   # Praat se cierra al comparar: se comprueba solo que lea cada archivo
    n, a, b, code = r
    if code < 0x80000000: return r
    reads = [praat(p / 'pruebas/leer.praat', tmp / f'{n}.{k}') for k in ('text', 'short', 'binary')]
    crash[n.split('.')[0]] = 'también al leer' if any(x.returncode >= 0x80000000 for x in reads) else 'solo al comparar'
    return (n, a, a, code) if all((x.returncode == 0) == (y[:5] != 'ERROR') for x, y in zip(reads, a)) else (n, a, [f'código {x.returncode}' for x in reads], code)
crash = {}
res[nreal:] = [crashed(r) for r in res[nreal:]]
same = 0
for f, a, b in errors:
    a, b = norm(a), [re.sub('^Error: ', '', l) for l in norm(b)]
    if a == b: same += 1
    else: print('   mensaje distinto', f.name, '\n      Rust ', a, '\n      Praat', b)
print(f'Archivos no legibles: {same} de {len(errors)} con el mismo mensaje')
bad, asym = collections.defaultdict(list), collections.Counter()
for n, a, b, code in res[nreal:]:
    c = n.split('.')[0]
    if a != b: bad[c].append((n, a, b, code))
    elif any(not x.endswith('\t1') for x in b): asym[c] += 1
total = {c for c, _ in classes}
print(f'Clases de muestra: {len(total) - len(bad)} de {len(total)} se comportan igual en Rust y en Praat; de ellas {len(set(asym) - set(bad))} tampoco vuelven intactas en Praat: {sorted(set(asym) - set(bad))}')
if crash: print('  Praat se cierra solo con estas muestras:', crash)
# Label y Tier: el constructor de Tier en Praat mete un intervalo de más y la lectura se sale de la memoria. MultiSampledSpectrogram es abstracta.
KNOWN = {'Label', 'Tier', 'MultiSampledSpectrogram'}
if KNOWN & set(bad): print('  Sin comparación posible, porque Praat se cierra:', sorted(KNOWN & set(bad)))
for c in KNOWN & set(crash): bad.pop(c, None)
for c, e in bad.items(): print('  DIFIERE', *(e if verbose else e[:1]))
raise SystemExit(bool(bad) or same < len(errors) or len(ok) < nreal)
