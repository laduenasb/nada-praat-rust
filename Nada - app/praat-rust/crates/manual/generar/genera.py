# SPDX-License-Identifier: GPL-3.0-or-later
"""Pasa las páginas de los manual_*.cpp de Praat a paginas/*.txt y saca las órdenes HELP a src/ayudas.rs.
Lee el C++ con un analizador propio: comentarios, #if 0, cadenas crudas, macros y expresiones numéricas. Ante cualquier cosa que no conoce, se para.
Uso: python generar/genera.py [--comprueba]   (con --comprueba no escribe: falla si lo generado no coincide con lo que hay).

Formato de paginas/*.txt (UTF-8, LF). Las líneas «# » del principio son la licencia y los autores del original. Después, en el orden del original:
  P <título> <firma>                          página hecha con MAN_BEGIN
  p <tipo> <ancho> <alto> <dibujo> <texto>    un párrafo suyo (\\N: sin texto)
  Q <n>                                       seguido de n líneas tal cual: un bloque de páginas en formato de cuaderno (MAN_PAGES_BEGIN)
con tabuladores entre campos y \\\\, \\n y \\t dentro de los textos de P y p."""
import pathlib, re, sys
aqui = pathlib.Path(__file__).resolve().parent.parent
fuente = aqui.parents[3] / 'Laboratorio/praat-fuente'
# Orden en que praat_uvafon_init llama a cada uno.
ORDEN = '''dwtools/MDS fon/Manual fon/commands fon/formulas fon/scripting fon/demoWindow fon/functions fon/Picture
fon/Sampling fon/sound fon/pitch fon/spectrum fon/formant fon/pointProcess fon/annotation fon/SpeechRecognizer fon/Fon
fon/whatsnew fon/licenses fon/tutorials fon/glossary fon/references fon/soundFiles stat/statistics fon/voice fon/programming gram/gram fon/ExperimentMFC EEG/EEG
dwtools/KlattGrid artsynth/Artsynth dwtools/dwtools dwtools/Permutation dwtools/HMM dwtools/BSS FFNet/FFNet LPC/LPC dwtools/DataModeler'''.split()

class T:   # una pieza del C++
    __slots__ = ('c', 'v', 'src', 'sp', 'ln')
    def __init__(s, c, v, src, sp, ln): s.c, s.v, s.src, s.sp, s.ln = c, v, src, sp, ln
    def __repr__(s): return f'{s.src!r}@{s.ln}'
ESC = {'n': '\n', 't': '\t', '"': '"', '\\': '\\', "'": "'", '?': '?', 'r': '\r', '0': '\0'}
def descifra(s, ln, laxo=False):
    r, i = [], 0
    while i < len(s):
        if s[i] != '\\': r.append(s[i]); i += 1; continue
        k = s[i + 1]
        if k in 'uUx':
            n = {'u': 4, 'U': 8, 'x': 2}[k]; r.append(chr(int(s[i + 2:i + 2 + n], 16))); i += 2 + n
            if k == 'x': raise SystemExit(f'\\x en la línea {ln}')
        elif laxo and k == '0': r.append('\0'); i += 2
        else:
            if k not in ESC or (k == '0' and s[i + 2:i + 3].isdigit()): raise SystemExit(f'escape \\{k} en la línea {ln}')
            r.append(ESC[k]); i += 2
    return ''.join(r)
