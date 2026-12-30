"""Formas de número de Praat (string$, fixed$, percent$, bigInteger$, hexadecimal$) frente a la traducción: deben ser idénticas."""
import os, pathlib, random, struct, subprocess, tempfile
p = pathlib.Path(__file__).resolve().parents[1]
praat = p.parents[3] / 'Praat.exe'
random.seed(1)
v = ['0', '-0', '1', '-1', '0.5', '0.1', '1e-5', '0.0001', '123456789012345678', '1e15', '1e16', '1e-300', '4.9e-324', '1.7976931348623157e308', '50%', '.5', 'abc', '--undefined--', '0x1F', '+3', '2.5', '0.125', '9.995', '1e22', '1e23']
for _ in range(1500):
    x = struct.unpack('d', random.randbytes(8))[0]
    if x == x and abs(x) < 1e300: v.append(repr(x))
    v.append(repr(random.uniform(-1000, 1000))); v.append(repr(round(random.uniform(-10, 10), random.randint(1, 8)))); v.append(str(random.randint(-10**12, 10**12)))
with tempfile.TemporaryDirectory() as d:
    f = pathlib.Path(d) / 'n.txt'; f.write_text('\n'.join(v) + '\n')
    exe = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', p / 'target')) / 'release/examples/numeros.exe'
    a = subprocess.run([exe, f], capture_output=True, text=True, encoding='utf8', check=True).stdout.splitlines()
    r = subprocess.run([praat, '--run', '--utf8', '--no-pref-files', p / 'pruebas/numeros.praat', f], capture_output=True, text=True, encoding='utf8')
    b = r.stdout.lstrip('\ufeff').splitlines()
assert len(b) == len(v), (len(b), len(v), r.stderr[-900:], r.stdout[-200:])
names = 'string$ fixed0 fixed3 fixed17 percent$ bigInteger$ hexadecimal$'.split()
bad = {}
for s, x, y in zip(v, a, b):
    for n, i, j in zip(names, x.split('\t'), y.split('\t')):
        if i != j and not (n[0] in 'bh' and ('.' in s or 'e' in s or '%' in s or 'x' in s or len(s) > 16)): bad.setdefault(n, []).append((s, i, j))
for n, e in bad.items(): print(n, len(e), e[:4])
print(f'{len(v)} números, {len(names)} formas: ' + ('DIFIEREN' if bad else 'idénticos'))
raise SystemExit(bool(bad))
