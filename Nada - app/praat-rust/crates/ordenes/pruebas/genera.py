# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara con Praat.exe cada orden traducida, con argumentos corrientes y extremos, sobre objetos sintéticos.
De cada función del registro escribe guiones (uno por caso) que crean los objetos, llaman a la orden y vuelcan lo que ha quedado seleccionado y los objetos de partida;
las dos salidas, los mensajes de error y el final han de ser iguales. No escribe archivos con Praat.
Uso: python pruebas/genera.py [-v] [-f] [-n máximo de segundos] [-j procesos] [--parte k/n] [regex de función…]
  -f: solo las que faltan, difieren o solo dan errores; -g: solo las que faltan o difieren. --parte k/n: hace una de cada n y escribe pruebas/partes/k.tsv, sin tocar lo demás (un proceso cada una salvo -j);
  python pruebas/genera.py --junta: pasa las partes a resultados.tsv y hecho.tsv y las borra.
Guarda pruebas/resultados.tsv (función, casos iguales que acaban bien, casos iguales con error, casos distintos). La referencia de Praat queda en D:\\Nada-pruebas\\ordenes."""
import concurrent.futures, hashlib, json, os, pathlib, re, subprocess, sys, time
from objetos import APARTE, APARTE_CASOS, APARTE_SI, CREA, PROPIO, ARG, CASOS, ENTRADA, SALTA, EVITA, SIN_MENSAJES, LIBRES
aqui = pathlib.Path(__file__).resolve().parent
raiz = aqui.parents[4]
praat = raiz / 'Praat.exe'
nuestro = os.environ.get('PRAAT_SCRIPT', r'D:\Rust\obra\nada-ordenes\release\praat-rust.exe')
tmp = pathlib.Path(os.environ.get('PRAAT_TMP_ORDENES', r'D:\Nada-pruebas\ordenes')); tmp.mkdir(parents=True, exist_ok=True)
for p_ in (aqui / 'datos').glob('*'): (tmp / p_.name).write_bytes(p_.read_bytes())
import haz_datos; haz_datos.haz(tmp)
vuelca = (aqui / 'vuelca.praat').read_text(encoding='utf8')
i = vuelca.index('procedure celdas')
otra = vuelca[:i].replace('procedure vuelca: ', 'procedure vuelca2: ').replace('@vuelca2: ', '@nada: ')
VUELCA = vuelca + otra + 'procedure nada: .i\nendproc\n'
TILDES = str.maketrans({'“': '“'})
def lee():
    F, A, M, E = {}, [], [], {}; f = e = None
    for l in (aqui.parent / 'src/registro.txt').read_text(encoding='utf8').splitlines():
        c = l.split('\t')
        if c[0] == 'F': f = F[c[1]] = dict(n=c[1], tipo=c[2], archivo=c[3], linea=int(c[4]), modelo=c[6], alt=c[7], campos=[])
        elif c[0] == 'f': f['campos'].append(dict(tipo=c[1], var=c[2], et=c[3], val=c[4] if len(c) > 4 else '', extra=c[5:], op=[]))
        elif c[0] == 'o': f['campos'][-1]['op'].append(c[1])
        elif c[0] == 'E': e = E[c[1]] = dict(min=int(c[2]), def_=int(c[3]), op=[])
        elif c[0] == 'e': e['op'].append((int(c[1]), c[2]))
        elif c[0] == 'A' and c[4] != r'\N': A.append(dict(t=c[1], vieja=c[3] == '1', f=c[4], c=[(c[k], int(c[k + 1])) for k in range(6, len(c), 2)]))
        elif c[0] == 'M' and len(c) > 6 and c[6] != r'\N': M.append(dict(t=c[3], vieja=c[5] == '1', f=c[6], c=[]))
    return F, A, M, E
def cita(s): return '"' + s.replace('"', '""') + '"'
def num(v): return re.split(r'\s|\(', v.strip())[0] or '0'
NUMERO = {'REAL', 'REAL_OR_UNDEFINED', 'NONNEGATIVE', 'POSITIVE', 'INTEGER', 'NATURAL0', 'NATURAL1', 'CHANNEL'}
def valores(f, c, E):
    """El valor corriente de un campo y otros para probar."""
    t, v = c['tipo'], c['val']; k = ARG.get((f['n'], c['var']), ARG.get(c['var']))
    if t in NUMERO:
        x = num(v); 
        if k is not None: x = k
        o = ['0', '-1.5', '1e6'] if t in ('REAL', 'REAL_OR_UNDEFINED', 'NONNEGATIVE', 'POSITIVE') else ['0', '-1', '3', '1000']
        return x, [y for y in o if y != x]
    if t == 'BOOLEAN': x = k or ('"yes"' if v in ('1', 'true', 'yes') else '"no"'); return x, ['"no"' if x == '"yes"' else '"yes"']
    if t.endswith('_ENUM') or t.endswith('_ENUMSTR'):
        nombre = next((y for y in [v, *c['extra']] if y in E), None)
        if not nombre: raise KeyError('enum ' + str(c))
        e = E[nombre]; op = [cita(s) for _, s in e['op']]
        x = next((y for y in [v, *c['extra']] if y != nombre), ''); d = int(x) if re.fullmatch(r'-?\d+', x) else e['def_']
        x = k or next((cita(s) for n, s in e['op'] if n == d), op[0]); return x, [o for o in op if o != x]
    if t in ('CHOICE', 'OPTIONMENU', 'CHOICESTR', 'OPTIONMENUSTR'):
        op = [cita(s) for s in c['op']]; d = int(num(v)) if re.fullmatch(r'\d+.*', v) else 1
        x = k or op[max(0, min(d, len(op)) - 1)]; return x, [o for o in op if o != x]
    if t in ('WORD', 'SENTENCE', 'TEXT', 'FORMULA'): return k or cita(v), []
    if t in ('REALVECTOR', 'POSITIVEVECTOR', 'INTEGERVECTOR', 'NATURAL0VECTOR', 'NATURAL1VECTOR'):
        return k or '{ ' + ', '.join(x for x in re.split(r'[\s,]+', re.sub(r'\(.*?\)|[{}]', '', v).strip()) if x) + ' }', ['{ 1 }', '{ 2, 1 }']
    if t == 'STRINGARRAY': return k or '{ ' + ', '.join(cita(x) for x in (re.findall(r'U"(.*?)"', v) or v.split())) + ' }', []
    if t == 'REALMATRIX': return k or '{{ 1, 2 }, { 3, 4 }}', []
    if t in ('INFILE', 'FOLDER') and k: return k, []
    raise KeyError(t)
fuente = aqui.resolve().parents[4] / 'Laboratorio/praat-fuente'
def opciones(g):
    """Los guiones con «# modelos» llevan una carpeta de preferencias con un modelo de Whisper inventado (escucha/pruebas/modelos.py): pesos al azar, formato de verdad."""
    if '# modelos' not in g: return []
    m = tmp / 'pref/models/whispercpp/ggml-tiny.bin'
    if not m.exists():
        sys.path.insert(0, str(aqui.parents[1] / 'escucha/pruebas')); import modelos
        m.parent.mkdir(parents=True, exist_ok=True); modelos.modelo(m, estado=96, cabezas=6, capas=4)
    return ['--pref-dir=' + str(tmp / 'pref').replace('/', '\\')]