RX = re.compile(r'''(?P<cruda>(?:u8|U|u|L)?R"(?P<d>[^()\s\\]*)\()|(?P<cad>(?:u8|U|u|L)?"(?:[^"\\\n]|\\.|\\\n)*")|(?P<car>(?:u8|U|u|L)?'(?:[^'\\\n]|\\.)+')
|(?P<num>\.?\d(?:[eEpP][+-]|[\w.'])*)|(?P<id>[A-Za-z_]\w*)|(?P<pun>\#\#|::|->|\+\+|--|\S)''', re.X | re.S)
def piezas(t, macros, laxo=False):
    """Devuelve las piezas; guarda los #define en `macros` y se salta lo que quita el preprocesador."""
    r, i, ln, sp, inicio, si = [], 0, 1, False, True, []
    while i < len(t):
        k = t[i]
        if k == '\n': i += 1; ln += 1; inicio = sp = True; continue
        if k in ' \t\f\r': i += 1; sp = True; continue
        if t.startswith('\\\n', i): i += 2; ln += 1; sp = True; continue
        if t.startswith('//', i):
            while t[i] != '\n': i += 1
            continue
        if t.startswith('/*', i): j = t.index('*/', i) + 2; ln += t.count('\n', i, j); i = j; sp = True; continue
        if k == '#' and inicio:
            j = i
            while True:
                j = t.index('\n', j)
                if t[j - 1] == '\\': j += 1
                else: break
            l = t[i:j]; ln += l.count('\n'); i = j; l = l.replace('\\\n', ' \n')
            m = re.match(r'#\s*(\w+)\s*(.*)', l, re.S)
            d, resto = m[1], m[2]
            if d in ('if', 'ifdef', 'ifndef'): si.append(not (d == 'if' and resto.strip() == '0'))
            elif laxo and d in ('elif', 'else') and si[-1]: pass   # para buscar órdenes valen todas las ramas
            elif d == 'else': si[-1] = not si[-1]
            elif d == 'endif': si.pop()
            elif d == 'define' and all(si):
                m = re.match(r'(\w+)(\(([^)]*)\))?', resto)
                macros[m[1]] = (None if m[2] is None else [x.strip() for x in m[3].split(',')], piezas(resto[m.end():] + '\n', {}))
            elif d not in ('include', 'define') and not laxo: raise SystemExit(f'#{d} en la línea {ln}')
            continue
        m = RX.match(t, i); c = m.lastgroup; inicio = False
        if m['cruda'] is not None:
            fin = ')' + m['d'] + '"'; j = t.index(fin, m.end()); v = t[m.end():j]; src = t[i:j + len(fin)]; c = 'cad'
        else:
            src = m[0]; c = next(x for x in ('cad', 'car', 'num', 'id', 'pun') if m[x] is not None); v = src
            if c == 'cad': v = descifra(src[src.index('"') + 1:-1].replace('\\\n', ''), ln, laxo)
        if all(si): r.append(T(c, v, src, sp, ln))
        ln += src.count('\n'); i += len(src); sp = False
    if si: raise SystemExit('#if sin cerrar')
    return r
def argumentos(p, i):
    """p[i] abre un paréntesis o una llave: devuelve los argumentos y la posición de detrás del cierre."""
    if p[i].src not in '({': raise SystemExit(f'falta «(» en {p[i]}')
    n, a, i = 1, [[]], i + 1
    while True:
        s = p[i].src if p[i].c == 'pun' else '·'
        if s in '([{': n += 1
        if s in ')]}': n -= 1
        if n == 0: return a, i + 1
        if s == ',' and n == 1: a.append([])
        else: a[-1].append(p[i])
        i += 1
def en_cadena(a): return ''.join((' ' if x.sp and i else '') + x.src for i, x in enumerate(a))
def expande(p, macros, usadas=()):
    r, i = [], 0
    while i < len(p):
        t = p[i]
        if t.c == 'id' and t.v in macros and t.v not in usadas and (macros[t.v][0] is None or (i + 1 < len(p) and p[i + 1].src == '(')):
            params, cuerpo = macros[t.v]; i += 1; args = {}
            if params is not None:
                a, i = argumentos(p, i)
                if params == ['']: params = []; a = []
                if len(a) != len(params): raise SystemExit(f'{t}: {len(a)} argumentos')
                args = dict(zip(params, a))
            s, j = [], 0
            while j < len(cuerpo):
                c = cuerpo[j]
                if c.src == '#' and c.c == 'pun':
                    j += 1; v = en_cadena(args[cuerpo[j].v]); s.append(T('cad', v, '"' + v + '"', True, t.ln))
                elif c.src == '##': raise SystemExit('## no previsto')
                elif c.c == 'id' and c.v in args: s += expande(args[c.v], macros, usadas)
                else: s.append(c)
                j += 1
            r += expande(s, macros, (*usadas, t.v)); continue
        r.append(t); i += 1
    return r
def texto(a):
    if len(a) == 1 and a[0].v == 'nullptr': return None
    if not a or any(x.c != 'cad' for x in a): raise SystemExit(f'no es una cadena: {a[:8]}')
    return ''.join(x.v for x in a)
