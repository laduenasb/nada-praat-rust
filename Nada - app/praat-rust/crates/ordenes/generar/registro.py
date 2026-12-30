# SPDX-License-Identifier: GPL-3.0-or-later
"""Registro de las órdenes de Praat 7.0.04, sacado de los praat_*.cpp. Escribe ../src/registro.txt.

Es un preprocesador de C pequeño (macros, #, ##, #if) más un intérprete de las funciones praat_*_init:
las ejecuta en el orden del programa, con sus argumentos y sus `if (klas == …)`, así que el registro
sale con las mismas órdenes, en el mismo orden y con los mismos huecos que en la memoria de Praat.
Falla ante cualquier macro, función o instrucción que no conozca.
"""
import ast, collections, pathlib, re, sys
sys.setrecursionlimit(10000)
aqui = pathlib.Path(__file__).resolve().parent
SRC = aqui.parents[4] / 'Laboratorio/praat-fuente'
def falla(que, t=None): raise SystemExit(f'{que}' + (f'  [{t.f}:{t.l}]' if t is not None else ''))

# ---------------------------------------------------------------- léxico y preprocesador
class T:
    __slots__ = 's', 'k', 'f', 'l', 'b', 'no'
    def __init__(self, s, k, f, l, b, no=frozenset()): self.s, self.k, self.f, self.l, self.b, self.no = s, k, f, l, b, no
    def en(self, o): return T(self.s, self.k, o.f, o.l, self.b, self.no)
    def __repr__(self): return self.s
LEX = re.compile(r'''(?P<sp>[ \t\f\r]+|\\\n)|(?P<nl>\n)|(?P<c>//[^\n]*|/\*.*?\*/)|(?P<str>(?:U|u8|u|L)?"(?:[^"\\\n]|\\.)*")|(?P<ch>(?:U|u8|u|L)?'(?:[^'\\\n]|\\.)+')
|(?P<num>\.?\d(?:[\w.]|'\d|(?<=[eE])[+-])*)|(?P<id>[A-Za-z_]\w*)|(?P<op>\#\#|->|::|\+\+|--|<<=|>>=|<=|>=|==|!=|&&|\|\||[-+*/%&|^]=|<<|.)''', re.S | re.X)
def lexico(texto, f):
    """Lista de líneas lógicas de tokens."""
    lineas, act, l, b = [], [], 1, False
    for m in LEX.finditer(texto):
        k, s = m.lastgroup, m[0]
        if k == 'nl': lineas.append(act); act = []; b = False
        elif k in ('sp', 'c'): b = True
        else: act.append(T(s, k, f, l, b)); b = False
        l += s.count('\n')
    lineas.append(act)
    return lineas

DEFINIDAS = {'_WIN32': '1', 'motif': '1', 'gdi': '1', 'directx': '0', 'cocoa': '0', 'gtk': '0', 'cairo': '0', 'quartz': '0', 'WINVER': '1', 'UNICODE': '1'}
NO_DEFINIDAS = {'NO_GRAPHICS', 'NO_GUI', 'NO_AUDIO', 'NO_NETWORK', 'macintosh', 'UNIX', 'linux', 'HAVE_PULSEAUDIO', 'chrome', '__cplusplus', 'raspberrypi'}
def condicion(ts, macros):
    r, i = [], 0
    while i < len(ts):
        t = ts[i]
        if t.s == 'defined':
            j = i + 1; par = ts[j].s == '('
            n = ts[j + 1].s if par else ts[j].s
            if n not in DEFINIDAS and n not in NO_DEFINIDAS and n not in macros: falla(f'#if con nombre desconocido {n}', t)
            r.append(str(int(n in DEFINIDAS or n in macros))); i = j + (3 if par else 1); continue
        if t.k == 'id':
            if t.s not in DEFINIDAS and t.s not in NO_DEFINIDAS and t.s not in macros: falla(f'#if con nombre desconocido {t.s}', t)
            r.append(DEFINIDAS.get(t.s, '0') if t.s not in macros else macros[t.s][2][0].s)
        else: r.append({'||': ' or ', '&&': ' and ', '!': ' not '}.get(t.s, t.s))
        i += 1
    return bool(eval(''.join(r)))