def sinteticos():
    """MP3 inventados bit a bit con ../audio/pruebas/estereo.py; se hacen al vuelo en la carpeta de pruebas, fuera de git."""
    d = tmp / 'sint'
    if not (d / 'capa3e.mp3').exists():
        sys.path.insert(0, str(aqui.parents[1] / 'audio/pruebas')); e = {}
        exec((aqui.parents[1] / 'audio/pruebas/estereo.py').read_text(encoding='utf8').split('\nv = int(')[0], e)
        d.mkdir(parents=True, exist_ok=True)
        for n, a in (('capa3', (3, 0, 3, 0)), ('capa3b', (2, 1, 3, 2)), ('capa3e', (3, 2, 1, 4))): (d / f'{n}.mp3').write_bytes(e['frame'](*a) * 6 + bytes(8))
    return d.as_posix()
def lee_casos():
    d = {}
    for b in re.split(r'(?m)^%% ', (aqui / 'casos.txt').read_text(encoding='utf8'))[1:]:
        n, g = b.split('\n', 1)
        g = re.sub(r'\$\{(\w+)(?:\[(\d)\])?\}', lambda m: CREA[m[1]][int(m[2] or 0)], g).replace('@DATOS', (aqui / 'datos').resolve().as_posix()).replace('@FUENTE', fuente.as_posix()).replace('@SINT', sinteticos()).replace('@AQUI', str(tmp)).rstrip()
        if not re.search(r'(?m)^@', g) and 'appendInfo' not in g: g += '\n@todos'
        d.setdefault(n, []).append(g)
    return d
