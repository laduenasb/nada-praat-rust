# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara con Praat.exe cada orden de dibujo, con argumentos corrientes y extremos, sobre los objetos de ../ordenes/pruebas/objetos.py.
Después de cada dibujo pide lo que Praat dice por Info: el informe de la ventana de dibujo (ejes, posición, letra, pluma) y las cuatro conversiones de mm. Si la orden da error se compara
el mensaje y, con nocheck, cómo queda el dibujo. Los trazos NO se comparan: Praat no los dice.
Uso: python pruebas/dibuja.py [-v] [-n segundos] [-f] [regex…]   (-f: las que faltan o difieren). Resultado en pruebas/resultados.tsv; la referencia, en D:/Nada-pruebas/astra-graficos/ordenes."""
import concurrent.futures, functools, hashlib, json, os, pathlib, re, sys, threading, time
aqui = pathlib.Path(__file__).resolve().parent
os.environ.setdefault('PRAAT_TMP_ORDENES', r'D:\Nada-pruebas\astra-graficos\ordenes')
os.environ.setdefault('PRAAT_SCRIPT', r'D:\Rust\obra\nada-ordenes\release\praat-rust.exe')   # el programa de crates/ordenes
sys.path.insert(0, str(aqui.parents[1] / 'ordenes/pruebas'))
import genera as G
import casos as K
G.CREA.update(K.CREA); G.PROPIO.update(K.PROPIO); G.ARG.update(K.ARG); G.CASOS.update(K.CASOS); G.EVITA |= K.EVITA
def foto(w, h):
    import struct, zlib
    c = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    r = b''.join(b'\0' + b''.join(bytes([x * 255 // w, y * 255 // h, x * y % 256]) for x in range(w)) for y in range(h))
    return b'\x89PNG\r\n\x1a\n' + c(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + c(b'IDAT', zlib.compress(r)) + c(b'IEND', b'')
(G.tmp / 'foto.png').write_bytes(foto(40, 30))
MM = ['Horizontal mm to world coordinates', 'Vertical mm to world coordinates', 'Horizontal world coordinates to mm', 'Vertical world coordinates to mm']
COLA = '\nappendInfoLine: "-->"\ni$ = Picture settings report\nappendInfoLine: i$\n' + ''.join(f'v = {q}: 1\nappendInfoLine: v\n' for q in MM)
G.subprocess.run = functools.partial(lambda f, *a, **k: f(*a, **{**k, 'timeout': 10}), G.subprocess.run)   # los dibujos cortos: 10 s bastan
LENTO = 'tardó demasiado'
CIFRAS = 27   # 23 del informe y 4 de mm
def casos(n, F, A, M, E):
    f = F[n]; campos = [c for c in f['campos'] if c['tipo'] not in ('O', 'OX', 'COMMENT', 'LABEL', 'MUTABLE_LABEL')]
    base = []
    for c in campos:
        if c['tipo'] == 'COLOUR': c['tipo'] = 'TEXT'; c['val'] = c['val'] or 'red'
        if c['tipo'].startswith('LISTNUM'): c['tipo'] = 'CHOICE'
    base = [G.valores(f, c, E)[0] for c in campos]; mas = []
    for i in range(len(campos) - 1):   # los intervalos «desde, hasta»: al revés, muy ancho y estrecho
        if campos[i]['tipo'] == campos[i + 1]['tipo'] == 'REAL' and not re.search('space|angle', campos[i]['var'], re.I):
            for p in (('10', '-2'), ('-1000', '1000'), ('0.2', '0.3')): mas.append(base[:i] + list(p) + base[i + 2:])
    viejos = G.CASOS.get(n); G.CASOS[n] = [*(viejos or []), *mas]
    try: q = G.casos(n, F, A, M, E)
    finally: G.CASOS.pop(n) if viejos is None else G.CASOS.update({n: viejos})
    if f['archivo'].startswith('sys/praat_pic'):   # con unos ejes que no son los de 0 a 1
        q = [(a, js, g.replace('(5489)\n', '(5489)\nAxes: 1.5, 5, -3, 9.2\nSelect inner viewport: 1, 5, 1, 4\n', 1)) for a, js, g in q]
    return [(a, js, g.replace('\n@todos\n' + G.VUELCA, '')) for a, js, g in q]
def corre(g):
    h = hashlib.sha1(g.encode()).hexdigest()[:20]; p = G.tmp / f'{h}.praat'; ref = G.tmp / f'{h}.json'
    if not p.exists(): p.write_text(g, encoding='utf8')
    if ref.exists(): r = json.loads(ref.read_text(encoding='utf8'))
    else: r = G.corre([str(G.praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', str(p)]); ref.write_text(json.dumps(r), encoding='utf8')
    if G.caida(r) or r[1] == LENTO: return p, r, None, []
    l = G.tmp / f'{threading.get_ident()}.usadas'; l.unlink(missing_ok=True)
    s = G.corre([G.nuestro, str(p)], {'PRAAT_ORDENES': str(l)})
    return p, r, s, l.read_text(encoding='utf8').split() if l.exists() else []
def prueba(x):
    n, a, js, g = x; r = [corre(g + COLA)]
    if r[0][2] is not None and not r[0][1][2]:   # con error: también el estado en que queda el dibujo
        l = g.split('\n'); l[-1] = 'nocheck ' + l[-1]; r.append(corre('\n'.join(l) + COLA))
    return x, r
if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf8', line_buffering=True)
    a = sys.argv[1:]; v = '-v' in a; tope = float(a.pop(a.index('-n') + 1)) if '-n' in a else 55
    filtros = [x for x in a if not x.startswith('-')]
    F, A, M, E = G.lee(); T = set(re.findall(r't\.insert\("(\w+)"', ''.join(p.read_text(encoding='utf8') for p in (aqui.parents[1] / 'ordenes/src').glob('dibujo*.rs'))))
    f = aqui / 'resultados.tsv'; R = {}
    if f.exists():
        for l in f.read_text(encoding='utf8').splitlines()[1:]: c = l.split('\t'); R[c[0]] = [int(c[1]), int(c[2]), int(c[3]), int(c[4]), int(c[5]), c[6] if len(c) > 6 else '']
    lista = [n for n in F if n in T and (F[n]['modelo'] + n).find('GRAPHICS') >= 0 and (any(re.search(x, n + ' ' + F[n]['archivo']) for x in filtros) if filtros else True)]
    if '-f' in a: lista = [n for n in lista if n not in R or R[n][3]]
    if '-e' in a: lista = [n for n in lista if n not in R or not R[n][0] or R[n][4]]   # también las que solo han dado errores
    if '--nuevas' in a: lista = [n for n in lista if n not in R]
    t0 = time.time(); sin = []; quedan = 0; hechas = []
    with concurrent.futures.ThreadPoolExecutor(2) as h:
        for k in range(0, len(lista), 6):
            if time.time() - t0 > tope: quedan = len(lista) - k; break
            trozo = []
            for n in lista[k:k + 6]:
                try: q = casos(n, F, A, M, E)
                except KeyError as e: q = []; sin.append(f'{n} ({e})')
                else:
                    if not q: sin.append(n)
                trozo += [(n, *c) for c in q]
            S = {}
            for x, r in h.map(prueba, trozo):
                n = x[0]; w = S.setdefault(n, [0, 0, 0, 0, 0, ''])
                if r[0][2] is None: w[4] += 1; continue
                mal = [q for q in r if q[2] is not None and q[1] != q[2]]
                if mal: w[3] += 1
                elif r[0][1][2] and n in r[0][3]: w[0] += 1; w[2] += CIFRAS
                else: w[1] += 1; w[2] += 0 if len(r) < 2 or r[1][2] is None else CIFRAS
                if not mal and not r[0][1][2] and not w[5]: w[5] = ' | '.join(r[0][1][1].split('\n')[:3])[:160].replace('\t', ' ')
                if mal and (v or w[3] == 1):
                    p, y, z, _ = mal[0]
                    print(f'DIFIERE {n} [{" & ".join(c for c, _ in x[1]["c"])}] {x[1]["t"]} {", ".join(x[2])}   {p.name}')
                    k_ = re.search(r'panicked at .*?(\w+\.rs:\d+).*\n(.*)', z[1])
                    if k_: print('  R se cae en', k_[1], k_[2][:150]); continue
                    for que, b, d in zip(('salida', 'error', 'final'), y, z):
                        if b == d: continue
                        if que == 'final': print('  final:', b, d); continue
                        b, d = b.split('\n'), d.split('\n'); m = 0
                        for i in range(max(len(b), len(d))):
                            e, q = (q_[i] if i < len(q_) else '(fin)' for q_ in (b, d))
                            if e != q:
                                print(f'  {que} {i + 1}: P «{e[:170]}»\n     R «{q[:170]}»'); m += 1
                                if m >= (5 if v else 2): break
            R |= S; hechas += S
    f.write_text('función\tiguales\tiguales con error\tcifras comparadas\tdistintos\tcasos en que Praat se cierra o pasa de 10 s\tprimer error\n' + '\n'.join('\t'.join(map(str, [n, *R[n]])) for n in F if n in R) + '\n', encoding='utf8', newline='\n')
    nota = 'crates/graficos/pruebas/dibuja.py: estado de la ventana igual (ejes, posición, pluma, letra); trazos sin comparar'
    (aqui.parents[1] / 'ordenes/pruebas/hecho_dibujo.tsv').write_text(''.join(f'{n}\t{F[n]["archivo"]}:{F[n]["linea"]}\t{nota}\n' for n in F if n in R and R[n][0] and not R[n][3]), encoding='utf8', newline='\n')
    if sin: print('Sin casos:', len(sin), ', '.join(sin))
    D = [R[n] for n in hechas]
    print(f'{len(D)} órdenes: {sum(1 for w in D if w[0] and not w[3])} iguales, {sum(1 for w in D if w[3])} con diferencias, {sum(1 for w in D if not w[0] and not w[3])} solo con errores iguales o cierres; casos {sum(w[0] + w[1] for w in D)} iguales, {sum(w[3] for w in D)} distintos, {sum(w[4] for w in D)} cierres; quedan {quedan}; {time.time() - t0:.0f} s')
