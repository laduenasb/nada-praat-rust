# SPDX-License-Identifier: GPL-3.0-or-later
"""Láminas con lo que dibuja cada orden, para mirarlas: python pruebas/laminas.py carpeta [regex…]. Necesita numpy. No comprueba nada."""
import os, re, struct, subprocess, sys, zlib
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import dibuja as D
G = D.G
def lee(p):
    b = p.read_bytes(); i = 8; d = b''
    while i < len(b):
        n, t = struct.unpack('>I4s', b[i:i + 8])
        if t == b'IHDR': w, h, _, tipo = struct.unpack('>IIBB', b[i + 8:i + 18])
        if t == b'IDAT': d += b[i + 8:i + 8 + n]
        i += 12 + n
    return np.frombuffer(zlib.decompress(d), np.uint8).reshape(h, -1)[:, 1:].reshape(h, w, -1)[:, :, :3]
def pon(p, a):
    h, w, _ = a.shape; c = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    p.write_bytes(b'\x89PNG\r\n\x1a\n' + c(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + c(b'IDAT', zlib.compress(np.concatenate([np.zeros((h, 1), np.uint8), a.reshape(h, -1)], 1).tobytes())) + c(b'IEND', b''))
def una(x):
    n, a, js, g, k = x; p = G.tmp / f'lamina{k}.praat'; q = sal / f'{k}.png'; q.unlink(missing_ok=True)
    p.write_text(g, encoding='utf8'); r = subprocess.run([G.nuestro, str(p)], capture_output=True, timeout=60, env={**os.environ, 'PRAAT_PNG': str(q)}, cwd=G.tmp)
    if not q.exists(): return n, None
    m = lee(q); f = 4; m = m[:m.shape[0] // f * f, :m.shape[1] // f * f].reshape(m.shape[0] // f, f, m.shape[1] // f, f, 3).mean((1, 3)).astype(np.uint8); q.unlink(); p.unlink()
    if r.stderr: n += '   ' + r.stderr.decode('utf8', 'replace').split('\n')[0].strip()
    elif (m < 200).sum() < 30: n += '   (en blanco)'
    return n, m
if __name__ == '__main__':
    import pathlib
    sal = pathlib.Path(sys.argv[1]); sal.mkdir(exist_ok=True); F, A, M, E = G.lee(); T = set(re.findall(r't\.insert\("(\w+)"', ''.join(p.read_text(encoding='utf8') for p in (D.aqui / 'ordenes/src').glob('*.rs')))); L = []
    for n in F:
        if n in T and n.startswith('GRAPHICS') and any(re.search(y, n + ' ' + F[n]['archivo']) for y in sys.argv[2:]):
            q = D.casos(n, F, A, M, E)
            if q: L.append((n, *q[0], len(L)))
    with ThreadPoolExecutor(3) as h: I = list(h.map(una, L))
    print(*[f'{i // 16 + 1}.{i % 16 + 1} {n}{" (sin imagen)" if m is None else ""}' for i, (n, m) in enumerate(I)], sep='\n')
    for k in range(0, len(I), 16):
        z = np.full((4 * 300, 4 * 450, 3), 255, np.uint8)
        for j, (n, m) in enumerate(I[k:k + 16]):
            if m is None: continue
            m = m[:299, :449]; y, x = j // 4 * 300, j % 4 * 450; z[y:y + m.shape[0], x:x + m.shape[1]] = m; z[y + 299, x:x + 450] = z[y:y + 300, x + 449] = 160
        pon(sal / f'lamina{k // 16 + 1}.png', z)
