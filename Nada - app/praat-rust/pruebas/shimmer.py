"""Compara las seis medidas shimmer del port Rust con Praat.exe usando los mismos archivos AmplitudeTier.

Antes: cargo build --release --example shimmer
"""
import collections, math, os, pathlib, random, subprocess, tempfile

p = pathlib.Path(__file__).resolve().parent
praat = p.parents[2] / 'Praat.exe'
target = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-praat'))
exe = target / 'release/examples/shimmer.exe'
MEASURES = ['puntos', 'local', 'local_dB', 'apq3', 'apq5', 'apq11', 'dda']
RELATIVE = 1e-12

rng = random.Random(7004)


def tier(amplitudes, periods=None, start=0.1):
    t = [start]
    for d in periods or [.01] * (len(amplitudes) - 1):
        t.append(t[-1] + d)
    return list(zip(t, amplitudes))


def noisy(n, centre, spread):
    return [centre * (1 + rng.uniform(-spread, spread)) for _ in range(n)]


binary = [0, 1, 3, 4, 6, 7, 9, 10, 12, 13, 15, 16, 18]   # intervalos exactos de 1/128 y 1/64 s
shuffled = tier(noisy(40, .2, .1))
rng.shuffle(shuffled)

tiers = {f'{n}_puntos': tier([.3] * n) if n else [] for n in range(14)}
tiers |= {
    'constante': tier([.3] * 100),
    'alternante': tier([1, 1.2] * 20),
    'irregular_leve': tier(noisy(300, .2, .05), noisy(299, .005, .02)),
    'irregular_fuerte': tier(noisy(300, .2, .6), noisy(299, .005, .02)),
    'periodos_dispersos': tier(noisy(300, .2, .05), noisy(299, .017, .3)),
    'crescendo': tier([.01 * 1.03 ** k for k in range(120)]),
    'escalon': tier([.1] * 15 + [.4] * 15),
    'silencios': tier(noisy(60, .2, .1), noisy(24, .008, .03) + [.4] + noisy(3, .008, .03) + [.7] + noisy(30, .006, .03)),
    'solo_silencios': tier(noisy(14, .2, .1), [.5] * 13),
    'ceros_intercalados': tier([0 if k % 14 == 13 else a for k, a in enumerate(noisy(80, .2, .1))]),
    'todo_ceros': tier([0] * 20),
    'negativas': tier([-a for a in noisy(60, .2, .1)]),
    'signo_mixto': tier([a * (-1 if k % 5 == 2 else 1) for k, a in enumerate(noisy(60, .2, .1))]),
    'media_cero': tier([1, -1] * 8 + [5]),
    'muy_pequenas': tier(noisy(40, 1e-150, .1)),
    'muy_grandes': tier(noisy(40, 1e150, .1)),
    'tiempo_lejano': tier(noisy(100, .2, .1), noisy(99, .005, .02), 3600.1),
    'desordenados': shuffled,
    'repetidos': [q for a in tier(noisy(30, .2, .1)) for q in (a, (a[0], a[1] * 1.3))],
    'binario': [(k / 128, 1 + i % 2) for i, k in enumerate(binary)],
}
below, above = (lambda x: math.nextafter(x, 0)), (lambda x: math.nextafter(x, 9))
cases = []
for name, points in tiers.items():
    def add(label, pmin=1e-4, pmax=.02, factor=1.6):
        cases.append((f'{name}/{label}', points, (pmin, pmax, factor)))
    add('habitual')
    add('sin_filtro_de_periodo', pmin=0, pmax=0)
    add('limites_iguales', pmin=.01, pmax=.01)
    add('limites_invertidos', pmin=.02, pmax=.001)
    add('factor_estricto', factor=1.05)
    add('factor_menor_que_1', factor=.5)
    add('factor_enorme', factor=1e300)
    add('sin_filtros', pmin=0, pmax=0, factor=1e300)
    add('periodo_maximo_amplio', pmax=1)
    if name == 'binario':
        lo, hi = 1 / 128, 1 / 64
        add('umbrales_exactos', pmin=lo, pmax=hi, factor=2)
        add('factor_justo_debajo', pmin=lo, pmax=hi, factor=below(2))
        add('maximo_justo_debajo', pmin=lo, pmax=below(hi), factor=2)
        add('minimo_justo_encima', pmin=above(lo), pmax=hi, factor=2)


def praat_text(points, long):
    """Un caso sí y otro no usa el formato largo, para probar los dos lectores."""
    xmin, xmax = min([0, *(t for t, _ in points)]), max([1, *(t for t, _ in points)])
    out = ['File type = "ooTextFile"', 'Object class = "AmplitudeTier"', '']
    if long:
        out += [f'xmin = {xmin!r} ', f'xmax = {xmax!r} ', f'points: size = {len(points)} ']
        for i, (t, a) in enumerate(points, 1):
            out += [f'points [{i}]:', f'    number = {t!r} ', f'    value = {a!r} ']
    else:
        out += map(repr, [xmin, xmax, len(points), *(v for point in points for v in point)])
    return '\n'.join(out) + '\n'


def run(args):
    r = subprocess.run(args, capture_output=True, timeout=180)
    if r.returncode:
        raise RuntimeError(f'{args[0]}: ' + (r.stderr or r.stdout).decode('utf8', 'replace'))
    lines = [s.split() for s in r.stdout.decode('utf-8-sig').splitlines() if s.strip()]
    return [[None if v == '--undefined--' else float(v) for v in row] for row in lines]


with tempfile.TemporaryDirectory() as temp:
    folder = pathlib.Path(temp)
    table = folder / 'casos.tsv'
    rows = ['pmin\tpmax\tfactor']
    for i, (_, points, query) in enumerate(cases, 1):
        rows.append('\t'.join(map(repr, query)))
        (folder / f'caso{i}.AmplitudeTier').write_text(praat_text(points, i % 2 == 0), encoding='utf-8')
    table.write_text('\n'.join(rows) + '\n', encoding='utf-8')
    original = run([praat, '--run', '--utf8', '--no-pref-files', p / 'shimmer.praat', table])
    port = run([exe, table])

assert len(original) == len(port) == len(cases), (len(original), len(port), len(cases))
worst = collections.Counter()
defined, undefined, failures = collections.Counter(), collections.Counter(), []
for (label, *_), a, b in zip(cases, original, port):
    assert len(a) == len(b) == len(MEASURES), (label, a, b)
    for measure, x, y in zip(MEASURES, a, b):
        if x is None or y is None:
            undefined[measure] += x is None
            ok = x is y
        else:
            defined[measure] += 1
            error = abs(x - y)
            if x:
                worst[measure] = max(worst[measure], error / abs(x))
            ok = x == y if measure == 'puntos' else error <= RELATIVE * abs(x)
        if not ok:
            failures.append(f'{label} {measure}: Praat {x}, Rust {y}')
print(f'{len(cases)} casos, {len(tiers)} series de amplitudes')
for measure in MEASURES:
    print(f'{measure}: {defined[measure]} definidos, {undefined[measure]} indefinidos en Praat, '
          f'diferencia relativa maxima {worst[measure]:.3g}')
for line in failures:
    print('FALLO', line)
assert not failures, f'{len(failures)} diferencias'
# Una comparación que solo viera indefinidos, o que nunca los viera, no probaría nada.
for measure in MEASURES[1:]:
    assert defined[measure] and undefined[measure], measure
print('Coinciden todos los casos')