def expande(ts, macros):
    """Expansión de macros con conjuntos de ocultación."""
    sal, pila = [], list(reversed(ts))
    while pila:
        t = pila.pop()
        m = macros.get(t.s) if t.k == 'id' and t.s not in t.no else None
        if m is None: sal.append(t); continue
        params, cuerpo = m[1], m[2]
        if params is None:
            pila.extend(reversed([T(x.s, x.k, t.f, t.l, x.b, t.no | x.no | {t.s}) for x in cuerpo])); continue
        if not pila or pila[-1].s != '(': sal.append(t); continue
        pila.pop(); args, a, n = [], [], 1
        while True:
            if not pila: falla(f'paréntesis sin cerrar en {t.s}', t)
            x = pila.pop()
            if x.s in '([{' and x.k == 'op': n += 1
            elif x.s in ')]}' and x.k == 'op':
                n -= 1
                if n == 0: args.append(a); break
            if x.s == ',' and n == 1 and not (params and params[-1] == '...' and len(args) >= len(params) - 1): args.append(a); a = []; continue
            a.append(x)
        nombres = ['__VA_ARGS__' if p == '...' else p for p in params]
        if len(args) != len(nombres) and not (len(nombres) == 0 and args == [[]]):
            if not (params and params[-1] == '...' and len(args) == len(params) - 1): falla(f'{t.s}: {len(args)} argumentos, se esperaban {len(nombres)}', t)
            args.append([])
        val = dict(zip(nombres, args)); r, i = [], 0
        while i < len(cuerpo):
            x = cuerpo[i]
            if x.s == '#' and i + 1 < len(cuerpo) and cuerpo[i + 1].s in val:
                txt = ''.join((' ' if z.b and q else '') + z.s for q, z in enumerate(val[cuerpo[i + 1].s]))
                r.append(T('"' + txt.replace('\\', '\\\\').replace('"', '\\"') + '"', 'str', t.f, t.l, x.b)); i += 2; continue
            if x.s == '##' and r and i + 1 < len(cuerpo):
                y = cuerpo[i + 1]; der = list(val[y.s]) if y.s in val else [y]
                if der:
                    izq = r.pop()
                    r.append(T(izq.s + der[0].s, 'id' if izq.k == 'id' else izq.k, t.f, t.l, izq.b)); r.extend(z.en(t) for z in der[1:])
                i += 2; continue
            if x.s in val:
                sin = i + 1 < len(cuerpo) and cuerpo[i + 1].s == '##'
                r.extend(z.en(t) for z in (val[x.s] if sin else expande(val[x.s], macros)))
            else: r.append(x.en(t))
            i += 1
        pila.extend(reversed([T(x.s, x.k, x.f, x.l, x.b, x.no | t.no | {t.s}) for x in r]))
    return sal

def preprocesa(f, base):
    macros, sal, pila, pend = dict(base), [], [], []
    activo = lambda: all(x[0] for x in pila)
    def vacia():
        if pend: sal.extend(expande(pend, macros)); pend.clear()
    for ln in lexico((SRC / f).read_text(encoding='utf8', errors='replace'), f):
        if not (ln and ln[0].s == '#'):
            if activo(): pend.extend(ln)
            continue
        if len(ln) == 1: continue
        d = ln[1].s
        # pila: [parte activa, alguna rama ya tomada]
        if d in ('if', 'ifdef', 'ifndef'):
            if not activo(): pila.append([False, True]); continue
            if d == 'if': v = condicion(ln[2:], macros)
            else:
                n = ln[2].s
                if n not in DEFINIDAS and n not in NO_DEFINIDAS and n not in macros and not re.fullmatch(r'_\w+_h_', n): falla(f'#ifdef de nombre desconocido {n}', ln[1])
                v = (n in DEFINIDAS or n in macros) == (d == 'ifdef')
            pila.append([v, v])
        elif d in ('else', 'elif'):
            v = not pila[-1][1] and (d == 'else' or condicion(ln[2:], macros))
            pila[-1] = [v, v or pila[-1][1]]
        elif d == 'endif': pila.pop()
        elif activo():
            vacia()
            if d == 'define':
                n = ln[2]
                if len(ln) > 3 and ln[3].s == '(' and not ln[3].b:
                    c = next(i for i, x in enumerate(ln) if x.s == ')'); macros[n.s] = (n.s, [x.s for x in ln[4:c] if x.s != ',' ] if '...' not in ''.join(x.s for x in ln[4:c]) else [x for x in re.split(',', ''.join(x.s for x in ln[4:c]))], ln[c + 1:])
                else: macros[n.s] = (n.s, None, ln[3:])
            elif d == 'undef': macros.pop(ln[2].s, None)
            elif d not in ('include', 'pragma', 'error'): falla(f'directiva #{d}', ln[1])
    vacia()
    return sal, macros

# ---------------------------------------------------------------- tablas
def cad(t):
    s = t.s[t.s.index('"'):]
    return ast.literal_eval(re.sub(r'\\(?![nrt"\\0-7xuU\'])', r'\\\\', s))