ESCRITOS = lee_casos()
def entero(g): return dict(t='', c=[]), [], 'random_initializeWithSeedUnsafelyButPredictably (5489)\n' + g + '\n' + VUELCA
def casos(n, F, A, M, E):
    try: r = casos_hechos(n, F, A, M, E)
    except (KeyError, IndexError):   # menús que se llenan al vuelo (idiomas de espeak)
        if n not in ESCRITOS: raise
        r = []
    return list({x[2]: x for x in r + [entero(g) for g in ESCRITOS.get(n, [])]}.values())   # sin repetir guiones
def casos_hechos(n, F, A, M, E):
    if n in LIBRES: return [entero(g) for g in LIBRES[n]]
    f = F[n]; r = []; crea = CREA | PROPIO.get(n, {})
    campos = [c for c in f['campos'] if c['tipo'] not in ('O', 'OX', 'COMMENT', 'LABEL', 'MUTABLE_LABEL')]
    if (n in SALTA) or n.startswith('SAVE_Data_') or f['archivo'].endswith('praat_picture.cpp') and f['tipo'] == 'FORM_SAVE': return []   # estas escriben sin pedir confianza
    if f['tipo'] == 'FORM_SAVE': base, vals = ['"no-se-escribe.tmp"'], []   # Praat ha de negarse: el guion no es de confianza
    elif f['tipo'] == 'FORM_READ':
        base = [ENTRADA[n]] if n in ENTRADA else None
        if base is None: return []
        vals = []
    else: vals = [valores(f, c, E) for c in campos]; base = [v[0] for v in vals]
    juegos = [base]
    for i, v in enumerate(vals):
        for y in v[1][:9]:
            if (n, y) in EVITA: continue
            juegos.append(base[:i] + [y] + base[i + 1:])
    juegos += [list(j) if not isinstance(j, dict) else [j.get(c['var'], b) for c, b in zip(campos, base)] for j in CASOS.get(n, [])]
    acc = [a for a in A if a['f'] == n and all(c in crea for c, _ in a['c'])]
    acc.sort(key=lambda a: a['vieja'])
    if not acc:
        nueva = {g['n'] for g in F.values() if g['alt'] == n}
        acc = [a for a in A if a['f'] in nueva and all(c in crea for c, _ in a['c'])]
    if not acc:
        acc = [m for m in M if m['f'] == n or m['f'] in nueva]
        if not acc: return []
        acc = acc[:1] if not any(a['f'] == n for a in A) else []
    # La orden con los argumentos de antes (DO_ALTERNATIVE) se pide con el título de la de ahora.
    vistas = set()
    for k, a in enumerate(acc):
        q = tuple(a['c'])
        if q in vistas or k > 12: continue
        vistas.add(q)
        t = a['t'].split(' || ')[0]
        for j, js in enumerate(juegos if not r else juegos[:1]):
            g = ['random_initializeWithSeedUnsafelyButPredictably (5489)']; ids = []
            for c, m in a['c']:
                for h in range(m or (2 if j == 0 and f['modelo'].split('_')[0] in ('MODIFY', 'CONVERT', 'COMBINE') and len(a['c']) == 1 or f['modelo'].startswith(('COMBINE_ALL', 'QUERY_ALL')) else 1)):
                    ids.append(f'o{len(ids)}'); g.append(crea[c][h % len(crea[c])] + f'\n{ids[-1]} = selected ()')
            if ids: g.append('selectObject: ' + ', '.join(ids))
            puntos = t.endswith('...')
            orden = t[:-3] + ': ' + ', '.join(js) if puntos and js else t
            if re.match(r'QUERY|INFO|PRAAT', f['modelo']) or f['modelo'].startswith('CREATE') and 'INFO' in f['modelo'] or n.startswith(('REAL', 'INTEGER', 'BOOLEAN', 'STRING', 'INFO', 'QUERY')):
                g.append(f'appendInfoLine: "-->"\nx$ = {orden}\nappendInfoLine: x$')
                if 'BOOLEAN' in f['modelo'] or 'BOOLEAN' in n: g[-1] = f'appendInfoLine: "-->"\n{orden}'   # sin asignar: Praat no deja guardar un sí o no
                if 'VECTOR' in f['modelo'] or 'MATRIX' in f['modelo'] or 'STRING_ARRAY' in f['modelo']:
                    s = '##' if 'MATRIX' in f['modelo'] else '$#' if 'STRING_ARRAY' in f['modelo'] else '#'
                    g[-1] = f'x{s} = {orden}\nappendInfoLine: x{s}'
            else: g.append(orden + '\n@todos')
            if f['modelo'].startswith('MODIFY') and ids: g.append('\n'.join(f'@vuelca: {x}' for x in ids[1:]))
            r.append((a, js, '\n'.join(g) + '\n' + VUELCA))
    return r
