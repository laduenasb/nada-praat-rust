"""Compara PitchTier: To PointProcess del port Rust con Praat.exe, y hace que Praat lea lo exportado por Rust."""
import math, os, pathlib, random, subprocess, tempfile

p = pathlib.Path(__file__).resolve().parent
praat = p.parents[2] / 'Praat.exe'
target = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-praat'))
exe = target / 'release/examples/pitchtier.exe'
TOLERANCE = 1e-12   # segundos; relativa si el tiempo supera 1 s

rng = random.Random(7004)
vibrato = [(k / 100, 220 * 2 ** (.5 / 12 * math.sin(2 * math.pi * 5.5 * k / 100))) for k in range(201)]
meend = [(k / 50, 146.8 * 2 ** (7 / 12 * (1 - math.cos(math.pi * k / 50)) / 2)) for k in range(51)]

# nombre: (inicio del dominio, final, puntos en el orden en que se añaden)
cases = {
    'vacia': (0, 1, []),
    'un_punto': (0, 1, [(.4, 220)]),
    'constante_binaria': (0, 1, [(0, 128), (1, 128)]),
    'constante': (0, 2, [(0, 261.63), (2, 261.63)]),
    'ascendente': (0, 1, [(0, 100), (1, 200)]),
    'descendente': (0, 1, [(0, 400), (1, 80)]),
    'extrapolacion': (0, 1, [(.3, 150), (.6, 300)]),
    'desde_cero': (0, 1, [(0, 0), (1, 300)]),
    'hasta_cero': (0, 1, [(0, 300), (1, 0)]),
    'hueco_a_cero': (0, 1, [(.2, 200), (.4, 0), (.6, 0), (.8, 200)]),
    'todo_cero': (0, 1, [(0, 0), (1, 0)]),
    'sin_llegar_a_un_ciclo': (0, 1, [(0, .4)]),
    'pulso_en_el_final': (0, 1, [(0, .5)]),
    'pocos_ciclos': (0, 10, [(1, .7), (8, 1.3)]),
    'desordenada': (0, 1, [(.9, 300), (.1, 100), (.5, 250), (.3, 120)]),
    'tiempos_repetidos': (0, 1, [(0, 100), (1, 200), (.5, 150), (.5, 900), (0, 700), (1, 50)]),
    'escalon': (0, 1, [(.5, 100), (math.nextafter(.5, 1), 300)]),
    'puntos_fuera': (0, 1, [(-.5, 100), (.5, 170), (1.5, 230)]),
    'todos_antes': (0, 1, [(-2, 90), (-1, 130)]),
    'todos_despues': (0, 1, [(2, 90), (3, 130)]),
    'dominio_negativo': (-1.5, .5, [(-1.2, 180), (.1, 240)]),
    'tiempo_lejano': (3600, 3602, [(3600.2, 180), (3601.7, 240)]),
    'frecuencias_negativas': (0, 1, [(0, 200), (.4, -100), (1, 250)]),
    'aguda': (0, .5, [(0, 4000), (.5, 8000)]),
    'vibrato': (0, 2, vibrato),
    'meend': (0, 1, meend),
}
for i in range(30):
    xmin = rng.uniform(-2, 2)
    xmax = xmin + rng.uniform(.2, 3)
    cases[f'azar_{i}'] = (xmin, xmax, [(rng.uniform(xmin, xmax), rng.uniform(50, 600)) for _ in range(rng.randint(1, 40))])


def run(args):
    r = subprocess.run(args, capture_output=True, timeout=180)
    if r.returncode:
        raise RuntimeError(f'{args[0]}: ' + (r.stderr or r.stdout).decode('utf8', 'replace'))
    return [list(map(float, s.split())) for s in r.stdout.decode('utf-8-sig').splitlines() if s.strip()]


with tempfile.TemporaryDirectory() as temp:
    folder = pathlib.Path(temp)
    table = folder / 'casos.tsv'
    write = lambda path, rows: path.write_text('\n'.join('\t'.join(map(str, r)) for r in rows) + '\n', encoding='utf-8')
    write(table, [('xmin', 'xmax', 'n')] + [(a, b, len(points)) for a, b, points in cases.values()])
    write(folder / 'puntos.tsv', [('t', 'hz')] + [q for *_, points in cases.values() for q in points])
    port = run([exe, table])   # primero Rust, que deja los archivos exportados
    both = run([praat, '--run', '--utf8', '--no-pref-files', p / 'pitchtier.praat', table])

original, reread = both[::2], both[1::2]
assert len(port) == len(original) == len(reread) == len(cases), (len(port), len(original), len(reread), len(cases))
failures, total, equal, worst = [], 0, 0, 0
for name, a, b, c in zip(cases, original, port, reread):
    assert len(a) == a[2] + 3 and len(b) == b[2] + 3, name
    if c != b:
        failures.append(f'{name}: Praat no recupera los mismos valores del archivo exportado')
    if a[:3] != b[:3]:
        failures.append(f'{name}: dominio y numero de pulsos, Praat {a[:3]}, Rust {b[:3]}')
        continue
    errors = [abs(x - y) for x, y in zip(a[3:], b[3:])]
    total += len(errors)
    equal += errors.count(0)
    top = max(errors, default=0)
    worst = max(worst, top)
    if any(e > TOLERANCE * max(1, abs(x)) for e, x in zip(errors, a[3:])):
        failures.append(f'{name}: diferencia de {top:.3g} s')
    print(f'{name}: {len(errors)} pulsos, diferencia maxima {top:.3g} s')
print(f'{len(cases)} casos, {total} pulsos, {equal} identicos, diferencia absoluta maxima {worst:.3g} s')
for line in failures:
    print('FALLO', line)
assert not failures, f'{len(failures)} diferencias'
# Una comparación de listas vacías no probaría nada.
assert total > 5000 and original[list(cases).index('constante_binaria')][2] == 128
print('Coinciden todos los casos dentro de la tolerancia')