def lee_enums():
    r = {}
    for f in sorted(SRC.glob('*/*enums.h')):
        if f.name == 'enums.h': continue
        for ln in lexico(f.read_text(encoding='utf8'), f.relative_to(SRC).as_posix()):
            if not ln or not ln[0].s.startswith('enums_'): continue
            a = argumentos(ln, 1)[0]; n = a[0][0].s
            txt = lambda q: ''.join(cad(x) for x in q)
            if ln[0].s == 'enums_begin': r[n] = {'min': int(a[1][0].s), 'v': {}, 'o': []}
            elif ln[0].s == 'enums_add': r[n]['v'][a[2][0].s] = int(a[1][0].s); r[n]['o'].append((int(a[1][0].s), txt(a[3])))
            elif ln[0].s == 'enums_alt': r[n]['o'].append((r[n]['v'][a[1][0].s], '\x01' + txt(a[2])))
            elif ln[0].s == 'enums_end': r[n]['v'] |= {'MAX': int(a[1][0].s), 'DEFAULT': int(a[2][0].s) if a[2][0].s.isdigit() else r[n]['v'][a[2][0].s], 'MIN': r[n]['min']}
            else: falla(ln[0].s, ln[0])
    return r
def argumentos(ts, i):
    """Argumentos de la llamada cuyo paréntesis está en i; devuelve (lista, índice tras el cierre)."""
    if ts[i].s != '(': falla(f'se esperaba ( tras {ts[i-1].s}', ts[i])
    args, a, n, j = [], [], 0, i
    while True:
        x = ts[j]
        if x.k == 'op' and x.s in '([{':
            n += 1
            if n > 1: a.append(x)
        elif x.k == 'op' and x.s in ')]}':
            n -= 1
            if n == 0:
                if a or args: args.append(a)
                return args, j + 1
            a.append(x)
        elif x.s == ',' and n == 1: args.append(a); a = []
        else: a.append(x)
        j += 1
def bloque(ts, i):
    n, j = 0, i
    while ts[j].s != '{': j += 1   # en un caso Praat escribe un campo antes de la llave
    while True:
        if ts[j].k == 'op': n += (ts[j].s == '{') - (ts[j].s == '}')
        j += 1
        if n == 0: return j
def texto(ts): return ' '.join(x.s for x in ts)

ENUMS = lee_enums()
TITULO = 'Praat'
def cadena(ts, env=None, donde=None):
    """Valor de una expresión de cadena constante; None si es nullptr; '=expr' si depende de la ejecución."""
    if len(ts) == 1 and ts[0].s in ('nullptr', '0'): return None
    if ts and all(x.k == 'str' for x in ts): return ''.join(cad(x) for x in ts)
    e = texto(ts)
    if e in GLOBALES: return GLOBALES[e]
    m = re.fullmatch(r'(\w+) \[ (\d+) \]', e)
    if m:
        for f in SRC.glob('*/*.*'):
            if f.suffix in ('.h', '.cpp'):
                w = re.search(rf'\b{m[1]} *\[[^\]]*\]\s*=?\s*{{(.*?)}}', f.read_text(encoding='utf8', errors='replace'), re.S)
                if w: GLOBALES.update({f'{m[1]} [ {i} ]': z for i, z in enumerate(re.findall(r'U"((?:[^"\\\n]|\\.)*)"', w[1]))}); return GLOBALES[e]
    if ts and ts[0].s == 'Melder_cat':
        a, _ = argumentos(ts, 1)
        q = [{'Melder_upperCaseAppName ( )': TITULO}.get(texto(x)) or cadena(x) for x in a]
        if all(q) and not any(x.startswith('=') for x in q): return ''.join(q)
    if e == 'itemTitle_about . string': return 'About ' + TITULO
    if e in EXPRESIONES: return '=' + e
    falla(f'cadena no constante: {e}', ts[0] if ts else donde)
EXPRESIONES = set()
GLOBALES = {}
for f in [*SRC.glob('*/praat_*.cpp'), *SRC.glob('*/praat*.h')]:
    for m in re.finditer(r'(?:conststring32\s+|char32\s+const\s*\*\s*|char32\s+)(\w+)(?:\s*\[\s*\])?\s*=\s*U"((?:[^"\\\n]|\\.)*)"\s*;', f.read_text(encoding='utf8', errors='replace')): GLOBALES[m[1]] = m[2]

