"""Compara con Praat.exe altura, pulsos, jitter, shimmer, armonicidad, formantes, espectro y CPPS.

python pruebas/todo.py            ocho segundos de cuatro audios del banco sintético
python pruebas/todo.py CARPETA    todos los WAV PCM de 16 bits de esa carpeta
Exige los mismos cuadros, los mismos cuadros sordos, los mismos pulsos y una diferencia bajo el límite de cada medida.
"""
import json, math, os, pathlib, subprocess, sys, tempfile, wave
from concurrent.futures import ThreadPoolExecutor

p = pathlib.Path(__file__).resolve().parent
root = p.parents[2]
target = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-praat'))
SERIES = 'pitch_ac pitch_cc pitch_acf pitch_ccf pitch_shs pitch_shs2 pitch_spinet intensidad formantes hnr_cc hnr_ac'.split()
FIELDS = {'jitter': 'local local_abs rap ppq5 ddp', 'shimmer': 'local local_db apq3 apq5 apq11 dda',
          'espectro': 'cog sd skew kurt', 'cpps': 'robusto cuadrados siegel'}
# Límite absoluto en Hz, dB o segundos; el de los escalares es relativo.
LIMIT = {'pitch': 1e-3, 'formantes': .5, 'intensidad': 1e-9, 'hnr': 1e-6, 'pulsos': 1e-9, 'escalar': 1e-8,
         # En silencio digital el cepstro es el logaritmo del ruido de redondeo, que no es reproducible.
         'cpps': 1e-4}


def number(s):
    return None if s.startswith('--undefined') else float(s)


def praat(wav):
    r = subprocess.run([root / 'Praat.exe', '--run', '--utf8', '--no-pref-files', p / 'todo.praat', wav], capture_output=True, timeout=60)
    if r.returncode:
        raise RuntimeError((r.stderr or r.stdout).decode('utf8', 'replace'))
    data = {}
    for line in r.stdout.decode('utf-8-sig').splitlines():
        if not line.strip():
            continue
        key, *args = line.split()
        if key in SERIES:
            rows = []
            data[key] = {'t0': float(args[0]), 'dt': float(args[1]), 'f' if key == 'formantes' else 'v': rows}
        elif key == 'pulsos':
            data[key] = rows = []
        elif key == 'F':
            v = list(map(number, args))
            rows.append(list(zip(v[::2], v[1::2])))
        elif key in FIELDS:
            data[key] = dict(zip(FIELDS[key].split(), map(number, args)))
        else:
            rows.append(number(key))
    return data


def rust(wav, out):
    subprocess.run([target / 'release/examples/todo.exe', wav, out], check=True, capture_output=True, timeout=60)
    return json.loads(out.read_text(encoding='utf8'))


def compare(a, b):
    """Diferencias por medida y lista de desacuerdos estructurales."""
    diff, bad = {}, []

    def add(name, x, y, relative=False):
        if (x is None) != (y is None):
            bad.append(f'{name}: {x} frente a {y}')
        elif x is not None:
            d = abs(x - y)
            diff.setdefault(name, []).append(d / abs(x) if relative and x else d)

    for k in SERIES:
        x, y = a[k], b[k]
        if abs(x['t0'] - y['t0']) > 1e-12 or abs(x['dt'] - y['dt']) > 1e-12:
            bad.append(f'{k}: malla distinta')
        u, v = (x['f'], y['f']) if k == 'formantes' else (x['v'], y['v'])
        if len(u) != len(v):
            bad.append(f'{k}: {len(u)} cuadros frente a {len(v)}')
        for m, n in zip(u, v):
            if k != 'formantes':
                add(k, m, n)
            elif len(m) != len(n):
                bad.append('formantes: número distinto en un cuadro')
            else:
                for i, (f, g) in enumerate(zip(m, n), 1):
                    add(f'formantes F{i}', f[0], g[0])
                    add(f'formantes B{i}', f[1], g[1])
    if len(a['pulsos']) != len(b['pulsos']):
        bad.append(f"pulsos: {len(a['pulsos'])} frente a {len(b['pulsos'])}")
    for x, y in zip(a['pulsos'], b['pulsos']):
        add('pulsos', x, y)
    for k, names in FIELDS.items():
        for n in names.split():
            add(f'{k} {n}', a[k][n], b[k][n], True)
    return diff, bad


def limit(name):
    return next((v for k, v in LIMIT.items() if name.startswith(k)), LIMIT['escalar'])


with tempfile.TemporaryDirectory() as temp:
    temp = pathlib.Path(temp)
    if len(sys.argv) > 1:
        files = sorted(pathlib.Path(sys.argv[1]).glob('*.wav'))
    else:
        files = []
        for f in sorted((root / 'Laboratorio/Nada-ragas/banco-sintetico').glob('*.wav'))[::3][:4]:
            with wave.open(str(f)) as w:
                assert w.getsampwidth() == 2, f
                channels, fs, body = w.getnchannels(), w.getframerate(), w.readframes(8 * w.getframerate())
            with wave.open(str(temp / f.name), 'wb') as w:
                w.setnchannels(channels), w.setsampwidth(2), w.setframerate(fs), w.writeframes(body)
            files.append(temp / f.name)
    assert files, 'No hay audios'
    # Tres a la vez: el port ya reparte cada medida entre los núcleos.
    with ThreadPoolExecutor(3) as pool:
        results = list(pool.map(lambda f: compare(praat(f), rust(f, temp / (f.stem + '.json'))), files))

total, failures = {}, []
for f, (diff, bad) in zip(files, results):
    failures += [f'{f.name}: {x}' for x in bad]
    for name, v in diff.items():
        total.setdefault(name, []).extend(v)
        if max(v) > limit(name):
            failures.append(f'{f.name}: {name} difiere {max(v):.3g}')
print(f'{len(files)} audios. Diferencias con Praat; las de jitter, shimmer, espectro y cpps son relativas.')
print(f'{"medida":<20}{"valores":>9}{"mediana":>11}{"p99":>11}{"maxima":>11}')
for name, v in total.items():
    v.sort()
    print(f'{name:<20}{len(v):>9}{v[len(v) // 2]:>11.2g}{v[math.ceil(.99 * len(v)) - 1]:>11.2g}{v[-1]:>11.2g}')
for x in failures[:40]:
    print('FALLO', x)
assert not failures, f'{len(failures)} desacuerdos'
print('Mismos cuadros, mismos sordos y mismos pulsos en todos los audios')
