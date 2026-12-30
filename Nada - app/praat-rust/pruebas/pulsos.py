"""Compara PointProcess_to_PitchTier del port Rust con Praat.exe usando los mismos archivos.

Cada operación del original es una sola operación f64, sin acumulación: se exige igualdad exacta.
También comprueba que Praat lea sin cambios el PitchTier que exporta Rust.
"""
import math, os, pathlib, random, subprocess, tempfile

p = pathlib.Path(__file__).resolve().parent
praat = p.parents[2] / 'Praat.exe'
target = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-praat'))
exe = target / 'release/examples/pulsos.exe'


def train(periods, start=0.1):
    t = [start]
    for d in periods:
        t.append(t[-1] + d)
    return t


rng = random.Random(7004)
noisy = lambda n, period, spread: [period * (1 + rng.uniform(-spread, spread)) for _ in range(n)]

# nombre: (inicio del dominio, final, pulsos)
trains = {f'{n}_pulsos': (0, 1, train([.01] * (n - 1)) if n else []) for n in range(4)}
trains |= {
    'regular': (0, 2, train([.005] * 200)),
    'irregular': (0, 3, train(noisy(300, .005, .35))),
    'deriva': (0, 4, train([.004 * 1.02 ** k for k in range(120)])),
    'silencios': (0, 5, train(noisy(30, .008, .03) + [.4] + noisy(2, .008, .03) + [.7] + noisy(40, .006, .03))),
    'solo_silencios': (0, 5, train([.5, .6, .5, .7])),
    'muy_cortos': (0, 1, train([5e-5, 6e-7, 5e-9, 7e-12])),
    'repetidos': (0, 1, [.1, .1, .11, .12, .12, .12, .13, .14]),
    'coincidentes': (0, 1, [.5] * 7),
    'contiguos': (0, 2, [1, math.nextafter(1, 2), math.nextafter(math.nextafter(1, 2), 2), 1.01]),
    'tiempo_lejano': (3600, 3602, train(noisy(200, .005, .02), 3600.1)),
    'dominio_negativo': (-1, 1, train(noisy(200, .005, .02), -.5)),
    'fuera_del_dominio': (.3, .6, train(noisy(200, .005, .02))),
    'binario': (0, 12 / 128, [k / 128 for k in [0, 1, 3, 4, 6, 7, 9, 10, 12]]),
}
cases = []
for name, (xmin, xmax, t) in trains.items():
    limits = {'habitual': .02, 'estricto': .005, 'amplio': 1.0, 'minimo': 1e-6}
    if name == 'binario':
        limits |= {'umbral_exacto': 1 / 64, 'justo_debajo': math.nextafter(1 / 64, 0), 'umbral_corto': 1 / 128}
    cases += [(f'{name}/{label}', xmin, xmax, t, limit) for label, limit in limits.items()]


def run(args):
    r = subprocess.run(args, capture_output=True, timeout=180)
    if r.returncode:
        raise RuntimeError(f'{args[0]}: ' + (r.stderr or r.stdout).decode('utf8', 'replace'))
    return [s.split() for s in r.stdout.decode('utf-8-sig').splitlines() if s.strip()]


def number(s):
    return math.inf if s.startswith(('1.#INF', '--undefined')) else float(s)   # Praat escribe así una altura infinita


def points(path):
    return [tuple(map(number, s.split())) for s in path.read_text(encoding='utf-8').splitlines() if s.strip()]


failures, total, infinite, empty, discarded = [], 0, 0, 0, 0
with tempfile.TemporaryDirectory() as temp:
    folder = pathlib.Path(temp)
    table = folder / 'casos.tsv'
    rows = ['caso\tmaximo']
    for i, (_, xmin, xmax, t, limit) in enumerate(cases, 1):
        rows.append(f'{i}\t{limit!r}')
        body = ['File type = "ooTextFile"', 'Object class = "PointProcess"', '', *map(repr, [xmin, xmax, len(t), *t])]
        (folder / f'caso{i}.PointProcess').write_text('\n'.join(body) + '\n', encoding='utf-8')
    table.write_text('\n'.join(rows) + '\n', encoding='utf-8')
    run([exe, table])   # primero Rust: Praat relee su exportación
    domains, printed = [], {'praat': {}, 'leido': {}}
    for kind, *rest in run([praat, '--run', '--utf8', '--no-pref-files', p / 'pulsos.praat', table]):
        if kind == 'dominio':
            domains.append(rest)
        else:
            printed[kind].setdefault(int(rest[0]), []).append((number(rest[1]), number(rest[2])))
    assert len(domains) == len(cases), (len(domains), len(cases))
    for i, ((label, xmin, xmax, t, _), domain) in enumerate(zip(cases, domains), 1):
        original, read = (printed[kind].get(i, []) for kind in ('praat', 'leido'))
        port = points(folder / f'rust{i}.txt')
        total += len(original)
        infinite += sum(math.isinf(v) for _, v in original)
        empty += not original
        discarded += max(0, len(t) - 1) - len(original)
        if original != port:
            first = next((k for k, (a, b) in enumerate(zip(original, port), 1) if a != b), 'longitud')
            failures.append(f'{label}: Praat {len(original)} puntos, Rust {len(port)}; primera diferencia: {first}')
        if read != [q for q in original if math.isfinite(q[1])]:
            failures.append(f'{label}: Praat no recupera los puntos finitos del archivo exportado')
        if list(map(float, domain)) != [xmin, xmax, xmin, xmax]:
            failures.append(f'{label}: dominio {domain}')

print(f'{len(cases)} casos, {len(trains)} trenes de pulsos, {total} puntos')
print(f'{infinite} alturas infinitas, {empty} resultados vacios, {discarded} intervalos sin punto')
for line in failures:
    print('FALLO', line)
assert not failures, f'{len(failures)} diferencias'
# Sin puntos, infinitos, vacíos y descartes la comparación no probaría los filtros.
assert total and infinite and empty and discarded
print('Coinciden exactamente todos los casos')