# Campos de formulario: macro -> (tipo, posiciones de variable, etiqueta, valor)
CAMPOS = {m: m for m in 'REAL REAL_OR_UNDEFINED NONNEGATIVE POSITIVE INTEGER NATURAL0 NATURAL1 WORD SENTENCE FORMULA INFILE OUTFILE FOLDER COLOUR CHANNEL TEXTFIELD'.split()}
CAMPOS['NATURAL'] = 'NATURAL1'; CAMPOS['TEXTFIELD'] = 'TEXT'
VECT = {m: m for m in 'REALVECTOR POSITIVEVECTOR INTEGERVECTOR NATURAL0VECTOR NATURAL1VECTOR'.split()}; VECT['NATURALVECTOR'] = 'NATURAL1VECTOR'
FIJA = {'SET_REAL', 'SET_INTEGER', 'SET_BOOLEAN', 'SET_OPTION', 'SET_STRING', 'SET_ENUM', 'SET_LIST'}
SIN_VALOR = {'HEADING', 'COMMENT', 'CAPTION', 'MUTABLE_COMMENT'}
MODELOS = {'CREATE_ONE', 'CREATE_MULTIPLE', 'INFO_NONE', 'PRAAT', 'PREFS', 'WARNING', 'GRAPHICS_NONE', 'PLAY_NONE', 'RECORD_ONE', 'READ_ONE', 'READ_MULTIPLE', 'QUERY_NONE_FOR_REAL', 'QUERY_NONE_FOR_COMPLEX', 'QUERY_GRAPHICS_FOR_REAL', 'HELP', 'FIND_ONE', 'FIND_TWO', 'FIND_ALL',
    'FIND_ONE_AND_ONE', 'LOOP', 'END_NO_NEW_DATA', 'END_WITH_NEW_DATA'}
def es_modelo(s): return s in MODELOS or re.match(r'(CONVERT|COMBINE|QUERY|MODIFY|GRAPHICS|INFO|SAVE|APPEND|EDITOR|PLAY|MOVIE|CREATION_WINDOW|SINGLETON|FIND)_', s) and not s.endswith('_END') and '__' not in s

ORDENES = {}   # nombre de la función -> dict
def orden(tipo, ts, i, cuerpo_fin):
    """ts[i] es FORM/DIRECT/…; registra la función y devuelve nada."""
    a, j = argumentos(ts, i + 1); t = ts[i]
    n = a[0][0].s
    o = dict(tipo=tipo, nombre=n, f=t.f, l=t.l, titulo=(cadena(a[1], donde=t) if len(a) > 1 else None), campos=[], modelo='', alt='')
    if tipo == 'FORM_SAVE': o['ext'] = cadena(a[3], donde=t)
    if tipo == 'FORM':
        while True:
            x = ts[j]
            if x.s in ('{', '}', ';'): j += 1; continue
            if x.s == 'OK': j += 1; break
            if x.s in ('static', 'int', 'integer', 'structMelderFile', 'constSTRVEC', 'autoSTRVEC', 'conststring32', 'MelderFolder_getFile', 'static_assert', 'constexpr', 'const', 'LOOP', 'if'):
                while ts[j].s != ';': j += 1
                continue
            if x.s == 'for':   # for (…) OPTION (texto) / UiForm_addReal (…)
                cab, j = argumentos(ts, j + 1)
                if ts[j].s == '{': j += 1
                b, j2 = argumentos(ts, j + 1); m = ts[j].s; j = j2
                q = next((z for z in b[-1 if m == 'OPTION' else 3] if z.s.endswith('_getText')), None)
                txt = [w for k_, w in ENUMS[q.s[:-8]]['o'] if w[0] != '\x01' and int(k_) >= 1] if q else None   # los bucles empiezan en 1
                if m == 'OPTION': o['campos'] += [['O', w] for w in txt] if q else [['OX', texto(b[0])]]
                elif m == 'UiForm_addReal' and q: o['campos'] += [['REAL', f'muscles[{i + 1}]', w, '0.0'] for i, w in enumerate(txt)]
                else: falla(f'{n}: bucle desconocido {m}', x)
                continue
            if x.s in ('Melder_getHomeDir', 'Melder_sprint', 'NUMfindFirst'): _, j = argumentos(ts, j + 1); continue
            if x.k != 'id' or ts[j + 1].s != '(': falla(f'{n}: campo desconocido «{x.s} {ts[j+1].s} {ts[j+2].s}»', x)
            b, j = argumentos(ts, j + 1); m = x.s; C = o['campos']
            if m in CAMPOS: C.append([CAMPOS[m], texto(b[0]), cadena(b[1]), valor(b[2], n)])
            elif m in VECT: C.append([VECT[m], texto(b[0]), cadena(b[1]), valor(b[3], n), texto(b[2])])
            elif m == 'REALMATRIX': C.append(['REALMATRIX', texto(b[0]), cadena(b[1]), '=' + texto(b[2])])
            elif m == 'STRINGARRAY': C.append(['STRINGARRAY', texto(b[0]), cadena(b[1]), '=' + ','.join(texto(q) for q in b[2:])])
            elif m == 'STRINGARRAY_LINES': C.append(['STRINGARRAY', texto(b[1]), cadena(b[2]), '=' + ','.join(texto(q) for q in b[3:])])
            elif m == 'BOOLEAN':
                v = texto(b[2])
                if v not in ('true', 'false', '0', '1', 'U"yes"', 'U"no"', 'U"on"', 'U"off"') and not re.fullmatch(r'\w+ :: \w+', v): falla(f'{n}: BOOLEAN {v}', x)
                C.append(['BOOLEAN', texto(b[0]), cadena(b[1]), '0' if v in ('false', '0') else '=' + v if '::' in v else '1'])   # una cadena también es «verdadero» en C++
            elif m in ('CHOICE', 'OPTIONMENU', 'CHOICESTR', 'OPTIONMENUSTR'): C.append([m, texto(b[0]), cadena(b[1]), texto(b[2]), '1'])
            elif m in ('CHOICEx', 'OPTIONMENUx'): C.append([m[:-1], texto(b[0]), cadena(b[1]), texto(b[2]), texto(b[3])])
            elif m == 'OPTION': C.append(['O', cadena(b[0])])
            elif m in ('CHOICE_ENUM', 'OPTIONMENU_ENUM', 'OPTIONMENU_ENUMSTR'):
                e, v = b[0][0].s, b[3][-1].s
                if e not in ENUMS: falla(f'enum {e}', x)
                if v not in ENUMS[e]['v']: falla(f'enum {e}::{v}', x)
                C.append([m.replace('OPTIONMENU_', 'OPTIONMENU ').replace('CHOICE_', 'CHOICE ').split()[0] + ('_ENUMSTR' if m.endswith('STR') else '_ENUM'), texto(b[1]), cadena(b[2]), str(ENUMS[e]['v'][v]), e])
            elif m in ('LIST', 'LISTSTR'): C.append([m, texto(b[0]), cadena(b[1]), texto(b[3]), texto(b[2])])
            elif m == 'LISTNUMSTR': C.append([m, texto(b[0]) + ' ' + texto(b[1]), cadena(b[2]), texto(b[4]), texto(b[3])])
            elif m in SIN_VALOR: pass
            else: falla(f'{n}: macro de campo desconocida {m}', x)
        while ts[j].s not in ('DO', 'DO_ALTERNATIVE'): j += 1
        if ts[j].s == 'DO_ALTERNATIVE': b, j = argumentos(ts, j + 1); o['alt'] = b[0][0].s
        else: j += 1
    for q in range(j, cuerpo_fin):
        if ts[q].k == 'id' and es_modelo(ts[q].s):
            o['modelo'] = ts[q].s
            if ts[q + 1].s == '(': o['modelo'] += ' ' + ' '.join(texto(z) for z in argumentos(ts, q + 1)[0][:4])
            break
    if n in ORDENES: falla(f'{n} definida dos veces', t)
    ORDENES[n] = o