def numero(a):
    s = ''.join(x.src for x in a)
    if not re.fullmatch(r'[\d.+*/()eE-]+', s): raise SystemExit(f'no es un número: {s}')
    return repr(float(eval(s)))
def esc(s): return '\\N' if s is None else s.replace('\\', '\\\\').replace('\n', '\\n').replace('\t', '\\t')
TIPOS = re.findall(r'enums_add \(kManPage_type, \d+, (\w+),', (fuente / 'sys/ManPage_enums.h').read_text(encoding='utf-8'))
comunes = {}
piezas((fuente / 'sys/ManPagesM.h').read_text(encoding='utf-8'), comunes)
comunes = {k: v for k, v in comunes.items() if k.startswith('Manual_')}

def convierte(nombre):
    carpeta, n = nombre.split('/')
    t = (fuente / carpeta / f'manual_{n}.cpp').read_text(encoding='utf-8')
    macros = dict(comunes); p = piezas(t, macros)
    cab = t[2:t.index('*/')].rstrip().split('\n')
    s = [f'# paginas/{carpeta}_{n}.txt, sacado de {carpeta}/manual_{n}.cpp de Praat 7.0.04 por generar/genera.py. No editar a mano.', '#'] + [('# ' + re.sub(r'^ ?\* ?', '', l).strip()).rstrip() for l in cab]
    i, paginas, cuadernos, fuera = 0, 0, 0, []
    while i < len(p):
        if p[i].v == 'MAN_BEGIN' and p[i].c == 'id':
            a, i = argumentos(p, i + 1); titulo, autor, fecha = texto(expande(a[0], macros)), texto(expande(a[1], macros)), en_cadena(a[2])
            s.append(f'P\t{esc(titulo)}\t{esc("© " + autor + " " + fecha)}'); paginas += 1
            j = i
            while p[j].v != 'MAN_END' or p[j].c != 'id':
                if p[j].v in ('MAN_BEGIN', 'MAN_PAGES_BEGIN'): raise SystemExit(f'{nombre}: falta MAN_END antes de {p[j]}')
                j += 1
            q = expande(p[i:j], macros); i = j + 1; j = 0
            while j < len(q):
                if q[j].src == '{':
                    a, j = argumentos(q, j)
                    tipo = a[0][-1].v; w, h, dib = numero(a[2]), numero(a[3]), en_cadena(a[4])
                    if [x.src for x in a[0][:-1]] != ['kManPage_type', '::']: raise SystemExit(f'{q[j]}')
                    tx = texto(a[1])
                    if q[j].src == ',': j += 1
                else:
                    tipo = q[j].v; ln = q[j]; a, j = argumentos(q, j + 1); w = h = '0.0'; dib = 'nullptr'
                    if tipo == 'PICTURE': w, h, dib, tx = numero(a[0]), numero(a[1]), en_cadena(a[2]), None
                    elif tipo == 'SCRIPT': w, h, tx = numero(a[0]), numero(a[1]), texto(a[2])
                    elif tipo in TIPOS and len(a) == 1: tx = texto(a[0])
                    else: raise SystemExit(f'{nombre}: {ln} con {len(a)} argumentos')
                if tipo not in TIPOS: raise SystemExit(f'{nombre}: tipo {tipo}')
                s.append(f'p\t{tipo}\t{w}\t{h}\t{"-" if dib == "nullptr" else dib}\t{esc(tx)}')
        elif p[i].v == 'MAN_PAGES_BEGIN' and p[i].c == 'id':
            j = i + 1
            while p[j].v != 'MAN_PAGES_END' or p[j].c != 'id': j += 1
            tx = texto(expande(p[i + 1:j], macros)); i = j + 1; cuadernos += 1
            tx = tx[1:]   # «[1]» de MAN_PAGES_END
            l = tx.split('\n'); s.append(f'Q\t{len(l)}'); s += l
        else: fuera.append(p[i]); i += 1
    return '\n'.join(s) + '\n', paginas, cuadernos, fuera

