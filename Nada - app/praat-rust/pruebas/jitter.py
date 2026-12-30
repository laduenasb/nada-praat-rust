"""Compara las medidas de PointProcess del port Rust con Praat.exe usando los mismos archivos."""
import collections, math, os, pathlib, random, subprocess, tempfile

p = pathlib.Path(__file__).resolve().parent
praat = p.parents[2] / 'Praat.exe'
target = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-praat'))
exe = target / 'release/examples/jitter.exe'
MEASURES = ['periodos', 'media', 'desviacion', 'local', 'local_absoluto', 'rap', 'ppq5', 'ddp']
RELATIVE = 1e-12
# La desviación típica de un tren regular es puro redondeo: ahí solo tiene sentido un margen absoluto (s).
ABSOLUTE = {'desviacion': 1e-16}


def train(periods, start=0.1):
    t = [start]
    for d in periods:
        t.append(t[-1] + d)
    return t


rng = random.Random(7004)
noisy = lambda n, period, spread: [period * (1 + rng.uniform(-spread, spread)) for _ in range(n)]
binary = [0, 1, 3, 4, 6, 7, 9, 10, 12]   # intervalos exactos de 1/128 y 1/64 s

# nombre: (inicio del dominio, final, pulsos)
trains = {f'{n}_pulsos': (0, 1, train([.01] * (n - 1)) if n else []) for n in range(8)}
trains |= {
    'regular': (0, 2, train([.005] * 200)),
    'alternante': (0, 1, train([.010, .011] * 20)),
    'irregular_leve': (0, 3, train(noisy(300, .005, .02))),
    'irregular_fuerte': (0, 3, train(noisy(300, .005, .35))),
    'deriva': (0, 3, train([.004 * 1.01 ** k for k in range(120)])),
    'escalon': (0, 1, train([.006] * 12 + [.009] * 12)),
    'pulsos_omitidos': (0, 3, train([d * (2 if k % 17 == 5 else 1) for k, d in enumerate(noisy(200, .005, .02))])),
    'silencios': (0, 5, train(noisy(30, .008, .03) + [.4] + noisy(2, .008, .03) + [.7] + noisy(40, .006, .03))),
    'solo_silencios': (0, 5, train([.5, .6, .5, .7, .5, .6])),
    'muy_cortos': (0, 1, train([5e-5, 6e-5, 5e-5, 7e-5, 5e-5, 6e-5])),
    'repetidos': (0, 1, [.1, .1, .11, .12, .12, .13, .14, .15, .16]),
    'coincidentes': (0, 1, [.5] * 7),
    'tiempo_lejano': (3600, 3602, train(noisy(200, .005, .02), 3600.1)),
    'dominio_negativo': (-1, 1, train(noisy(200, .005, .02), -.5)),
    'fuera_del_dominio': (.3, .6, train(noisy(200, .005, .02))),
    'binario': (0, 12 / 128, [k / 128 for k in binary]),
}
usual = (1e-4, .02, 1.3)
below, above = (lambda x: math.nextafter(x, 0)), (lambda x: math.nextafter(x, 9))
cases = []
for name, (xmin, xmax, t) in trains.items():
    def add(label, tmin=0, tmax=0, pmin=usual[0], pmax=usual[1], factor=usual[2]):
        cases.append((f'{name}/{label}', xmin, xmax, t, (tmin, tmax, pmin, pmax, factor)))
    add('habitual')
    add('sin_filtros', pmin=0, pmax=0)
    add('limites_iguales', pmin=.01, pmax=.01)
    add('limites_invertidos', pmin=.02, pmax=.001)
    add('factor_estricto', factor=1.001)
    add('factor_menor_que_1', factor=.5)
    add('factor_enorme', factor=1e300)
    add('periodo_maximo_amplio', pmax=1)
    add('ventana_invertida', tmin=.5, tmax=.2)
    add('ventana_ajena', tmin=xmax + 10, tmax=xmax + 11)
    if len(t) > 6:
        a, b = t[1], t[-2]
        add('ventana_en_pulsos', tmin=a, tmax=b)
        add('ventana_justo_dentro', tmin=math.nextafter(a, math.inf), tmax=math.nextafter(b, -math.inf))
        add('ventana_en_pulsos_sin_filtros', tmin=a, tmax=b, pmin=0, pmax=0)
        add('ventana_central', tmin=t[len(t) // 3] + 1e-4, tmax=t[2 * len(t) // 3] + 1e-4)
    if name == 'binario':
        lo, hi = 1 / 128, 1 / 64
        add('umbrales_exactos', pmin=lo, pmax=hi, factor=2)
        add('factor_justo_debajo', pmin=lo, pmax=hi, factor=below(2))
        add('maximo_justo_debajo', pmin=lo, pmax=below(hi), factor=2)
        add('minimo_justo_encima', pmin=above(lo), pmax=hi, factor=2)


def run(args):
    r = subprocess.run(args, capture_output=True, timeout=180)
    if r.returncode:
        raise RuntimeError(f'{args[0]}: ' + (r.stderr or r.stdout).decode('utf8', 'replace'))
    lines = [s.split() for s in r.stdout.decode('utf-8-sig').splitlines() if s.strip()]
    return [[None if v == '--undefined--' else float(v) for v in row] for row in lines]


with tempfile.TemporaryDirectory() as temp:
    folder = pathlib.Path(temp)
    table = folder / 'casos.tsv'
    rows = ['tmin\ttmax\tpmin\tpmax\tfactor']
    for i, (_, xmin, xmax, t, query) in enumerate(cases, 1):
        rows.append('\t'.join(map(repr, query)))
        body = ['File type = "ooTextFile"', 'Object class = "PointProcess"', '', *map(repr, [xmin, xmax, len(t), *t])]
        (folder / f'caso{i}.PointProcess').write_text('\n'.join(body) + '\n', encoding='utf-8')
    table.write_text('\n'.join(rows) + '\n', encoding='utf-8')
    original = run([praat, '--run', '--utf8', '--no-pref-files', p / 'jitter.praat', table])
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
            worst[measure] = max(worst[measure], error)
            ok = x == y if measure == 'periodos' else error <= max(RELATIVE * abs(x), ABSOLUTE.get(measure, 0))
        if not ok:
            failures.append(f'{label} {measure}: Praat {x}, Rust {y}')
print(f'{len(cases)} casos, {len(trains)} trenes de pulsos')
for measure in MEASURES:
    print(f'{measure}: {defined[measure]} definidos, {undefined[measure]} indefinidos en Praat, '
          f'diferencia absoluta maxima {worst[measure]:.3g}')
for line in failures:
    print('FALLO', line)
assert not failures, f'{len(failures)} diferencias'
# Una comparación que solo viera indefinidos, o que nunca los viera, no probaría nada.
for measure in MEASURES[1:]:
    assert defined[measure] and undefined[measure], measure
print('Coinciden todos los casos')