def valor(ts, n):
    e = texto(ts)
    if ts and all(x.k == 'str' for x in ts): return ''.join(cad(x) for x in ts)
    return '=' + e   # depende de la ejecución; en un guion no se usa, porque todo argumento es obligatorio

# ---------------------------------------------------------------- lectura de los archivos
FUNCIONES = {}
BASE = {}
def lee():
    base = {}
    for h in ('sys/praat.h', 'sys/Gui.h', 'fon/praat_TimeFunction.h', 'fon/praat_TimeVector.h'):
        _, m = preprocesa(h, {}); base |= {k: v for k, v in m.items() if k.startswith(('GuiMenu_', 'praat_Time', 'INCLUDE_'))}
    BASE.update(base)
    # Estos no definen órdenes; sys/praat.cpp solo añade «Quit», que se pone a mano al final.
    sin = {'sys/praat_script.cpp', 'sys/praat_library.cpp', 'sys/praat_logo.cpp', 'sys/praat_statistics.cpp', 'sys/praat_menuCommands.cpp', 'sys/praat_actions.cpp'}
    archivos = [f for f in sorted(f.relative_to(SRC).as_posix() for f in SRC.glob('*/praat_*.cpp')) if f not in sin]
    for f in SRC.glob('*/*.cpp'):
        r = f.relative_to(SRC).as_posix()
        if r not in archivos and r not in sin | {'sys/praat.cpp', 'fon/manual_programming.cpp', 'sys/ScriptEditor.cpp'} and re.search(r'\bpraat_add(Action\d|MenuCommand)\b', f.read_text(encoding='utf8', errors='replace')): falla(f'{r} también añade órdenes')
    for f in archivos:
        ts, _ = preprocesa(f, base); i = 0
        while i < len(ts):
            t = ts[i]
            if t.s in ('FORM', 'DIRECT', 'FORM_READ', 'FORM_SAVE') and ts[i + 1].s == '(':
                j = argumentos(ts, i + 1)[1]; k = bloque(ts, j); orden(t.s, ts, i, k); i = k; continue
            if t.s == '{': i = bloque(ts, i); continue
            if t.k == 'id' and t.s.startswith('praat_') and ts[i + 1].s == '(':
                a, j = argumentos(ts, i + 1)
                if ts[j].s == '{':
                    k = bloque(ts, j); FUNCIONES[t.s] = ([p[-1].s for p in a if len(p) > 1], ts[j:k], f); i = k; continue
            i += 1

