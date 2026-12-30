# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara con Praat.exe los trazos de cada orden de dibujo: los dos guardan la grabación («Save as praat picture file»), que lleva todas las
operaciones gráficas en orden con sus coordenadas, colores y textos (en coma flotante de 32 bits), y tienen que ser iguales.
Praat solo puede escribir archivos con --FULL-TRUST: el usuario lo autorizó para dibujos de prueba en D:/Nada-pruebas. Cada guion se revisa antes:
no puede tener nada que escriba, borre o ejecute salvo la última línea, que pone este programa y que guarda en CARPETA.
Uso: python pruebas/trazos.py [-v] [-n segundos] [-f] [--parte k/n] [regex…]   (-f: las que faltan o difieren; --rehacer: guarda otra vez el dibujo de Praat). Resultado en pruebas/trazos.tsv."""
import concurrent.futures, hashlib, os, pathlib, re, shutil, struct, subprocess, sys, threading, time
import dibuja as D
G = D.G; CARPETA = pathlib.Path('D:/Nada-pruebas/trazos'); CARPETA.mkdir(exist_ok=True)
for p_ in G.tmp.rglob('*'):   # los datos que leen los guiones, con caminos relativos
    if p_.is_file() and p_.suffix not in ('.praat', '.json', '.usadas', '.sin') and not (q_ := CARPETA / p_.relative_to(G.tmp)).exists(): q_.parent.mkdir(parents=True, exist_ok=True); shutil.copyfile(p_, q_)
MALAS = re.compile(r'(?i)\bsave\b|write(?!info)\w*|writeFile|appendFile|fappendinfo|deleteFile|createFolder|createDirectory|moveFile|renameFile|runSystem|runSubprocess|runScript|\bexecute\b|\binclude\b|\bsystem|environment|askForTrust|[<>]\s*\S*[/\\]|sendpraat|sendsocket|\bdelete\b|\bopen\b.*save|setWorkingDir|\brecord\b|\bplay\b')
def lee(b):
    """Las operaciones de una grabación: (código, argumentos, texto)."""
    if not b.startswith(b'PraatPicture'): raise ValueError('no es una grabación')
    i = 20; r = []; f = lambda i, n: struct.unpack(f'>{n}f', b[i:i + 4 * n])
    while i < len(b):
        cod, n = map(int, f(i, 2)); i += 8
        if n == -1: n, = struct.unpack('>i', b[i:i + 4]); i += 4
        fijos = {TEXTO: 3, IMAGEN: 5}.get(cod, n); a = b[i:i + 4 * fijos]; i += 4 * fijos; t = b''
        if fijos != n: t = b[i:i + 8 * (n - fijos)].split(b'\0')[0]; i += 8 * (n - fijos)   # tras el 0 final hay relleno sin iniciar
        if NOMBRE.get(cod, '').startswith('RECTANGLE_TEXT') and n == fijos: a = a[:-4]   # el texto va en bloques de 8 bytes; tras su 0 final, en el último, hay relleno sin iniciar (sput, GraphicsP.h:181)
        r.append((cod, a, t))
    return r
fuente = (D.G.raiz / 'Laboratorio/praat-fuente/sys/GraphicsP.h').read_text(encoding='utf8') + (D.G.raiz / 'Laboratorio/praat-fuente/sys/Graphics_record.cpp').read_text(encoding='utf8')
enum = re.search(r'enum opcode\s*\{(.*?)\}', fuente, re.S)[1]; NOMBRE = {}; k_ = 0
for x in re.sub(r'/\*.*?\*/|//[^\n]*', '', enum, flags=re.S).split(','):
    if x := x.strip():
        n_, _, v_ = x.partition('='); k_ = int(v_) if v_.strip() else k_; NOMBRE[k_] = n_.strip(); k_ += 1
TEXTO = next(k for k, v in NOMBRE.items() if v == 'TEXT'); IMAGEN = next(k for k, v in NOMBRE.items() if v == 'IMAGE_FROM_FILE')
def corre(o, env=None):
    try: r = subprocess.run(o, capture_output=True, timeout=10, stdin=subprocess.DEVNULL, env={**os.environ, **(env or {})})
    except subprocess.TimeoutExpired: return 'tardó demasiado'
    return '' if r.returncode == 0 else (r.stderr or b'se cierra').decode('utf8', 'replace').split('\n')[0]
def prueba(x):
    n, a, js, g = x
    if m := MALAS.search(re.sub(r'(?m)^\s*#.*$', '', g)): return x, 'vetado', m[0], None
    h = hashlib.sha1(g.encode()).hexdigest()[:20]; p, q, r = (CARPETA / f'{h}.{e}' for e in ('praat', 'prapic', 'nuestro'))
    p = CARPETA / f'{h}-{threading.get_ident()}.praat'; r = p.with_suffix('.nuestro')   # dos casos pueden tener el mismo guion
    p.write_text(f'{g}\nSave as praat picture file: "{q.as_posix()}"\n', encoding='utf8', newline='\n')
    nada = CARPETA / f'{h}.sin'
    if '--rehacer' in sys.argv: q.unlink(missing_ok=True); nada.unlink(missing_ok=True)
    if not q.exists() and not nada.exists():
        e = corre([str(G.praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', '--FULL-TRUST', str(p)])
        if not q.exists(): nada.write_text(e or 'no guardó', encoding='utf8')
    if nada.exists(): p.unlink(); return x, 'sin dibujo', nada.read_text(encoding='utf8'), h
    p.write_text(g + '\n', encoding='utf8', newline='\n'); r.unlink(missing_ok=True)
    e = corre([G.nuestro, str(p)], {'PRAAT_PRAPIC': str(r)}); p.unlink()
    if not r.exists(): return x, 'distinto', 'aquí: ' + (e or 'nada'), h
    s, t = lee(q.read_bytes()), lee(r.read_bytes()); r.unlink()
    if s == t: return x, 'igual', len(s), h
    for i, (u, w) in enumerate(zip(s, t)):
        if u != w: break
    else: return x, 'distinto', f'{len(s)} operaciones en Praat y {len(t)} aquí', h
    ver = lambda u: NOMBRE.get(u[0], str(u[0])) + ' ' + ' '.join(f'{z:.7g}' for z in struct.unpack(f'>{len(u[1]) // 4}f', u[1])[:14]) + ' ' + u[2].decode('utf8', 'replace')
    d = 0
    if [(u[0], len(u[1]), u[2]) for u in s] == [(u[0], len(u[1]), u[2]) for u in t]:
        vs, vt = (struct.unpack(f'>{sum(len(u[1]) for u in z) // 4}f', b''.join(u[1] for u in z)) for z in (s, t))
        d = max((abs(c - e) / max(abs(c), abs(e), 1e-30) for c, e in zip(vs, vt) if c != e), default=0)
    return x, 'casi' if 0 < d < 1e-5 else 'distinto', (f'solo cifras, máx. dif. relativa {d:.1e}; ' if d else '') + f'operación {i + 1} de {len(s)}/{len(t)}\n     P {ver(s[i])[:230]}\n     R {ver(t[i])[:230]}', h
if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf8', line_buffering=True)
    a = sys.argv[1:]; v = '-v' in a; tope = float(a.pop(a.index('-n') + 1)) if '-n' in a else 55; parte = a.pop(a.index('--parte') + 1).split('/') if '--parte' in a else None
    filtros = [y for y in a if not y.startswith('-')]
    F, A, M, E = G.lee(); T = set(re.findall(r't\.insert\("(\w+)"', ''.join(p.read_text(encoding='utf8') for p in (D.aqui.parents[1] / 'ordenes/src').glob('dibujo*.rs'))))
    f = D.aqui / (f'trazos{parte[0]}.tsv' if parte else 'trazos.tsv'); C = ['igual', 'casi', 'distinto', 'sin dibujo', 'vetado']; R = {}
    if f.exists():
        for l in f.read_text(encoding='utf8').splitlines()[1:]: c = l.split('\t'); R[c[0]] = [int(z) for z in c[1:7]]
    lista = [n for n in F if n in T and 'GRAPHICS' in F[n]['modelo'] + n and (any(re.search(y, n + ' ' + F[n]['archivo']) for y in filtros) if filtros else True)]
    if parte: lista = lista[int(parte[0]) - 1::int(parte[1])]
    if '-f' in a: lista = [n for n in lista if n not in R or R[n][1] or R[n][2]]
    t0 = time.time(); hechas = []; quedan = 0
    with concurrent.futures.ThreadPoolExecutor(2) as h:
        for k in range(0, len(lista), 6):
            if time.time() - t0 > tope: quedan = len(lista) - k; break
            trozo = []
            for n in lista[k:k + 6]:
                try: trozo += [(n, *c) for c in D.casos(n, F, A, M, E)]
                except KeyError: pass
            S = {}
            for x, que, det, id_ in h.map(prueba, trozo):
                w = S.setdefault(x[0], [0] * 6); w[C.index(que)] += 1
                if que == 'igual': w[5] += det
                elif que in ('distinto', 'casi') and (v or w[1] + w[2] == 1) or que == 'vetado': print(f'{que.upper()} {x[0]} {x[1]["t"]} {", ".join(x[2])}   {id_}: {det}')
            R |= S; hechas += S
    f.write_text('función\t' + '\t'.join(C) + '\toperaciones iguales\n' + '\n'.join('\t'.join(map(str, [n, *R[n]])) for n in F if n in R) + '\n', encoding='utf8', newline='\n')
    z = [R[n] for n in hechas]; print(f'{len(z)} órdenes, {sum(1 for w in z if w[0] and not w[1] + w[2])} iguales; casos: ' + ', '.join(f'{c} {sum(w[i] for w in z)}' for i, c in enumerate([*C, 'operaciones iguales'])) + f'; quedan {quedan}; {time.time() - t0:.0f} s')