def rust(s): return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'
def ayudas():
    """Las órdenes DIRECT (HELP…) con el título que abren, y las FORM con la página de su botón «Help»."""
    ordenes, formularios = [], {}
    for f in sorted(fuente.glob('*/*.cpp')):
        t = f.read_text(encoding='utf-8')
        if 'praat' not in f.name: continue
        macros = {}
        try: p = piezas(t, macros, True)
        except (SystemExit, StopIteration, AttributeError) as e: print('sin leer', f.name, e); continue
        ruta = f.relative_to(fuente).as_posix()
        for i, x in enumerate(p):
            if x.c != 'id' or i + 2 >= len(p) or p[i + 1].src != '(': continue
            if x.v == 'DIRECT' and p[i + 2].v.startswith('HELP'):
                a, j = argumentos(p, i + 1); c, _ = argumentos(p, j); c = sum(c, [])
                if c[0].v == 'HELP': tit = texto(argumentos(c, 1)[0][0])
                elif [y.v for y in c[:2]] == ['Melder_help', '(']: tit = texto(argumentos(c, 1)[0][0])
                elif c[0].v == 'Melder_search': tit = ''
                else: raise SystemExit(f'orden HELP no prevista: {a[0]} {c[:6]}')
                ordenes.append((en_cadena(a[0]), tit, ruta))
            elif x.v in ('FORM', 'FORM_READ', 'FORM_SAVE'):
                a, j = argumentos(p, i + 1)
                if len(a) >= 3:
                    try: tit = texto(a[2])
                    except SystemExit: continue
                    if tit is not None: formularios[en_cadena(a[0])] = tit
    return ordenes, formularios
if __name__ == '__main__':
    comprueba = '--comprueba' in sys.argv; sale = {}; tp = tq = 0
    for n in ORDEN:
        s, a, b, fuera = convierte(n); tp += a; tq += b
        sale[f'paginas/{n.replace("/", "_")}.txt'] = s
        # fuera de las páginas solo queda el C++ de los dibujos y de las funciones
        for x in fuera:
            if x.v in TIPOS or x.v.startswith('MAN_'): raise SystemExit(f'{n}: {x} fuera de una página')
    hay = {f.relative_to(fuente).as_posix()[:-4].replace('manual_', '') for f in fuente.glob('*/manual_*.cpp')} - {'fon/exampleSound'}
    if hay != set(ORDEN): raise SystemExit(f'archivos: {hay ^ set(ORDEN)}')
    o, fo = ayudas()
    r = '// SPDX-License-Identifier: GPL-3.0-or-later\n//! Hecho por generar/genera.py a partir de los praat_*.cpp de Praat 7.0.04 (Paul Boersma, David Weenink y otros). No editar a mano.\n'
    r += '/// (función de la orden, título de la página que abre, archivo), en orden alfabético. Sin título: abre la búsqueda (Melder_search).\npub static ORDENES_HELP: &[(&str, &str, &str)] = &[\n' + ''.join(f'    ({rust(a)}, {rust(b)}, {rust(c)}),\n' for a, b, c in sorted(o)) + '];\n'
    r += '/// (función de la orden, página del botón «Help» de su ventana de argumentos), en orden alfabético.\npub static AYUDA_DE_FORMULARIOS: &[(&str, &str)] = &[\n' + ''.join(f'    ({rust(a)}, {rust(b)}),\n' for a, b in sorted(fo.items())) + '];\n'
    sale['src/ayudas.rs'] = r
    r = '// SPDX-License-Identifier: GPL-3.0-or-later\n//! Hecho por generar/genera.py. No editar a mano.\n/// Los textos de paginas/, en el orden en que praat_uvafon_init añade los manuales.\npub static PAGINAS: &[(&str, &str)] = &[\n'
    r += ''.join(f'    ({rust(n)}, include_str!("../paginas/{n.replace("/", "_")}.txt")),\n' for n in ORDEN) + '];\n'
    sale['src/paginas.rs'] = r
    for f, s in sale.items():
        b = s.encode('utf-8')
        if comprueba:
            if (aqui / f).read_bytes() != b: raise SystemExit(f'{f} no coincide con la fuente')
        else: (aqui / f).write_bytes(b)
    print(f'{len(ORDEN)} archivos, {tp} páginas MAN_BEGIN y {tq} bloques de cuadernos; {len(o)} órdenes HELP; {len(fo)} formularios con página de ayuda')