# ---------------------------------------------------------------- ejecución de las funciones praat_*_init
MENU, ACCION, RECONOCE, CLASES, OTROS = [], [], [], [], []
IGNORA = {'classSpeechSynthesizer_initClass', 'Melder_stopwatch', 'Melder_setRecordProc', 'Melder_setRecordFromFileProc', 'Melder_setPlayProc', 'Melder_setPlayReverseProc', 'Melder_setPublishPlayedProc', 'trace', 'Preferences_addBool', 'Data_setPublishProc', 'Melder_setSearchProc', 'MelderString_append', 'Preferences_addInt', 'Preferences_addEnum', 'Preferences_addInteger', 'Preferences_addDouble', 'Preferences_addString'}
def num(ts, env):
    e = ''.join(x.s for x in ts)
    if re.fullmatch(r"U?'.'", e): return ord(e[-2])
    m = re.sub(r"U?'(.)'", lambda m: str(ord(m[1])), re.sub(r"(?<=[0-9A-Fa-f])'(?=[0-9A-Fa-f]{4})", '', e))
    if re.fullmatch(r'[0-9xA-Fa-f|()<+ ]+', m): return eval(m)
    falla(f'número no constante: {e}', ts[0])
def clase(ts, env):
    e = texto(ts)
    if e in env: return env[e]
    if e == 'nullptr': return None
    if re.fullmatch(r'class\w+', e): return e[5:]
    falla(f'clase desconocida: {e}', ts[0])
def arregla(c, n):
    q = sorted([(a, b) for a, b in zip(c[:3], n[:3]) if a], key=lambda z: z[0])
    q += [(None, 0)] * (3 - len(q)) + [(c[3], n[3])]
    return [a for a, _ in q], [b for _, b in q]
def reparte(titulo, despues, flags, pon):
    """El « || » de los títulos: nombre actual y nombres antiguos ocultos."""
    partes = [None] if titulo is None else titulo.split(' || ')
    if len(partes) > 1 and flags < 8: flags *= 0x10000
    for q, p in enumerate(partes): pon(p, flags | (0x80000 if q else 0))
def banderas(flags):
    prof, oculto, inocultable = flags, False, False
    if flags > 7: prof = (flags & 0x70000) >> 16; inocultable = bool(flags & 0x100000); oculto = bool(flags & 0x80000) and not inocultable
    return prof, oculto
def cb(ts):
    n = texto(ts)
    if n in ('nullptr', '0'): return None
    if n not in ORDENES:
        if n == 'DO_Quit': return n
        falla(f'función de orden desconocida {n}', ts[0])
    return n
def pon_accion(t, a, env):
    k = (len(a) - 4) // 2
    c = [clase(a[2 * i], env) for i in range(k)] + [None] * (4 - k); n = [num(a[2 * i + 1], env) for i in range(k)] + [0] * (4 - k)
    c, n = arregla(c, n); tit, desp, fl, f = cadena(a[-4], donde=t), cadena(a[-3], donde=t), num(a[-2], env), cb(a[-1])
    def pon(p, fl):
        pos = len(ACCION)
        if desp:
            q = [i for i, z in enumerate(ACCION) if z['c'] == c and z['t'] == desp]
            if not q: OTROS.append(f'orden de acción «{p}» sin «{desp}» previa: Praat no la añade'); return
            pos = q[0] + 1
        pr, oc = banderas(fl); ACCION.insert(pos, dict(c=c, n=n, t=p, p=pr, o=oc, f=f, d=f'{t.f}:{t.l}'))
    reparte(tit, desp, fl, pon)
def pon_menu(t, a, env):
    v, m, tit, desp, fl, f = cadena(a[0], donde=t), cadena(a[1], donde=t), cadena(a[2], donde=t), cadena(a[3], donde=t), num(a[4], env), cb(a[5])
    def pon(p, fl):
        pos = len(MENU)
        if desp:
            q = [i for i, z in enumerate(MENU) if (z['v'], z['m'], z['t']) == (v, m, desp)]
            if not q: OTROS.append(f'orden de menú «{p}» sin «{desp}» previa: Praat no la añade'); return
            pos = q[0] + 1
        pr, oc = banderas(fl); MENU.insert(pos, dict(v=v, m=m, t=p, p=pr, o=oc, f=f, d=f'{t.f}:{t.l}'))
    reparte(tit, desp, fl, pon)