def corre(orden, entorno=None, plazo=120):
    try: r = subprocess.run(orden, capture_output=True, timeout=plazo, env={**os.environ, **(entorno or {})}, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired: return ['', 'tardó demasiado', False]
    f = lambda b: re.sub(r'(?m)^(Object id|Date): .*$', r'\1:', b.decode('utf8', 'replace').replace('\r\n', '\n'))
    return [f(r.stdout), f(r.stderr), r.returncode == 0]
def prueba(x):
    n, a, js, g = x; h = hashlib.sha1(g.encode()).hexdigest()[:20]; p = tmp / f'{h}.praat'; ref = tmp / f'{h}.json'
    if not p.exists(): p.write_text(g, encoding='utf8')
    if ref.exists(): r = json.loads(ref.read_text(encoding='utf8'))
    else: r = corre([str(praat), '--run', '--utf8', '--no-pref-files', '--no-plugins', *opciones(g), str(p)]); 'tardó' in r[1] or ref.write_text(json.dumps(r), encoding='utf8')
    if caida(r): return x, p, r, r, False
    l = tmp / f'{h}.usadas'; l.unlink(missing_ok=True)
    s = corre([nuestro, '--run', '--utf8', *opciones(g), str(p)], {'PRAAT_ORDENES': str(l)}, 600)   # las sumas de 80 bits son más lentas que en Praat: con cientos de millones de muestras, minutos
    u = l.read_text(encoding='utf8').split() if l.exists() else []
    return x, p, r, s, n in u or n == 'DO_Quit' and 'menu_cb_quit' in u   # «Quit» del menú Picture llama a DO_Quit
def fila(c): return [int(x) for x in c[1:4]] + [c[4] if len(c) > 4 else '', int(c[5]) if len(c) > 5 and c[5] else 0, int(c[6]) if len(c) > 6 and c[6] else 0]
def caida(r): return 'Crashing bug' in r[1] or not r[2] and not r[1].strip()   # Praat se cierra: no hay nada que comparar
def traducidas():
    s = set()
    s |= {l.split('\t')[1] for l in (aqui.parent / 'src/registro.txt').read_text(encoding='utf8').splitlines() if l.startswith('F\tHELP')}   # manual.rs las toma del registro
    for p in [*(aqui.parent / 'src').glob('*.rs'), *(aqui.parent / 'src/a_mano').glob('*.rs')]: s |= set(re.findall(r'"([A-Za-z0-9]+_\w+)"', p.read_text(encoding='utf8')))
    return s
if __name__ == '__main__':
    sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[3])); import tope; tope.pon()   # una orden con argumentos absurdos llegó a pedir 30 GB y cerró las demás aplicaciones
    sys.stdout.reconfigure(encoding='utf8')
    a = sys.argv[1:]; v = '-v' in a; tope = 55
    if '-n' in a: tope = float(a.pop(a.index('-n') + 1))
    parte = a.pop(a.index('--parte') + 1).split('/') if '--parte' in a else None
    desde = int(a.pop(a.index('--desde') + 1)) if '--desde' in a else 0   # para seguir una parte que se quedó sin tiempo
    hilos = int(a.pop(a.index('-j') + 1)) if '-j' in a else 1 if parte else 3
    partes = aqui / 'partes'
    filtros = [x for x in a if not x.startswith('-')]
    F, A, M, E = lee(); T = traducidas()
    def lineas(R): return '\n'.join('\t'.join(map(str, [n, *R[n]])) for n in F if n in R) + '\n'
    f = aqui / 'resultados.tsv'; R = {}
    if f.exists():
        for l in f.read_text(encoding='utf8').splitlines()[1:]: c = l.split('\t'); R[c[0]] = fila(c)
    if '--junta' in a:
        for p in sorted(partes.glob('*.tsv')):
            for l in p.read_text(encoding='utf8').splitlines(): c = l.split('\t'); R[c[0]] = fila(c)
            p.unlink()
        T = set(); R = {n: w for n, w in R.items() if n not in SALTA}
    lista = [n for n in F if n in T and not F[n]['modelo'].startswith(('GRAPHICS', 'PLAY', 'RECORD', 'EDITOR')) and (any(re.search(x, n + ' ' + F[n]['archivo']) for x in filtros) if filtros else True)]
    if '-g' in a: lista = [n for n in lista if n not in R or R[n][2]]
    if '-f' in a: lista = [n for n in lista if n not in R or R[n][2] or not R[n][0]]
    if parte: lista = lista[int(parte[0]) - 1::int(parte[1])]
    lista = lista[desde:]
    t0 = time.time(); hechas = {}; sin = []; quedan = 0; malas = 0
    with concurrent.futures.ThreadPoolExecutor(hilos) as h:
        for k in range(0, len(lista), 12):
            if time.time() - t0 > tope: quedan = len(lista) - k; break
            trozo = []
            for n in lista[k:k + 12]:
                try: q = [c for c in casos(n, F, A, M, E) if (n, ', '.join(c[1])) not in EVITA]
                except KeyError as e: q = []; sin.append(f'{n} ({e})')
                else:
                    if not q: sin.append(n)
                for c in q: trozo.append((n, *c))
            S = {}
            for x, p, r, s, usada in h.map(prueba, trozo):
                n = x[0]; w = S.setdefault(n, [0, 0, 0, '', 0, 0])
                if caida(r): w[4] += 1; continue
                mal = (r[0], r[2]) != (s[0], s[2]) if n in SIN_MENSAJES or '# modelos' in x[-1] else r != s
                if n in APARTE_SI and x[2] and APARTE_SI[n](x[2]) or any((n, y) in APARTE_CASOS or (n, c, y) in APARTE_CASOS for y in [*x[2], ', '.join(x[2])] for c, _ in x[1]['c']): w[5] += 1; continue   # se miran con -v, no cuentan ni a favor ni en contra
                if mal: w[2] += 1
                elif r[2] and usada: w[0] += 1
                else: w[1] += 1
                if (mal and (v or w[2] == 1)):
                    malas += 1
                    print(f'DIFIERE {n} [{" & ".join(c for c, _ in x[1]["c"])}] {x[1]["t"]} {", ".join(x[2])}   {p.name}')
                    for que, y, z in zip(('salida', 'error', 'final'), r, s):
                        if y == z: continue
                        if que == 'final': print('  final:', y, z); continue
                        y, z = y.split('\n'), z.split('\n'); m = 0
                        for i in range(max(len(y), len(z))):
                            b, d = (q_[i] if i < len(q_) else '(fin)' for q_ in (y, z))
                            if b != d:
                                j = next((j for j, (e1, e2) in enumerate(zip(b, d)) if e1 != e2), 0); j = max(0, j - 60)
                                print(f'  {que} {i + 1}: P «{b[j:j + 150]}»\n     R «{d[j:j + 150]}»'); m += 1
                                if m >= (5 if v else 1): break
                elif not mal and not r[2] and x[2] is trozo and 0: pass
                if not mal and not r[2] and not w[3]: w[3] = ' | '.join(r[1].split('\n')[:3])[:160].replace('\t', ' ')
            hechas |= S; R |= S
    if parte: partes.mkdir(exist_ok=True); (partes / f'{parte[0]}.tsv').write_text(lineas(hechas), encoding='utf8', newline='\n')
    else: f.write_text('función\tiguales\tiguales con error\tdistintos\tprimer error\tcasos en que Praat se cierra\tcasos aparte (memoria sin iniciar o de fuera en Praat)\n' + lineas(R), encoding='utf8', newline='\n')
    # hecho.tsv: solo las que acaban bien en algún caso y son iguales en todos.
    # hecho_guardar.tsv lo escribe guardar.py, hecho_largos.tsv largos.py --guarda, hecho_guardar_dibujo.tsv guardar_dibujo.py y hecho_dibujo.tsv ../graficos/pruebas/dibuja.py; sus notas dicen qué se comparó de verdad.
    dib = [l for x in ('hecho_guardar.tsv', 'hecho_largos.tsv', 'hecho_guardar_dibujo.tsv', 'hecho_dibujo.tsv') if (aqui / x).exists() for l in (aqui / x).read_text(encoding='utf8').splitlines() if l]
    h_ = [f'{n}\t{F[n]["archivo"]}:{F[n]["linea"]}\tcrates/ordenes/pruebas/genera.py: ' + ('por lotes, el mismo aviso que Praat; la página no se enseña' if n.startswith('HELP') else f'{w[0]} casos iguales') + (f' y {w[1]} con el mismo error' if w[1] else '') for n in F if n not in APARTE and (w := R.get(n)) and w[0] and not w[2] and not n.startswith('HINT')]
    # Una línea por orden: las preguntas de la ventana de dibujo quedan con sus cifras; las demás órdenes de dibujo, con su nota de «trazos sin comparar».
    cifras = {n for l in h_ if re.search(r'Width|WorldCoordinates|_report', n := l.split('\t')[0])}; dib = [l for l in dib if l.split('\t')[0] not in cifras]
    otras = {l.split('\t')[0] for l in dib}; h_ = [l for l in h_ if l.split('\t')[0] not in otras]
    if not parte: (aqui.parent / 'hecho.tsv').write_text('función de Praat\toriginal\tprueba\n' + '\n'.join(h_ + dib) + '\n', encoding='utf8', newline='\n'); print('hecho.tsv:', len(h_) + len(dib))
    if sin: print('Sin casos:', len(sin), ', '.join(sin[:60] if v else sin[:12]))
    D = {n: R[n] for n in lista if n in R}
    print(f'{len(D)} órdenes: {sum(1 for w in D.values() if w[0] and not w[2])} iguales, {sum(1 for w in D.values() if w[2])} con diferencias, {sum(1 for w in D.values() if not w[0] and not w[2])} solo con errores iguales; quedan {quedan}; {time.time() - t0:.0f} s; seguir con --desde {desde + len(lista) - quedan}')
