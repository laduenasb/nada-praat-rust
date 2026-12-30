# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara praat-numeros con Praat.exe, función por función y bit a bit (string$ da la forma más corta que se vuelve a leer igual).
Uso: python comparar.py [filtro]   (antes: cargo build --release --example compara)"""
import concurrent.futures as cf, math, os, pathlib, random, re, struct, subprocess, sys, tempfile, time
aqui = pathlib.Path(__file__).resolve().parent
praat = aqui.parents[4] / 'Praat.exe'
exe = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', aqui.parent / 'target')) / 'release/examples/compara.exe'
filtro = sys.argv[1] if len(sys.argv) > 1 else ''
R = random.Random(7)
T = {}   # función -> [(código de Praat, línea para compara.rs)]
E = {}   # lo mismo, para lo que acaba en error: cada caso en su propio Praat

# --- argumentos: cada uno es (forma en Praat, forma para Rust)
def n(x):
    if x is None: return 'undefined', 'u'
    if isinstance(x, int): return str(x), str(x)
    return repr(x), repr(x)
def v(xs): return ('{ ' + ', '.join(n(x)[0] for x in xs) + ' }' if len(xs) else 'zero# (0)'), ' '.join(n(x)[1] for x in xs)
def m(fs): return '{ ' + ', '.join(v(f)[0] for f in fs) + ' }', ';'.join(v(f)[1] for f in fs)
def s(t):
    p = '"' + t.replace('"', '""').replace('\n', '" + newline$ + "').replace('\t', '" + tab$ + "') + '"'
    return p, t.replace('\\', '\\\\').replace('\n', '\\n').replace('\t', '\\t')
def sv(ts): return ('{ ' + ', '.join(s(t)[0] for t in ts) + ' }' if ts else 'empty$# (0)'), '\1'.join(s(t)[1] for t in ts)
def pon(destino, nombre, rust, praat_, args, extra='', extra_rust=()):
    if filtro and not re.search(filtro, nombre): return
    codigo = praat_ if praat_.endswith(')') else praat_ + ' (' + ', '.join(a[0] for a in args) + extra + ')'
    destino.setdefault(nombre, []).append((codigo, '\t'.join([rust, *(a[1] for a in args), *extra_rust])))
def t(praat_, rust, *args, **k): pon(T, praat_, rust, praat_, args, **k)
def err(praat_, rust, *args, **k): pon(E, praat_, rust, praat_, args, **k)

# --- valores
def bits():
    while True:
        x = struct.unpack('d', R.randbytes(8))[0]
        if math.isfinite(x): return x
raros = [0, 0.0, 1, 0.5, 2, 1e-300, 1e-20, 1e-10, 1e-5, 0.01, 0.1, 3, 10, 100, 1000, 1e6, 1e10, 1e100, 1e300, None]
raros += [-x for x in raros if x]
def reales(k, *margenes):
    r = []
    for a, b in margenes: r += [R.uniform(a, b) for _ in range(k)]
    return r
def logs(k, a, b): return [10 ** R.uniform(a, b) for _ in range(k)]
def vector(k, clase):
    if clase == 0: return [R.uniform(-1, 1) for _ in range(k)]
    if clase == 1: return [R.gauss(0, 1) * 10 ** R.uniform(-12, 12) for _ in range(k)]
    if clase == 2: return [R.randint(-9, 9) for _ in range(k)]
    if clase == 3: return [bits() for _ in range(k)]
    if clase == 4: return [1e8 + R.random() for _ in range(k)]
    return [R.random() * 1e-310 for _ in range(k)]

# --- una variable
for pr, ru, vals in [
    ('sin', 'sin', reales(80, (-10, 10), (-1e5, 1e5)) + logs(20, 5, 300)), ('cos', 'cos', reales(80, (-10, 10), (-1e5, 1e5)) + logs(20, 5, 300)),
    ('tan', 'tan', reales(80, (-10, 10), (-1e5, 1e5))), ('arcsin', 'asin', reales(100, (-1, 1))), ('arccos', 'acos', reales(100, (-1, 1))),
    ('arctan', 'atan', reales(80, (-3, 3), (-1e4, 1e4))), ('exp', 'exp', reales(100, (-5, 5), (-740, 709))), ('sinh', 'sinh', reales(80, (-3, 3), (-700, 700))),
    ('cosh', 'cosh', reales(80, (-3, 3), (-700, 700))), ('tanh', 'tanh', reales(80, (-1, 1), (-30, 30))), ('arcsinh', 'asinh', reales(80, (-3, 3), (-1e6, 1e6))),
    ('arccosh', 'acosh', reales(80, (1, 3), (1, 1e6))), ('arctanh', 'atanh', reales(150, (-1, 1))), ('ln', 'log', logs(150, -300, 300) + reales(80, (0, 3))),
    ('log10', 'log10', logs(150, -300, 300) + reales(80, (0, 3))), ('log2', 'NUMlog2', logs(100, -300, 300) + reales(80, (0, 3))),
    ('sinc', 'NUMsinc', reales(80, (-10, 10), (-1000, 1000)) + logs(20, 3, 12)), ('sincpi', 'NUMsincpi', reales(80, (-3, 3), (-300, 300)) + logs(20, 2, 12)),
    ('sigmoid', 'NUMsigmoid', reales(80, (-10, 10), (-800, 800))), ('invSigmoid', 'NUMinvSigmoid', reales(150, (0, 1))),
    ('erfc', 'NUMerfcc', reales(80, (-1, 1), (-6, 6), (-30, 30))), ('gaussP', 'NUMgaussP', reales(80, (-3, 3), (-40, 40))),
    ('gaussQ', 'NUMgaussQ', reales(80, (-3, 3), (-40, 40))), ('invGaussQ', 'NUMinvGaussQ', reales(100, (0, 1)) + logs(80, -300, 0)),
    ('lnGamma', 'NUMlnGamma', reales(80, (0, 3), (0, 200), (-20, 0), (-0.6, 0.6), (0.98, 1.02), (1.98, 2.02)) + logs(60, -300, 300) + [-k + d for k in range(1, 9) for d in (1e-3, -1e-3, 1e-7, 0.01, -0.004, 2e-5)]),
    ('hertzToBark', 'NUMhertzToBark', logs(100, -3, 6)), ('barkToHertz', 'NUMbarkToHertz', reales(100, (0, 30))),
    ('phonToDifferenceLimens', 'NUMphonToDifferenceLimens', reales(100, (0, 150))), ('differenceLimensToPhon', 'NUMdifferenceLimensToPhon', reales(100, (0, 400))),
    ('hertzToMel', 'NUMhertzToMel', logs(100, -3, 6)), ('melToHertz', 'NUMmelToHertz', reales(100, (0, 4000))),
    ('hertzToSemitones', 'NUMhertzToSemitones', logs(100, -3, 6)), ('semitonesToHertz', 'NUMsemitonesToHertz', reales(100, (-100, 100))),
    ('erb', 'NUMerb', logs(100, -3, 6)), ('hertzToErb', 'NUMhertzToErb', logs(100, -3, 6)), ('erbToHertz', 'NUMerbToHertz', reales(100, (0, 45)))]:
    for x in raros + vals:
        if ru == 'sin' and x and abs(x) > 1e15 and False: continue
        t(pr, ru, n(x))
# --- dos y tres
def pares(k, *g): return [tuple(R.uniform(*z) for z in g) for _ in range(k)]
for a, b in pares(150, (0, 10), (-10, 10)) + pares(80, (-5, 5), (0, 3)) + [(-2, 3), (-2, 0.5), (0, 0), (0, -1), (10, 308), (10, 309), (2, -1080), (-8, 1/3), (0.0, 0.5)] + [(10 ** R.uniform(-100, 100), R.uniform(-3, 3)) for _ in range(80)]:
    t('pow', 'pow', n(a), n(b)) if False else pon(T, '^', 'pow', f'({n(a)[0]}) ^ ({n(b)[0]})', (n(a), n(b)))
for a, b in pares(150, (-5, 5), (-5, 5)) + [(0, 0), (0, -1), (1, 0), (-1, 0), (None, 1)]: t('arctan2', 'atan2', n(a), n(b))
for a, b in pares(150, (0, 60), (0.1, 30)) + pares(80, (0, 600), (1, 500)) + pares(60, (0, 3), (0.01, 1)) + [(0, 1), (1, 0), (-1, 2), (5, -2), (1e6, 1e6), (2.1e6, 2.1e6), (1e7, 3), (1e-300, 1), (None, 1), (1000, 2)]:
    t('chiSquareP', 'NUMchiSquareP', n(a), n(b)); t('chiSquareQ', 'NUMchiSquareQ', n(a), n(b)); t('incompleteGammaP', 'NUMincompleteGammaP', n(b), n(a))
probs = [1, 1e-10, 1e-3, 0.5, 0.05, 0.95, 0.999999, -0.1, 1.1, None]
for q in probs + reales(60, (0, 1)):
    for df in (R.uniform(1, 40), R.choice([1, 2, 5, 100, 0.5, 1000])):
        t('invChiSquareQ', 'NUMinvChiSquareQ', n(q), n(df))
        t('invStudentQ', 'NUMinvStudentQ', n(q), n(df))
        d2 = R.choice([1, 2.5, 7, 30, 200]); t('invFisherQ', 'NUMinvFisherQ', n(q), n(df), n(d2))
for x, df in pares(200, (-10, 10), (1, 60)) + [(0, 1), (0, 5), (1e10, 3), (-1e10, 3), (1, 0.5), (None, 3), (1e200, 2), (2, 1e6), (0.1, 1e10)]:
    t('studentP', 'NUMstudentP', n(x), n(df)); t('studentQ', 'NUMstudentQ', n(x), n(df))
for f, a, b in pares(250, (0, 10), (1, 50), (1, 50)) + pares(50, (0, 1), (1, 3), (1, 1000)) + [(0, 1, 1), (-1, 2, 2), (1, 0.5, 2), (1e300, 2, 2), (1e6, 100, 100), (1, 1e5, 1e5), (None, 1, 1)]:
    t('fisherP', 'NUMfisherP', n(f), n(a), n(b)); t('fisherQ', 'NUMfisherQ', n(f), n(a), n(b))
for _ in range(200):
    N = R.choice([1, 5, 20, 100, 1000]); k = R.randint(0, N); q = R.random(); a = [n(q), n(k), n(N)]
    t('binomialP', 'NUMbinomialP', *a); t('binomialQ', 'NUMbinomialQ', *a); t('invBinomialP', 'NUMinvBinomialP', *a); t('invBinomialQ', 'NUMinvBinomialQ', *a)
for a in [(0, 0, 5), (1, 5, 5), (0.5, -1, 5), (0.5, 6, 5), (2, 1, 5), (0.5, 2.5, 5.5), (None, 1, 2), (0.3, 3, 0), (0, 3, 5), (1, 3, 5)]:
    for f in ('binomialP', 'binomialQ', 'invBinomialP', 'invBinomialQ'): t(f, 'NUM' + f, *map(n, a))
for a, b, x in pares(250, (0.01, 50), (0.01, 50), (0, 1)) + pares(60, (100, 2000), (100, 2000), (0, 1)) + pares(40, (1e-5, 0.1), (0.5, 5), (0, 1)) + [(1, 1, 0), (1, 1, 1), (1e5, 1e5, 0.5), (3, 1e4, 1e-3), (2, 3, 1e-200)]:
    t('incompleteBeta', 'NUMincompleteBeta', n(a), n(b), n(x))
for a, b in pares(150, (0, 60), (0, 60)) + pares(80, (0, 2), (0, 2)) + pares(60, (0, 0.2), (0, 200)) + [(0, 1), (1, 0), (-1, 2), (-0.5, 0.7), (-1.5, -2.2), (1e5, 1e-5), (300, 400), (0.5, -1.5), (None, 1), (-2.5, 0.5), (1e10, 1e10)]:
    t('beta', 'NUMbeta', n(a), n(b)); t('beta2', 'NUMbeta2', n(a), n(b)); t('lnBeta', 'NUMlnBeta', n(a), n(b))
for k in list(range(0, 12)) + [20, 50, 149, 150, 200, 1000, 50000, -3]:
    for x in reales(6, (0, 3), (3, 8), (8, 50), (50, 720), (-20, 0)) + [0, 1e-9, 1e-300, 1e4, 1e8, 0.01, 2, 5, 3, 8, 711, None]:
        t('besselI', 'NUMbesselI', n(k), n(x)); t('besselK', 'NUMbesselK', n(k), n(x))
for a, b in [(10 ** R.uniform(-6, 2), R.uniform(0, 30)) for _ in range(200)] + [(0, 1), (1, -1), (None, 1), (1e-9, 3)]:
    t('soundPressureToPhon', 'NUMsoundPressureToPhon', n(a), n(b))
# --- estadística
tam = [0, 1, 2, 3, 5, 8, 13, 31, 63, 64, 65, 100, 127, 128, 200, 333, 700]
vecs = [vector(k, c) for c in range(6) for k in tam] + [vector(R.randint(2, 90), R.randint(0, 4)) for _ in range(60)] + [[1.7e308] * 3, [1.7e308, 1.7e308, -1.7e308], [1, 1e100, 1, -1e100], [0, 0], [-0.0], [5]]
indef = [[1, None, 3], [None], [None, None], [4, 2, None]]
def es3(x): return any(y and abs(y) > 1e300 for y in x)
for x in vecs + indef:
    for f in ('sum', 'mean', 'stdev'): t(f + ' #', 'NUM' + f, v(x)) if False else pon(T, f + ' (#)', 'NUM' + f, f'{f} ({v(x)[0]})', (v(x),))
    t('center', 'NUMcenterOfGravity', v(x))
    for f, g in (('min', 'NUMmin_u'), ('max', 'NUMmax_u'), ('min_removeUndefined', 'NUMmin_removeUndefined_u'), ('max_removeUndefined', 'NUMmax_removeUndefined_u')): t(f, g, v(x))
    if x and None not in x: t('min_e', 'NUMmin_e', v(x)); t('max_e', 'NUMmax_e', v(x)); t('sort#', 'sort_e_VEC', v(x))
    t('sort_removeUndefined#', 'sort_removeUndefined_VEC', v(x))
    t('blake3#', 'blake3_VEC', v(x)) if None not in x else 0
    t('softmax#', 'softmax_VEC', v(x)) if len(x) < 120 and None not in x else 0
    y = vector(len(x), R.randint(0, 4)) if None not in x else x
    t('inner', 'NUMinner', v(x), v(y)); t('correlation', 'NUMcorrelation', v(x), v(y))
    for q in (2, 1, 0, 3, 0.5, R.uniform(0.2, 5), -1, 1000): t('norm', 'NUMnorm', v(x), n(q))
    for q in (2, 0.5, 3, 0, 1, R.uniform(0, 4)): pon(T, 'v# ^ x', 'power_VEC', f'{v(x)[0]} ^ {n(q)[0]}' + ' + zero# (size (' + v(x)[0] + '))', (v(x), n(q))) if False else 0
    z = sorted(y for y in x if y is not None)
    for q in (0, 0.1, 0.5, 1, R.random(), -1, 2): t('quantile', 'NUMquantile', v(z), n(q))
    if len(x) < 70:
        for a in [(0, 0, 0), (1, 0, 1), (1, 1, 0), (0, 1, 1)]: t('peaks##', 'peaks_MAT', v(x), *map(n, a)) if None not in x else 0
# --- matrices
def matriz(a, b, c): return [vector(b, c) for _ in range(a)]
formas = [(1, 1), (1, 5), (5, 1), (2, 3), (3, 2), (4, 4), (7, 20), (20, 7), (1, 70), (70, 1), (12, 66)]
for a, b in formas:
    for c in range(5):
        x, y = matriz(a, b, c), matriz(b, 3, c); X, Y = m(x), m(y)
        for f in ('sum', 'mean', 'stdev'): pon(T, f + ' (##)', 'NUM' + f + '_MAT', f'{f} ({X[0]})', (X,))
        t('rowSums#', 'rowSums_VEC', X); t('columnSums#', 'columnSums_VEC', X); pon(T, 'blake3# (##)', 'blake3_VEC_MAT', f'blake3# ({X[0]})', (X,))
        for q in (1, 2, 3, 0.7): pon(T, 'norm (##)', 'NUMnorm_MAT', f'norm ({X[0]}, {q})', (X, n(q)))
        t('mul##', 'mul_MAT', X, Y); t('mul_fast##', 'mul_fast_MAT', X, Y); t('mul_metal##', 'mul_MAT', X, Y)
        w, z = v(vector(b, c)), v(vector(a, c))
        pon(T, 'mul# (##, #)', 'mul_VEC_mv', f'mul# ({X[0]}, {w[0]})', (X, w)); pon(T, 'mul# (#, ##)', 'mul_VEC_vm', f'mul# ({z[0]}, {X[0]})', (z, X))
        t('rowInners#', 'rowInners_VEC', X, m(matriz(a, b, c))); t('outer##', 'outer_MAT', z, w)
# --- sistemas (LAPACK)
EPS = 2.3e-16
def sis(nombre, rust, praat_args, *args): pon(T, nombre, rust, nombre.split(' ')[0] + ' (' + ', '.join(praat_args) + ')', args)
for a, b in [(1, 1), (2, 2), (3, 3), (4, 4), (5, 3), (7, 7), (9, 4), (20, 6), (30, 30), (3, 5), (2, 9), (60, 12), (6, 20)]:
    for c in (0, 0, 1, 2, 4):
        x, y = matriz(a, b, c), vector(a, c); X, Y = m(x), v(y)
        sis('solve#', 'solve_VEC', (X[0], Y[0]), X, Y, n(EPS * a))
        if a == b:
            Z = m(matriz(a, 3, c)); sis('solve##', 'solve_MAT', (X[0], Z[0]), X, Z, n(EPS * a * b))
        if a >= b:
            for al, de in ((0, 1), (1, 1), (0.1, 5), (100, 0.01)): al, de = n(al), n(de); sis('solveWeaklyConstrained#', 'solveWeaklyConstrainedLinearRegression_VEC', (X[0], Y[0], al[0], de[0]), X, Y, al, de)
        if c == 0:
            k, tol, z = n(R.choice([1, 20, 200])), n(R.choice([1e-3, 1e-10])), n(R.randint(1, b)); ini = v(vector(b, 0)); i = '0'
            sis('solveNonnegative#', 'solveNonnegativeLeastSquaresRegression_VEC', (X[0], Y[0], k[0], tol[0], i), X, Y, k, tol)
            sis('solveNonnegative# (con inicio)', 'VECsolveNonnegativeLeastSquaresRegression', (X[0], Y[0], ini[0], k[0], tol[0], i), X, Y, ini, k, tol)
            if b > a:
                sis('solveSparse#', 'solveSparse_IHT_VEC', (X[0], Y[0], z[0], k[0], tol[0], i), X, Y, z, k, tol)
                sis('solveSparse# (con inicio)', 'VECsolveSparse_IHT', (X[0], Y[0], ini[0], z[0], k[0], tol[0], i), X, Y, ini, z, k, tol)
# --- lo que no está en las fórmulas, pero sí en órdenes de menú
def con_objeto(nombre, preparacion, casos):
    if filtro and not re.search(filtro, nombre): return
    T.setdefault(nombre, []).append([('~' + preparacion, 'nada'), *casos, ('~Remove', 'nada')])
def tabs(*a): return '\t'.join(a)
for x, k, df, r in [(R.uniform(0.01, 9), R.randint(2, 12), R.choice([2, 3.5, 10, 60, 150, 900, 6000, 3e4]), R.randint(1, 3)) for _ in range(60)] + [(40, 3, 5, 1), (1e-9, 2, 2, 1), (2, 1, 5, 1), (2, 3, 1, 1)]:
    pon(T, 'Get TukeyQ', 'NUMtukeyQ', f'do ("Get TukeyQ...", {x!r}, {k}, {df}, {r})', (n(x), n(k), n(df), n(r)))
for x, k, df, r in [(R.uniform(0, 1), R.randint(2, 12), R.choice([2, 3.5, 10, 60, 150, 900]), R.randint(1, 2)) for _ in range(30)] + [(0, 3, 10, 1), (1, 3, 10, 1), (0.05, 1, 5, 1)]:
    pon(T, 'Get invTukeyQ', 'NUMinvTukeyQ', f'do ("Get invTukeyQ...", {x!r}, {k}, {df}, {r})', (n(x), n(k), n(df), n(r)))
for g in pares(60, (0.1, 10), (-3, 3), (-3, 15), (-15, 15)) + pares(30, (0.1, 5), (-1, 1), (-0.5, 0.5), (-0.5, 0.5)) + [(4, 0, 4, 0), (1, 0, 1, 0), (2, 0, 0, 0), (3, 1, -2, 0.1)]:
    pon(T, 'Get incomplete gamma', 'NUMincompleteGammaFunction', f'do$ ("Get incomplete gamma...", {", ".join(map(repr, g))})', tuple(map(n, g)))
def sonido(x): return f'x# = {v(x)[0]}\nCreate Sound from formula: "s", 1, 0, {len(x)}, 1, "x# [col]"'
for k in (2, 3, 5, 9, 30, 150, 400):
    x = vector(k, 0); X = v(x)[1]
    con_objeto('Get value at time', sonido(x), [(f'do ("Get value at time...", 1, {y!r}, "{f}")', tabs('NUM_interpolate_sinc', X, repr(y), str(d)))
        for y in [R.uniform(0, k) for _ in range(12)] + [0.5, 1.5, 1.0, k / 2, 0, k] for f, d in (('nearest', 0), ('linear', 1), ('cubic', 2), ('sinc70', 70), ('sinc700', 700))])
    con_objeto('Get maximum y Get time of maximum', sonido(x), [(f'string$ (do ("Get maximum...", 0, 0, "{f}")) + " " + string$ (do ("Get time of maximum...", 0, 0, "{f}"))', tabs('NUMimproveMaximum', X, str(d)))
        for f, d in (('none', 0), ('parabolic', 1), ('cubic', 2), ('sinc70', 3), ('sinc700', 4))])
for k in (2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 15, 16, 21, 30, 32, 60, 64, 77, 100, 101, 128, 210, 243, 256, 625):
    x = vector(k, k % 2)
    con_objeto('To Spectrum (FFTPACK)', sonido(x) + '\nh = selected ()\nTo Spectrum: "no"\ng = selected ()\nremoveObject: h\nselectObject: g\nr$ = ""\nm = do ("Get number of bins")\nfor i to m\na = Get real value in bin: i\nb = Get imaginary value in bin: i\nr$ = r$ + (if i > 1 then " " else "" fi) + string$ (a) + " " + string$ (b)\nendfor',
        [('r$', tabs('NUMfft_forward', v(x)[1]))])
for k in (1, 2, 3, 8, 31, 100):
    for c in (0, 1, 4):
        x = vector(k, c); q, it = R.choice([1.5, 1, 2.5]), R.choice([1, 5, 30])
        con_objeto('Report robust statistics', f'x# = {v(x)[0]}\nCreate Table with column names: "t", {k}, "a"\nfor i to {k}\nSet numeric value: i, "a", x# [i]\nendfor\nz$ = do$ ("Report robust statistics...", "a", {q}, 1e-6, {it})',
            [('string$ (extractNumber (z$, "Location: ")) + " " + string$ (extractNumber (z$, "Scale: "))', tabs('NUMstatistics_huber', v(x)[1], repr(q), '1e-6', str(it))),
             ('do ("Get median absolute deviation...", "a")', tabs('NUMmad', v(x)[1]))])
for a, b in ((1, 1), (2, 3), (5, 5), (9, 30), (30, 4)):
    for c in (0, 1):
        x = [[R.randint(0, 9) if c else R.random() for _ in range(b)] for _ in range(a)]
        con_objeto('ContingencyTable: Info (entropías)', f'x## = {m(x)[0]}\nCreate TableOfReal: "t", {a}, {b}\nh = selected ()\nfor i to {a}\nfor j to {b}\nSet value: i, j, x## [i, j]\nendfor\nendfor\nTo ContingencyTable\ng = selected ()\nremoveObject: h\nselectObject: g\nz$ = Info',
            [(' + " " + '.join(f'string$ (extractNumber (z$, "  {w}: "))' for w in ('Total', 'Y', 'X', 'Y given x', 'X given y', 'Dependency of y on x', 'Dependency of x on y', 'Symmetrical dependency')), tabs('NUMgetEntropies', m(x)[1]))])
for k in (1, 2, 3, 6, 12):
    for _ in range(4):
        g = matriz(k + 2, k, 1 if k < 3 else 0); q = [[sum(g[h][i] * g[h][j] for h in range(k + 2)) for j in range(k)] for i in range(k)]
        con_objeto('Get ln(determinant)', f'Create simple Covariance: "c", {v([q[i][j] for i in range(k) for j in range(i, k)])[0]}, {v([0] * k)[0]}, 100',
            [('do ("Get ln(determinant)")', tabs('NUMdeterminant_fromSymmetricMatrix', m(q)[1]))])
# --- series
for a in (0, 1, 7.9, 0.5, 300): t('to#', 'to_VEC', n(a))
for a, b in pares(60, (-20, 20), (-20, 40)) + [(1, 1), (5, 4), (0.5, 0.4)]: t('from_to#', 'from_to_VEC', n(a), n(b))
for a, b, c in pares(100, (-20, 20), (-20, 40), (0.1, 5)) + pares(40, (0, 40), (-40, 0), (-5, -0.1)) + [(0, 1, 0.1), (1, 0, 1), (3, 3, 1)]:
    t('from_to_by#', 'from_to_by_VEC', n(a), n(b), n(c)); t('between_by#', 'between_by_VEC', n(a), n(b), n(c))
for a, b in pares(60, (-20, 20), (-20, 40)):
    k = R.randint(2, 40); t('from_to_count#', 'from_to_count_VEC', n(a), n(b), n(k)); t('between_count#', 'between_count_VEC', n(a), n(b), n(R.randint(0, 40)))
# --- azar: cada tanda empieza con su semilla y sigue la misma sucesión
def tanda(nombre, semilla, casos):
    if filtro and not re.search(filtro, nombre): return
    lista = [(f'~random_initializeWithSeedUnsafelyButPredictably ({semilla})', f'semilla\t{semilla}')]
    for ru, args in casos: lista.append((nombre.split(' ')[0] + ' (' + ', '.join(a[0] for a in args) + ')', '\t'.join([ru, *(a[1] for a in args)])))
    T.setdefault(nombre, []).append(lista)
for sem in (1, 5489, 123456789, 0, 9007199254740991):
    tanda('randomUniform', sem, [('NUMrandomUniform', (n(R.uniform(-5, 0)), n(R.uniform(0, 5)))) for _ in range(400)])
    tanda('randomGauss', sem, [('NUMrandomGauss', (n(R.uniform(-5, 5)), n(R.uniform(0, 5)))) for _ in range(401)])
    tanda('randomInteger', sem, [('NUMrandomInteger', (n(R.randint(-9, 0)), n(R.choice([0, 5, 10 ** 15])))) for _ in range(200)])
    tanda('randomPoisson', sem, [('NUMrandomPoisson', (n(x),)) for x in reales(60, (0, 8), (8, 100), (100, 1e6)) + [-1, 0, None]])
    tanda('randomBernoulli', sem, [('NUMrandomBernoulli_real', (n(R.random()),)) for _ in range(60)])
    tanda('randomGamma', sem, [('NUMrandomGamma', (n(R.uniform(0.01, 5)), n(R.uniform(0.1, 5)))) for _ in range(150)])
    tanda('randomBinomial', sem, [('NUMrandomBinomial_real', (n(R.random()), n(R.choice([0, 1, 10, 30, 100, 1000, 10 ** 6])))) for _ in range(300)] + [('NUMrandomBinomial_real', (n(1.5), n(3)))])
    tanda('randomImax', sem, [('NUMrandomImax', (v([R.random() for _ in range(R.randint(1, 20))]),)) for _ in range(80)])
    tanda('shuffle#', sem, [('shuffle_VEC', (v(list(range(R.randint(0, 40)))),)) for _ in range(20)])
    tanda('shuffle$#', sem, [('shuffle_STRVEC', (sv([chr(97 + i) for i in range(R.randint(1, 20))]),)) for _ in range(20)])
# --- textos
piezas = ['a', 'b', 'c', 'A', 'B', 'Z', 'ab', 'hola', 'Hello', 'WORLD', '1', '23', '007', ' ', '  ', '_', '-', '.', ',', 'ñ', 'Ñ', 'é', 'É', 'ß', 'ẞ', 'İ', 'ı', 'ǆ', 'ǅ', 'σ', 'ς', 'Σ', 'æ', '漢字', '日本', '😀', '𝒳', 'ा', 'Ā', 'क', '\\', '\\ae', "\\'e", '\\sw', '"', '\n', '\t', '\u00a0', '\u3000', '\u0301', '%', '#', '^', '$', '/', '(', ')', '+', '{', '}']
def texto(k=8): return ''.join(R.choice(piezas) for _ in range(R.randint(0, k)))
def corto(): return R.choice(['', 'a', 'b', 'ab', 'A', 'ñ', 'Σ', ' ', 'l', 'hola', '\\', 'HOLA', 'σ', 'e'] + piezas[:12])
textos = ['', 'a', ' ', 'Hola Mundo', 'camelCaseString', 'snake_case_string', '__a__B', 'ABCdef', 'straße ǆ', 'one two  three', '1 2\n3 4', '\n\n1 2'] + [texto(R.choice([3, 8, 20])) for _ in range(250)]
for x in textos:
    X = s(x)
    for f in ('lowerCase', 'upperCase', 'lowerCamelCase', 'upperCamelCase', 'lowerSnakeCase', 'upperSnakeCase'): t(f + '$', f + '_STR', X)
    t('hash', 'NUMhashString', X); t('length', 'NUMlength', X); pon(T, 'blake3# ($)', 'blake3_VEC_STR', f'blake3# ({X[0]})', (X,))
    t('unicodeToBackslashTrigraphs$', 'Longchar_genericize', X); t('backslashTrigraphsToUnicode$', 'Longchar_nativize', X)
    t('hex$', 'hex_STR', X, extra_rust=('0',)); t('splitByWhitespace$#', 'splitByWhitespace_STRVEC', X)
    K = R.randint(1, 10 ** 9)
    if not filtro or re.search(filtro, 'hex$ con clave'): T.setdefault('hex$ con clave', []).append((f'hex$ ({X[0]}, {K})', f'hex_STR\t{X[1]}\t{K}')); T.setdefault('unhex$ con clave', []).append((f'unhex$ (hex$ ({X[0]}, {K}), {K})', f'hexunhex\t{X[1]}\t{K}'))
    T.setdefault('unhex$', []).append((f'unhex$ (hex$ ({X[0]}))', f'hexunhex\t{X[1]}\t0')) if not filtro or re.search(filtro, 'unhex$') else 0
    L = len(x)
    for k in (-1, 0, 1, R.randint(0, L + 2), L):
        t('left$', 'left_STR', X, n(k)); t('right$', 'right_STR', X, n(k)); t('mid$', 'mid_STR', X, n(k), n(R.randint(-1, L + 1)))
        if k >= 0: t('truncateLeft$', 'truncateLeft_STR', X, n(k)); t('truncateRight$', 'truncateRight_STR', X, n(k))
        w = R.randint(0, L + 9); q = s(R.choice(['.', 'ab', 'xyz', 'ñ—']))
        for f in ('padLeft', 'padRight', 'padOrTruncateLeft', 'padOrTruncateRight'): t(f + '$', f + '_STR', X, n(w), q)
    for _ in range(3):
        a, b = s(corto()), s(corto()); k = R.randint(0, 3)
        t('replace$', 'replace_STR', X, a, b, n(k))
        for f, g, c in (('startsWith', 'startsWith', 1), ('startsWith_caseInsensitive', 'startsWith', 0), ('endsWith', 'endsWith', 1), ('endsWith_caseInsensitive', 'endsWith', 0)): t(f, g, X, a, extra_rust=(str(c),))
        t('index_caseInsensitive', 'str32str_caseInsensitive', X, a)
        if a[1]: t('splitBy$#', 'splitBy_STRVEC', X, a)
numeros = ['1', '-2.5', '1e3', '50%', 'abc', '--undefined--', '3,4', '0x10', '.5', '1.7976931348623157e308', '+4', '- 3', '1e', '12abc', '7.', '１']
for _ in range(80):
    x = R.choice(['', ' ', '\t']).join('') + R.choice([' ', '  ', '\t', '\n']).join(R.choice(numeros) for _ in range(R.randint(0, 7)))
    pon(T, 'numbers#/readFile# (splitByWhitespace_VEC)', 'splitByWhitespace_VEC', f'numbers# (splitByWhitespace$# ({s(x)[0]}))', (s(x),))
nom = ['a', 'b', 'A', 'a1', 'a01', 'a2', 'a10', 'a9', 'A10', 'file 2', 'file 10', 'file 2b', '10', '9', '1.5', '1.10', 'é', 'z', 'ñ', '', ' ', '漢', '😀', 'x100y', 'x20y', '007', '7', 'Ab', 'aB', '\uffee', '𝒳']
for _ in range(120):
    xs = [R.choice(nom) for _ in range(R.randint(1, 30))]; X = sv(xs)
    t('sort$#', 'sort_STRVEC', X); t('sort_numberAware$#', 'sort_numberAware_STRVEC', X); t('horizontal$', 'horizontal_STR', X); t('vertical$', 'vertical_STR', X)
    q = s(R.choice(nom))
    for f, g in (('index', 'NUMfindFirst'), ('rindex', 'NUMfindLast'), ('index_caseInsensitive', 'NUMfindFirst_caseInsensitive'), ('rindex_caseInsensitive', 'NUMfindLast_caseInsensitive')):
        pon(T, f + ' ($#)', g, f'{f} ({X[0]}, {q[0]})', (X, q))
casa = str(aqui.parent).replace('\\', '/')
for x in (casa + '/src/*.rs', casa + '/src/n*', casa + '/src/*u*r*.rs', casa + '/*', casa, casa + '/SRC/N*.RS', casa + '/src/*NUM*', casa + '/zzz*', casa + '/src/*.rs*', casa + '/.*'):
    for f in ('fileNames', 'folderNames', 'fileNames_caseInsensitive', 'folderNames_caseInsensitive'): t(f + '$#', f + '_STRVEC', s(x))
# --- expresiones regulares
res = ['a', 'ab', 'a*', 'a+', 'a?', '[a-c]+', '[^a-c]', '^', '$', '^a', 'a$', '.', '.*', '(a|b)+', '(a)(b)?', '(ab|a)b*', '\\d+', '\\w+', '\\W', '\\s+', '\\S+', '\\l+', '\\L', '\\D', '<\\w', '\\w>', '\\<\\w+', '\\w+\\>', '\\bab', '\\B', 'a{2}', 'a{1,2}', 'a{2,}', 'a{,3}b', '(?i:HOLA)', '(?iñ)', '(?I:a)', '(?:ab)+', '(?=a)', 'a(?=b)', 'a(?!b)', '(?<=a)b', '(?<!a)b', '(?<=ab)c', '(.)\\1', '(a|b)\\1', '\\.', '\\$', '\\(', '[.$]', '[\\]]', '[]a]', '[^]a]', '[a-]', '[-a]', '\\x41', '\\0101', '\\n', '\\t', '[\\n\\t ]', '\\e', 'ñ', '[ñé]', '[à-ÿ]', 'Σ', '(?i:σ)', '漢.', '[漢-龥]+', '😀', 'x|y|z', '|a', 'a|', '(|a)b', '()', 'a*?', 'a+?', 'a??', '.*?b', 'a{1,3}?', '(?n:.*)', '(?N:.*)', '(?:a|ab)(?:c|bcd)', '\\y', '\\Y', '\\d{2,3}', '(\\w)(\\w)', '(?i:(a)B\\1)', '[[:alpha:]]', '[\\w]', '[^\\w]', '[\\d]', '\\a', '\\f', '\\v', '^$', '(^|a)b', 'l+', 'o\\b', '(?#nota)a', '((a)|b)*', '(a*)b', '(a+|b+)c', '[A-Za-z]+', '\\sH', '[^\\n]*']
sus = ['X', '', '&', '[&]', '\\1', '\\2\\1', '\\u&', '\\U&', '\\L&', '\\U\\1-\\2', '\\\\', '\\n', '\\t', '\\&', '\\x41', 'ñ', '\\', '\\q', '$', 'largo ' * 9 + '&']
frases = ['', 'a', 'aa', 'ab', 'abab', 'aaabbbccc', 'hola Hola HOLA', 'Hello, World! 123', 'one two  three', 'línea\ntwo\nthree', 'ñandú Ñu é', 'σΣς', '漢字かな', 'a.b$c(d)', '007 42', '😀a😀', '\tx\t', 'aXbXc', 'foo_bar baz', 'aab aab']
for r in res:
    for x in R.sample(frases, 8) + [texto(8) for _ in range(3)]:
        t('index_regex', 'index_regex', s(x), s(r), extra_rust=('0',)); t('rindex_regex', 'index_regex', s(x), s(r), extra_rust=('1',))
        for q in R.sample(sus, 2): t('replace_regex$', 'replace_regex_STR', s(x), s(r), s(q), n(R.choice([0, 0, 1, 2])))
malas = ['(?s:a)', '(?S:a)', '\\x{41}', '*', 'a**', 'a{2}{3}', 'a{3,2}', '(?<x)', '[b-a]', '(', ')', '[a', '(a*)*', '(a*){2,3}', 'a{99999}', '(?<=a*)b', '{', 'a\\1', '\\1', '(\\1a)', 'a\\', '[\\d-a]', '[\\q]', '\\0a', '\\x0z', '**', '\\q', '(?i', 'a{1', '(?=a', '[]', 'a{70000,}', '+a', '(?z:a)', '(?<=a{2,})b', '[[:foo:]]']
for r in malas: err('index_regex', 'index_regex', s('abcd'), s(r), extra_rust=('0',))
# --- errores
err('between_by#', 'between_by_VEC', n(1), n(2), n(0)); err('from_to_by#', 'from_to_by_VEC', n(1), n(2), n(0)); err('from_to_count#', 'from_to_count_VEC', n(1), n(2), n(1))
err('between_count#', 'between_count_VEC', n(1), n(2), n(-1)); err('sort#', 'sort_e_VEC', v([1, None])); err('to#', 'to_VEC', n(1e20)); err('from_to#', 'from_to_VEC', n(-1e30), n(1.5e30))
for x in ([], [1, None]): err('min_e', 'NUMmin_e', v(x)); err('max_e', 'NUMmax_e', v(x))
err('randomImax', 'NUMrandomImax', v([1, -1])); err('randomImax', 'NUMrandomImax', v([0, 0])); err('randomGamma', 'NUMrandomGamma', n(-1), n(1))
err('padLeft$', 'padLeft_STR', s('a'), n(3), s('')); err('padRight$', 'padRight_STR', s('a'), n(3), s('')); err('truncateLeft$', 'truncateLeft_STR', s('a'), n(-2)); err('truncateRight$', 'truncateRight_STR', s('a'), n(-3))
err('padOrTruncateLeft$', 'padOrTruncateLeft_STR', s('a'), n(-2), s('x')); err('padOrTruncateRight$', 'padOrTruncateRight_STR', s('a'), n(9), s(''))
for x in ('4', '4G', 'FF', 'ab', 'C3'): err('unhex$', 'unhex_STR', s(x), extra_rust=('0',))
err('fileNames$#', 'fileNames_STRVEC', s('Z:/no/hay/*.x')); err('folderNames$#', 'folderNames_STRVEC', s('Z:/no/hay'))

# --- ejecución
SV = {'splitByWhitespace$#', 'splitBy$#', 'sort$#', 'sort_numberAware$#', 'shuffle$#', 'fileNames$#', 'folderNames$#', 'fileNames_caseInsensitive$#', 'folderNames_caseInsensitive$#'}
def corre(orden):
    try: return subprocess.run(orden, capture_output=True, text=True, encoding='utf8', errors='replace', timeout=40)
    except subprocess.TimeoutExpired as e: return subprocess.CompletedProcess(orden, 1, (e.stdout or b'').decode('utf8', 'replace'), 'No acabó en 40 s')
def guion(codigos, d, nombre):
    f = pathlib.Path(d) / f'{nombre}.praat'
    f.write_text('writeInfo: ""\n' + codigos, encoding='utf8')
    r = corre([str(praat), '--run', '--utf8', '--no-pref-files', str(f)])
    return r.stdout.lstrip('\ufeff'), r.stderr
def linea(nombre, codigo, i):
    if codigo[0] == '~': return f'appendInfoLine: "@@{i}"\n{codigo[1:]}\nappendInfoLine: ""\n'
    if nombre in SV: return f'appendInfoLine: "@@{i}"\nz$# = {codigo}\nfor i to size (z$#)\nappendInfo: z$# [i], if i < size (z$#) then unicode$ (1) else "" fi\nendfor\nappendInfoLine: ""\n'
    return f'appendInfoLine: "@@{i}"\nappendInfoLine: {codigo}\n'
def bloques(t): return {int(a): b.rstrip('\n') for a, b in re.findall(r'^@@(\d+)\n(.*?)(?=^@@\d+$|\Z)', t, re.S | re.M)}
def rust(lineas, d, nombre):
    f = pathlib.Path(d) / f'{nombre}.txt'; f.write_text('\n'.join(lineas) + '\n', encoding='utf8', newline='\n')
    r = corre([str(exe), str(f)])
    return bloques(r.stdout), r.stderr
def cifras(x):
    try: return [math.nan if y == '--undefined--' else float(y) for y in x.split()]
    except ValueError: return None
def compara(nombre, casos, d, clave):
    casos = [c for grupo in casos for c in (grupo if isinstance(grupo, list) else [grupo])]
    a, ea = rust([r for _, r in casos], d, clave)
    # Lo que aquí es un error detendría el guion: va aparte, un caso por mensaje.
    fallan = {i: a[i] for i in a if a[i].startswith('ERROR ')}
    aparte = {m: casos[i] for i, m in fallan.items()}
    b, eb = guion(''.join(linea(nombre, c, i) for i, (c, _) in enumerate(casos) if i not in fallan), d, clave)
    b = bloques(b); malos = []; peor = 0
    for i, (c, r) in enumerate(casos):
        x, y = a.get(i), b.get(i)
        if x == y or i in fallan: continue
        fx, fy = cifras(x or ''), cifras(y or '')
        if x and y and fx and fy and len(fx) == len(fy):
            for p, q in zip(fx, fy):
                if p != q and not (math.isnan(p) and math.isnan(q)): peor = max(peor, abs(p - q) / abs(q) if q and not math.isnan(p - q) else math.inf)
        else: peor = math.inf
        malos.append((c, x, y))
    return nombre, sum(c[0] != '~' for c, _ in casos) - len(fallan), malos, peor, (ea[-300:] + eb[-600:]) if malos else '', list(aparte.values())
def compara_error(nombre, caso, d, clave):
    a, _ = rust([caso[1]], d, clave); b, e = guion(linea(nombre, caso[0], 0), d, clave)
    x = a.get(0, '')
    bien = x.startswith('ERROR ') and (x[6:] in e or not x[6:]) if 'Error' in e else x == bloques(b).get(0)
    return nombre, caso[0], x, (e or b).strip(), bien
def orden(casos): return sum(len(c[0]) for g in casos for c in (g if isinstance(g, list) else [g]))
if __name__ == '__main__':
    t0 = time.time(); total = iguales = 0
    with tempfile.TemporaryDirectory() as d, cf.ThreadPoolExecutor(4) as ex:
        f = [ex.submit(compara, k, c, d, f'f{i}') for i, (k, c) in enumerate(sorted(T.items(), key=lambda kc: -orden(kc[1])))]
        g = [ex.submit(compara_error, k, x, d, f'e{i}_{j}') for i, (k, c) in enumerate(E.items()) for j, x in enumerate(c)]
        for nombre, cuantos, malos, peor, aviso, aparte in sorted((x.result() for x in f), key=lambda r: r[0].lower()):
            g += [ex.submit(compara_error, nombre, x, d, f'a{len(g) + j}') for j, x in enumerate(aparte)]
            total += cuantos; iguales += cuantos - len(malos)
            print(f'{nombre:32} {cuantos:5}  ' + ('idénticos' if not malos else f'{len(malos)} DIFIEREN, máximo relativo {peor:.3g}'))
            for c, x, y in malos[:3 if not filtro else 25]: print(f'      {c[:300]}\n        aquí  {x!r:.400}\n        Praat {y!r:.400}')
            if malos and aviso: print('      ' + aviso.strip().replace('\n', '\n      '))
        malos = [x.result() for x in g]; bien = sum(x[4] for x in malos)
        for x in malos:
            if not x[4]: print(f'  error distinto: {x[1]}\n        aquí  {x[2]!r}\n        Praat {x[3][:300]!r}')
        print(f'Errores: {bien} de {len(malos)} iguales')
    print(f'{iguales} de {total} resultados idénticos en {len(T)} funciones; {time.time() - t0:.0f} s')