def cond(ts, env):
    e = texto(ts)
    m = re.fullmatch(r'(\w+) (==|!=) class(\w+)', e)
    if m and m[1] in env: return (env[m[1]] == m[3]) == (m[2] == '==')
    if e in VERDAD: return VERDAD[e]
    r = re.split(r' (\|\||&&) ', e)
    if len(r) > 1 and len(set(r[1::2])) == 1:
        v = [cond_txt(x, env) for x in r[::2]]; return any(v) if r[1] == '||' else all(v)
    falla(f'condición desconocida: {e}', ts[0])
def cond_txt(e, env):
    if e in VERDAD: return VERDAD[e]
    m = re.fullmatch(r'(\w+) (==|!=) class(\w+)', e)
    if m and m[1] in env: return (env[m[1]] == m[3]) == (m[2] == '==')
    falla(f'condición desconocida: {e}')
VERDAD = {'! showPictureWindowAtStartUp': True, 'showPictureWindowAtStartUp': False, '! theCurrentPraatApplication -> batch': False, 'theCurrentPraatApplication -> batch': True, 'Melder_debug != 0': False}
PENDIENTES = set()
def ejecuta(nombre, args):
    if nombre not in FUNCIONES: falla(f'función de registro desconocida {nombre}')
    par, ts, f = FUNCIONES[nombre]
    if len(par) != len(args): falla(f'{nombre}: parámetros {par} / {args}')
    instrucciones(ts, 1, len(ts) - 1, dict(zip(par, args)))
def una(ts, i, fin, env, hacer):
    """Una instrucción desde i; devuelve el índice siguiente."""
    t = ts[i]
    if t.s == ';': return i + 1
    if t.s == '{':
        j = bloque(ts, i)
        if hacer: instrucciones(ts, i + 1, j - 1, env)
        return j
    if t.s == 'if':
        a, j = argumentos(ts, i + 1); v = hacer and cond(a[0], env)
        j = una(ts, j, fin, env, hacer and v)
        if j < fin and ts[j].s == 'else': j = una(ts, j + 1, fin, env, hacer and not v)
        return j
    j, n = i, 0
    while ts[j].s != ';' or n:
        if ts[j].k == 'op': n += (ts[j].s in '([{') - (ts[j].s in ')]}')
        j += 1
        if j >= fin: falla(f'instrucción sin fin: {t.s}', t)
    if hacer: simple(ts[i:j], env)
    return j + 1
def instrucciones(ts, i, fin, env):
    while i < fin: i = una(ts, i, fin, env, True)
def simple(q, env):
    t = q[0]
    if t.s in ('extern', 'static', 'integer', 'const', 'int', 'double'): return
    # botones = praat_addMenuCommand (…)
    for k, x in enumerate(q):
        if x.s == '=' and k + 1 < len(q) and q[k + 1].s == 'praat_addMenuCommand': q = q[k + 1:]; t = q[0]; break
    if len(q) < 3 or q[1].s != '(':
        if t.s in ('GuiScrolledWindow', 'GuiDrawingArea', 'margin', 'resolution', 'x', 'y', 'scrollWindow', 'drawingArea', 'dialog', 'praat_picture', 'goodiesMenu', 'preferencesMenu', 'technicalMenu', 'theCurrentPraatPicture', 'width', 'height') or t.s.startswith('struct') or q[1].s == '->': return
        falla(f'instrucción desconocida: {texto(q)[:80]}', t)
    a, _ = argumentos(q, 1); n = t.s
    if n in IGNORA or n.startswith(('manual_', 'Preferences_', 'struct', 'Graphics_', 'Gui')) or n.endswith('_f_preferences') or n.endswith('_preferences') or n.endswith('_prefs'): return
    if n in ('praat_addAction1', 'praat_addAction2', 'praat_addAction3', 'praat_addAction4'):
        if len(a) != 2 * int(n[-1]) + 4: falla(f'{n} con {len(a)} argumentos', t)
        return pon_accion(t, a, env)
    if n == 'praat_addMenuCommand': return pon_menu(t, a, env)
    if n == 'praat_addFixedButtonCommand':
        MENU.append(dict(v='Objects', m='', t=cadena(a[1]), p=0, o=False, f=cb(a[2]), d=f'{t.f}:{t.l}', fijo=True)); return
    if n == 'praat_removeAction':
        c, _ = arregla([clase(x, env) for x in a[:3]] + [None], [0] * 4); tit = cadena(a[3], donde=t)
        r = [i for i, z in enumerate(ACCION) if z['c'] == c and z['t'] == tit]
        if r: del ACCION[r[0]]
        else: falla(f'praat_removeAction de algo que no existe: {tit}', t)
        return
    if n == 'Thing_recognizeClassesByName': CLASES.extend((clase(x, env), clase(x, env)) for x in a); return
    if n == 'Thing_recognizeClassByOtherName': CLASES.append((clase(a[0], env), cadena(a[1]))); return
    if n == 'Data_recognizeFileType': RECONOCE.append(texto(a[0])); return
    if n in FUNCIONES: return ejecuta(n, [clase(x, env) if texto(x) in env or texto(x).startswith('class') or texto(x) == 'nullptr' else '*' for x in a])
    if t.f == 'sys/praat_picture.cpp' and re.match(r'Picture_|update\w+Menu', n): return
    falla(f'llamada desconocida: {n}', t)

