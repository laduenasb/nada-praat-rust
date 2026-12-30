# SPDX-License-Identifier: GPL-3.0-or-later
"""Archivos NIST de Polyphone (Shorten 1) sintéticos: mismas muestras, bit a bit, y mismos errores que Praat.exe.
Uso: python -B pruebas/polyphone.py   (antes: cargo build --release --offline --examples)"""
import collections, os, pathlib, random, re, struct, subprocess
aqui = pathlib.Path(__file__).resolve(); praat = aqui.parents[5] / 'Praat.exe'
exe = pathlib.Path(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/astra-audio')) / 'release/examples/polyphone.exe'
D = pathlib.Path('D:/Nada-pruebas/astra-audio/polyphone'); D.mkdir(parents=True, exist_ok=True)
t = (aqui.parents[1] / 'src/polyphone.rs').read_text(encoding='utf8'); t = t[t.index('SHIFT'):t.index('struct Bits')]
num = [int(x) for x in re.findall(r'-?\d+', re.sub(r'//.*', '', t[t.index('=') + 1:]))]; assert len(num) == 12 * 256, len(num)
VALE = [[v - 128 for v in range(256) if num[b * 256 + v] >= 0] for b in range(12)]
directo = lambda x, n: '0' * (x >> n) + '1' + (format(x & (1 << n) - 1, f'0{n}b') if n else '')
def indirecto(x): n = x.bit_length(); return directo(n, 2) + directo(x, n)
def signo(v, n): return directo((~v << 1 | 1) if v < 0 else v << 1, n + 1)
def archivo(bloques, fin='4', cab=(7, 1, 256, 0, 0, 0), magia=b'ajkg', version=1, cuenta=None, corta=None, canales=1, base='POLYPHONE-NL'):
    """bloques: (orden, dato): 'b' desplazamiento, 't' tamaño, 0-3 diferencias con sus valores."""
    s = ''.join(map(indirecto, cab)); h = [0, 0, 0]; n = 0
    for o, d in bloques:
        if o == 'b': s += directo(6, 2) + directo(d, 2)
        elif o == 't': s += directo(5, 2) + indirecto(d)
        elif o == 'x': s += directo(d, 2)
        else:
            r = []
            for v in d: a, b, c = h[-1], h[-2], h[-3]; r.append(v - (0, a, 2 * a - b, 3 * (a - b) + c)[o]); h.append(v)
            m = min(12, max(0, max(abs(x) for x in r).bit_length() - 1)); s += directo(o, 2) + directo(m, 3) + ''.join(signo(x, m) for x in r); n += len(d)
    s += directo(int(fin), 2) if fin else ''; s += '0' * (-len(s) % 8)
    b = magia + bytes([version]) + bytes(int(s[i:i + 8], 2) for i in range(0, len(s), 8))
    k = n if cuenta is None else cuenta
    c = f'NIST_1A\n   1024\nsample_count -i {k}\nsample_n_bytes -i 1\nchannel_count -i {canales}\nsample_rate -i 8000\ndatabase_id -s{len(base)} {base}\nsample_coding -s26 alaw,embedded-shorten-v1.09\nend_head\n'
    return (c.encode().ljust(1024, b' ') + b)[:corta], canales, k
R = random.Random(5); F = {}
def paseo(b, n):
    v = VALE[b - 1]; i = len(v) // 2; r = []
    for _ in range(n): i = min(len(v) - 1, max(0, i + R.randint(-4, 4))); r.append(v[i])
    return r
for b in range(1, 13):
    for o in range(4): F[f'b{b}o{o}'] = archivo([('b', b), (o, paseo(b, 256)), (o, [R.choice(VALE[b - 1]) for _ in range(256)]), (3 - o, paseo(b, 256))])
F['fin'] = archivo([('b', 2), (1, paseo(2, 256)), ('t', 77), (2, paseo(2, 77)), ('b', 3), (0, paseo(3, 77)), ('t', 1), (3, paseo(3, 1))])
F['todos'] = archivo([('b', 1), (0, [v - 128 for v in range(256)][:256] if len(VALE[0]) == 256 else (VALE[0] * 2)[:256])])
u = [('b', 2), (1, paseo(2, 256))]
F |= {'magia1': archivo(u, magia=b'xjkg'), 'magia4': archivo(u, magia=b'ajkz'), 'version': archivo(u, version=2), 'tipo': archivo(u, cab=(5, 1, 256, 0, 0, 0)), 'canal2': archivo(u, cab=(7, 2, 256, 0, 0, 0)),
      'bloque': archivo(u, cab=(7, 1, 128, 0, 0, 0)), 'lpc': archivo(u, cab=(7, 1, 256, 3, 0, 0)), 'dummy1': archivo(u, cab=(7, 1, 256, 0, 1, 0)), 'dummy2': archivo(u, cab=(7, 1, 256, 0, 0, 9)),
      'sinb': archivo(u[1:]), 'b13': archivo([('b', 13)] + u), 'crece': archivo(u + [('t', 300)]), 'orden7': archivo(u + [('x', 7)]), 'corto': archivo(u, corta=1100), 'cabeza': archivo(u, corta=1027), 'menos': archivo(u, cuenta=300),
      'alto': archivo([('b', 2), (0, [0] * 255 + [140])]), 'bajo': archivo([('b', 2), (0, [0] * 255 + [-129])]), 'grande': archivo([('b', 9), (0, [0] * 255 + [127])]), 'estereo': archivo(u, canales=2)}   # con otra database_id lo rechaza Sound_files.cpp:86, antes de llegar aquí
C = collections.Counter(); malos = []
def corre(o): return subprocess.run(o, capture_output=True, timeout=60, stdin=subprocess.DEVNULL)
for n, (b, ca, k) in F.items():
    f = D / f'{n}.wav'; f.write_bytes(b); g = D / f'{n}.praat'
    g.write_text(f'Read from file: "{f.as_posix()}"\nn = Get number of samples\nwriteInfoLine: n\nfor i to n\nv = Get value at sample number: 1, i\nappendInfoLine: v\nendfor\n', encoding='utf8')
    p = corre([str(praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(g)]); r = corre([str(exe), str(f), '1024', str(ca), str(k)])
    if p.returncode == 0 and r.returncode == 0:
        a = p.stdout.decode().split()[1:]; z = [struct.unpack('>d', bytes.fromhex(x))[0] for x in r.stdout.decode().split()]
        ok = len(a) == len(z) and all(float(x) == y for x, y in zip(a, z)); C['iguales' if ok else 'DISTINTOS'] += 1; C['muestras'] += len(z) * ok
    else:
        e = p.stderr.decode('utf8', 'replace').replace('\r', ''); m = r.stderr.decode('utf8', 'replace').strip().split('\n')
        ok = p.returncode and r.returncode and e and all(x in e for x in m); C['errores iguales' if ok else 'cierres de Praat' if p.returncode and not e else 'DISTINTOS'] += 1
    if not ok: malos.append((n, p.returncode, p.stderr.decode('utf8', 'replace')[:330], r.returncode, r.stderr.decode('utf8', 'replace')[:200]))
for x in malos: print(x)
print(dict(C))