if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf8')
    lee()
    print(len(ORDENES), 'funciones de orden')
    for f, a in (('praat_addMenus', ['*']), ('praat_addFixedButtons', ['*']), ('praat_picture_init', ['*']), ('praat_uvafon_init', []), ('praat_addMenus2', [])): ejecuta(f, a)
    for tit, oc in (('-- quit --', 0), ('Quit Praat', 0), ('Quit', 1)):   # sys/praat.cpp, praat_run ()
        MENU.append(dict(v='Objects', m='Praat', t=tit, p=0, o=bool(oc), f=None if tit[0] == '-' else 'DO_Quit', d='sys/praat.cpp:2101'))
    ORDENES['DO_Quit'] = dict(tipo='FORM', nombre='DO_Quit', f='sys/praat.cpp', l=0, titulo='Confirm Quit', campos=[], modelo='', alt='')
    esc = lambda s: '\\N' if s is None else s.replace('\\', '\\\\').replace('\t', '\\t').replace('\n', '\\n')
    fila = lambda *a: '\t'.join(esc(x) if x is None or isinstance(x, str) else str(int(x)) for x in a)
    sal = ['# Generado por generar/registro.py desde los praat_*.cpp de Praat 7.0.04 (GPL). No editar.',
           '# F función tipo archivo línea título modelo alternativa/extensión · f tipo variable etiqueta valor [extra] · o opción · M menú · A acción · E enum · R reconocedor · K clase, otro nombre']
    usados = {z['f'] for z in MENU + ACCION if z['f']} | {o['alt'] for o in ORDENES.values() if o['alt']}
    enums = set()
    for n, o in ORDENES.items():
        if n not in usados: OTROS.append(f'función sin menú: {n} [{o["f"]}:{o["l"]}]')
        sal.append(fila('F', n, o['tipo'], o['f'], o['l'], o['titulo'], o['modelo'], o['alt'] or o.get('ext')))
        for c in o['campos']:
            if c[0] == 'O': sal.append(fila('o', c[1]))
            elif c[0] == 'OX': sal.append(fila('ox', c[1]))
            else:
                sal.append(fila('f', *c))
                if c[0].endswith(('_ENUM', '_ENUMSTR')): enums.add(c[4])
    for e in sorted(enums):
        sal.append(fila('E', e, ENUMS[e]['min'], ENUMS[e]['v']['DEFAULT']))
        for v, w in ENUMS[e]['o']: sal.append(fila('e', v, w[1:] if w[0] == '\x01' else w, w[0] == '\x01'))
    for z in MENU: sal.append(fila('M', z['v'], z['m'], z['t'], z['p'], z['o'], z['f'], z['d'], 'fijo' in z))
    for z in ACCION: sal.append(fila('A', z['t'], z['p'], z['o'], z['f'], z['d'], *[x for q in zip(z['c'], z['n']) if q[0] for x in (q[0], str(q[1]))]))
    for r in RECONOCE: sal.append(fila('R', r))
    for a, b in CLASES: sal.append(fila('K', a, b))
    (aqui.parent / 'src/registro.txt').write_text('\n'.join(sal) + '\n', encoding='utf8', newline='\n')
    m, a = [z for z in MENU if z['f']], [z for z in ACCION if z['f']]
    print(f'{len(ORDENES)} funciones; {len(m)} órdenes de menú y {len(a)} de acción, con {sum(z["o"] for z in m + a)} nombres ocultos o antiguos; {len(m + a) - sum(z["o"] for z in m + a)} visibles')
    # Comparación con la lista de cobertura
    cob = [l.split('\t') for l in (aqui.parents[2] / 'cobertura/ordenes.tsv').read_text(encoding='utf8').splitlines()[1:]]
    faltan = [l for l in cob if l[3] not in usados and l[3] != '0']
    print(f'cobertura/ordenes.tsv: {len(cob)} filas; {len([l for l in cob if l[3] == "0"])} no son órdenes (separadores); {len(faltan)} funciones que no están en el registro:')
    for l in faltan: print('  ', l[0], '|', l[1], '|', l[2], l[3])
    if '-v' in sys.argv:
        for x in OTROS: print(x)
