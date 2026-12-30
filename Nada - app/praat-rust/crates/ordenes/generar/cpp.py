# SPDX-License-Identifier: GPL-3.0-or-later
"""Primer borrador en Rust de funciones de Praat: python generar/cpp.py fon/Vector.cpp [función…]
Traduce el dialecto de C++ de Praat instrucción por instrucción; lo que no sabe lo deja como TODO!(…), que no compila, para arreglarlo a mano.
a*b±c se escribe con fma, como lo funde GCC en el Praat de Windows (la primera multiplicación, si hay dos)."""
import os, re, sys, pathlib
import registro as reg
from registro import T, lexico, argumentos, SRC, ENUMS
aqui = pathlib.Path(__file__).resolve().parent.parent
crates = aqui.parent
# ------------------------------------------------ tipos conocidos
def lee_clases():
    t = (crates / 'objetos/src/clases.rs').read_text(encoding='utf8'); r = {}
    for m in re.finditer(r'pub struct (\w+) \{\n(.*?)\n\}', t, re.S):
        c = dict(re.findall(r'pub (\w+): (.*),', m[2])); base = c.pop('base', None)
        r[m[1]] = (base.split('::')[-1] if base else None, c)
    return r
CLASES = lee_clases()
def rust_tipo(t):
    t = t.strip().replace('crate::', '').replace('praat_objetos::', '').replace("'_ ", '').replace("'a ", '')
    m = re.fullmatch(r'&(mut )?(.*)', t)
    if m:
        x = rust_tipo(m[2]); return x
    t = t.strip()
    if t in ('f64', 'f32'): return 'f64'
    if t in ('i64', 'i32', 'i16', 'i8', 'u8', 'integer', 'usize', 'u32'): return 'i64' if t in ('i64', 'integer') else 'n:' + t
    if t == 'bool': return 'bool'
    if t in ('str', 'String', 'char'): return t if t != 'str' else 'str'
    if t == 'Largo': return 'L'
    if t in ('VEC', '[f64]', 'Vec<f64>', 'impl Into<Vista>', 'Vista', 'Vista<\'_>'): return 'V:f64'
    if t in ('INTVEC', '[i64]', 'Vec<i64>'): return 'V:i64'
    if t in ('MAT', 'Mat<f64>'): return 'M:f64'
    if t.startswith('Mat<'): return 'M:' + rust_tipo(t[4:-1])
    if t in ('STRVEC', '[String]', 'Vec<String>'): return 'V:String'
    if t == 'Option<String>': return 'OStr'
    m = re.fullmatch(r'(?:Vec<|\[)(.*)[>\]]', t)
    if m: return 'V:' + rust_tipo(m[1])
    m = re.fullmatch(r'CollectionOf<(.*)>', t)
    if m: return 'C:' + m[1]
    m = re.fullmatch(r'Option<Box<(.*)>>', t)
    if m: return 'OB:' + m[1]
    m = re.fullmatch(r'Option<(.*)>', t)
    if m: return 'O:' + rust_tipo(m[1])
    if t.startswith('k') : return 'E:' + t
    return 'o:' + t
def campo(clase, n):
    while clase in CLASES:
        base, c = CLASES[clase]
        if n in c: return rust_tipo(c[n])
        clase = base
    return None
def es_clase(c, a):
    if a == 'Collection' and CLASES.get(c, ('',))[0] in ('Ordered', 'Collection', 'Sorted', 'SortedSet', 'SortedSetOfString', 'SortedSetOfInteger'): return True
    while c:
        if c == a: return True
        c = CLASES.get(c, (None,))[0]
    return False
FIRMAS, MODS = {}, []
GRAF = False   # órdenes de dibujo: las firmas son las de ../graficos
def lee_firmas(graf=False):
    global GRAF
    GRAF = graf; FIRMAS.clear(); MODS.clear()
    for d in ('melder', 'algoritmos', 'numeros', 'graficos' if graf else 'ordenes'):
        for f in sorted((pathlib.Path(os.environ.get('ALGORITMOS', crates / d)) / 'src' if d == 'algoritmos' else crates / d / 'src').rglob('*.rs')):
            if 'generadas' in f.name or d == 'algoritmos' and (f.name in ('comun.rs', 'lib.rs') or not graf and (f.name == 'fon.rs' or 'fon' in f.parts)): continue
            t = f.read_text(encoding='utf8')
            if d == 'graficos': t = re.sub(r'pub fn (Graphics_\w+)', r'pub fn _\1', t)
            if d == 'algoritmos' and f.stem != 'mod' and f.parent.name != 'src': MODS.append(f'{f.parent.name}::{f.stem}')
            for m in re.finditer(r'^\s*(?:#\[inline\] )?pub fn (\w+)(<[^(]*>)?\(', t, re.M):
                i = m.end(); n = 1; j = i
                while n: n += {'(': 1, '<': 0, ')': -1}.get(t[j], 0); j += 1
                ps, a, n = [], '', 0
                for c in t[i:j - 1]:
                    if c in '(<[': n += 1
                    if c in ')>]': n -= 1
                    if c == ',' and n == 0: ps.append(a); a = ''
                    else: a += c
                if a.strip(): ps.append(a)
                r = re.match(r'\s*(?:->\s*(.*?))?\s*(?:where[^{]*)?\{', t[j:])
                ret = (r and r[1]) or '()'
                e = ret.startswith('R<')
                if e: ret = ret[2:-1]
                FIRMAS[m[1]] = dict(ps=[(p.split(':', 1)[0].replace('mut ', '').strip(), p.split(':', 1)[1].strip()) for p in ps if ':' in p], ret=ret, R=e, d=d, f='::'.join(f.relative_to(f.parents[1]).with_suffix('').parts) if d == 'algoritmos' else '')
    # las que algoritmos escribe con la macro capas! (KlattGrid.rs)
    for f in (pathlib.Path(os.environ.get('ALGORITMOS', crates / 'algoritmos')) / 'src/dwtools').glob('KlattGrid.rs'):
        for m in re.finditer(r'^    \w+ \w+ (\w+) "[^"]*" (\w+) (\w+) (\w+) (\w+) (\w+);$', f.read_text(encoding='utf8'), re.M):
            ti, g, ad, rem, ex, rep = m.groups(); q = dict(d='algoritmos', f='dwtools::KlattGrid')
            FIRMAS[g] = dict(ps=[('me', '&KlattGrid'), ('t', 'f64')], ret='f64', R=False, **q)
            FIRMAS[ad] = dict(ps=[('me', '&mut KlattGrid'), ('t', 'f64'), ('value', 'f64')], ret='()', R=False, **q)
            FIRMAS[rem] = dict(ps=[('me', '&mut KlattGrid'), ('t1', 'f64'), ('t2', 'f64')], ret='()', R=False, **q)
            FIRMAS[ex] = dict(ps=[('me', '&KlattGrid')], ret=ti, R=False, **q)
            FIRMAS[rep] = dict(ps=[('me', '&mut KlattGrid'), ('thee', '&' + ti)], ret='()', R=True, **q)
CONST = {}
def lee_const():
    CONST.clear()
    for d in ('numeros', 'graficos' if GRAF else 'ordenes'):
        for f in (crates / d / 'src').rglob('*.rs'):
            for m in re.finditer(r'pub const (\w+): (f64|i64)', f.read_text(encoding='utf8')): CONST[m[1]] = m[2]
RESERV = {'in', 'ref', 'type', 'loop', 'move', 'match', 'mod', 'fn', 'use', 'as', 'box', 'final', 'where', 'impl', 'self', 'dyn', 'let', 'mut', 'pub', 'override', 'try', 'yield', 'final', 'abstract', 'priv', 'do'}
def nom(x): return x + '_' if x in RESERV else x
ESC = {'double': 'f64', 'float': 'f64', 'integer': 'i64', 'int': 'i64', 'long': 'i64', 'short': 'i64', 'int16': 'i64', 'int32': 'i64', 'int8': 'i64', 'uint8': 'i64', 'uint32': 'i64', 'uinteger': 'i64', 'size_t': 'i64', 'bool': 'bool', 'boolean': 'bool', 'longdouble': 'L',
       'conststring32': 'str', 'mutablestring32': 'str', 'autostring32': 'OStr', 'char32': 'char', 'char': 'n:char', 'autoMelderString': 'String', 'void': '()', 'dcomplex': 'o:dcomplex', 'auto': '?', 'constexpr': '?', 'MelderFile': 'str'}
for v in 'VEC VECVU'.split():
    for p in ('', 'const', 'auto'): ESC[p + v] = 'V:f64'; ESC[p + 'INT' + v] = 'V:i64'; ESC[p + 'BOOL' + v] = 'V:bool'
for v in 'MAT MATVU MATVUR'.split():
    for p in ('', 'const', 'auto'): ESC[p + v] = 'M:f64'; ESC[p + 'INT' + v] = 'M:i64'
for p in ('', 'const', 'auto'): ESC[p + 'STRVEC'] = 'V:OStr' if p != 'const' else 'V:String'
EXTRA = {'autoLineSegmentClipper', 'LineSegmentClipper', 'connections', 'autoPowerCepstrumWorkspace', 'autoTransformator', 'autoRatioTransformator', 'autoMonotoneTransformator', 'autoISplineTransformator', 'Minimizer', 'TrajectoryPoint', 'VowelEditor', 'autoBOOLMAT'}
def tipo_c(n):
    if n == 'autoBOOLMAT': return 'M:bool'
    if n in ('COMPVEC', 'constCOMPVEC', 'autoCOMPVEC'): return 'V:compl'
    if n == 'dcomplex': return 'compl'
    if n == 'Formula_Result': return 'f64'
    if n in ESC: return ESC[n]
    if n == 'MelderColour': return 'col'
    if n in ('Graphics', 'autoGraphics'): return 'o:Graphics'
    if n == 'autoMelderString': return 'String'
    if n == 'Interpreter': return 'o:Praat'
    if n in EXTRA: return 'o:' + n.removeprefix('auto')
    if n == 'Graphics_Viewport': return 'vista'
    if n == 'kGraphics_horizontalAlignment': return 'H'
    if n == 'kGraphics_font': return 'Font'
    if n.startswith('k') and n in ENUMS: return 'E:' + n
    for p in ('auto', 'const', 'mutable'):
        if n.startswith(p) and n[len(p):] in CLASES: return 'o:' + n[len(p):]
    if n in CLASES: return 'o:' + n
    if n.startswith('struct') and n[6:] in CLASES: return 'o:' + n[6:]
    if n.startswith('Melder') and n[6:7].isupper() and not n.startswith('MelderInfo'): return 'o:' + n
    return None
def rust(t, ref=None):
    """El tipo de Rust de un parámetro (ref = '&' o '&mut ') o de un valor."""
    if t.startswith('V:'):
        x = rust(t[2:]); return f'{ref}[{x}]' if ref else f'Vec<{x}>'
    if t.startswith('M:'): x = f'Mat<{rust(t[2:])}>' if t != 'M:f64' else 'MAT'; return (ref or '') + x
    if t.startswith('o:') or t.startswith('C:'): x = t[2:]; return (ref or '') + x
    if t == 'str': return '&str'
    if t == 'OStr': return 'Option<String>'
    if t == 'L': return 'Largo'
    if t.startswith('E:'): return t[2:]
    if t.startswith('n:'): return t[2:]
    if t == 'compl': return '(f64, f64)'
    if t == 'col': return 'Colour'
    if t == 'vista': return 'Rect'
    if t.startswith('OB:'): return f'Option<Box<{t[3:]}>>'
    if t == 'D:': return (ref or '&') + 'dyn Data'
    if t.startswith('OP:'): return f'Option<&{t[3:]}>'
    if t.startswith('O:'): return f'Option<{rust(t[2:])}>'
    return t
# ------------------------------------------------ expresiones
CONSTANTE = re.compile(r'(?:[-+*/() ]|\d[\d.]*(?:e[-+]?\d+)?|NUM2?pi|NUMpi)+')
class X:
    """Código, tipo, precedencia y, si es un producto de reales, sus factores."""
    def __init__(s, c, t=None, p=10, m=None, lit=None, neg=False): s.c, s.t, s.p, s.m, s.lit, s.neg = c, t, p, m, lit, neg
    def e(s, p): return s.c if s.p >= p else f'({s.c})'
def real(x):
    if x.t == 'f64': return x
    if x.lit is not None: return X(x.lit + '.0' if re.fullmatch(r'-?\d+', x.lit) else x.lit, 'f64', x.p)
    if x.t == 'L': return X(x.e(9) + '.f64()', 'f64')
    if x.t == 'i64' or (x.t or '').startswith('n:'): return X(x.e(8) + ' as f64', 'f64', 7)
    if x.t == 'bool': return X(x.e(8) + ' as i64 as f64', 'f64', 7)
    return x
def largo(x):
    if x.t == 'L': return x
    if x.lit is not None and x.t == 'i64': return X(f'Largo::from({x.lit}.0)', 'L')
    if x.t == 'i64': return X(f'Largo::entero({x.c})', 'L')
    return X(f'Largo::from({real(x).c})', 'L')
def entero(x):
    if x.t == 'i64': return x
    if x.t == 'char': return X(x.e(8) + ' as i64', 'i64', 7)
    if (x.t or '').startswith('n:'): return X(x.e(8) + ' as i64', 'i64', 7)
    if x.t in ('f64', 'bool'): return X(x.e(8) + ' as i64', 'i64', 7)
    if x.t == 'L': return X(x.e(9) + '.f64() as i64', 'i64', 7)
    if (x.t or '').startswith('E:'): return X(x.e(9) + '.0 as i64', 'i64', 7)
    return x
def logico(x):
    t = x.t or ''
    if t == 'bool': return x
    if t == 'i64': return X(x.e(4) + ' != 0', 'bool', 3)
    if t == 'f64': return X(x.e(4) + ' != 0.0', 'bool', 3)
    if t == 'char': return X(x.e(4) + " != '\\0'", 'bool', 3)
    if t in ('str', 'String') or t[:2] in ('o:',): return X('true', 'bool')
    if t.startswith('O') : return X(x.e(9) + '.is_some()', 'bool')
    if t[:2] in ('V:', 'M:'): return X('!' + x.e(9) + ('.cells' if t[0] == 'M' else '') + '.is_empty()', 'bool', 8)
    return x
def a_tipo(x, t):
    if x.t == 'lista' and t:
        if t == 'V:String': return X('[' + ', '.join(a_tipo(y, 'String').c for y in x.r) + ']', t)
        if t[:2] == 'V:': return X('[' + ', '.join(a_tipo(y, t[2:]).c for y in x.r) + ']', t)
        if t == 'o:MelderIntegerRange': return X('MelderIntegerRange { first: %s, last: %s }' % tuple(y.c for y in x.r), t)
        if t == 'o:MelderRealRange': return X('MelderRealRange { min: %s, max: %s }' % tuple(real(y).c for y in x.r), t)
        return X('TODO!("%s")' % x.c.replace('"', "'"), t)
    if t == 'f64': return real(x)
    if t == 'L': return largo(x)
    if t == 'i64': return entero(x)
    if t == 'bool': return logico(x)
    if t and t.startswith('n:') and x.t != t: return X((x.lit or entero(x).e(8) + f' as {t[2:]}'), t, 7)
    if t == 'OStr':
        if x.t == 'str': return X(f'Some({x.c}.to_string())' if x.c != '""' else 'None', 'OStr')
        if x.t == 'String': return X(f'Some({x.c})', 'OStr')
    if t == 'str':
        if x.t == 'OStr': return X(f's({"" if x.c.startswith("&") else "&"}{x.c})', 'str')
        if x.t == 'String': return X('&' + x.e(9), 'str')
    if t == 'String':
        if x.t == 'OStr': return X(f'{x.e(9)}.unwrap_or_default()', 'String')
        if x.t == 'str': return X(f'{x.e(9)}.to_string()', 'String')
    if t and t.startswith('OB:') and (x.t or '').startswith('o:'): return X(f'Some(Box::new({x.c}))', t)
    return x
def cast(x, t):
    if t == 'i64' and x.t == 'f64': return X(x.e(8) + ' as i64', 'i64', 7)
    return a_tipo(x, t)
PREC = {'*': 6, '/': 6, '%': 6, '+': 5, '-': 5, '<<': 4.5, '>>': 4.5, '<': 3, '>': 3, '<=': 3, '>=': 3, '==': 3, '!=': 3, '&': 3.9, '^': 3.8, '|': 3.7, '&&': 2, '||': 1}
MATES = set('sqrt exp log log10 log2 pow sin cos tan asin acos atan atan2 sinh cosh tanh fabs floor ceil fmod log1p expm1'.split())
RENOM = {'NUMsum': 'NUMsum', 'integer_abs': 'integer_abs'}
SUELTO = re.compile(r'^\{ (.*) ([+-]=) 1; \1(?: [+-] 1)? \}$')
class Traductor:
    def __init__(f, ts, env, nombre='', mutables=None):
        f.ts, f.i, f.env, f.nombre = ts, 0, dict(env), nombre; f.R = False; f.avisos = []; f.opt = set(); f.n = 0
    def ve(f, k=0): return f.ts[f.i + k].s if f.i + k < len(f.ts) else ''
    def k(f, k=0): return f.ts[f.i + k].k if f.i + k < len(f.ts) else ''
    def come(f, x=None):
        if x is not None and f.ve() != x: raise Falla(f'esperaba {x} y hay: {" ".join(t.s for t in f.ts[max(0, f.i - 6):f.i + 8])}')
        f.i += 1; return f.ts[f.i - 1].s
    def si(f, x):
        if f.ve() == x: f.i += 1; return True
        return False
    # -- binarias
    def expr(f, minp=0):
        a = f.unaria()
        while True:
            op = f.ve()
            if op == '>' and f.ve(1) == '>' and f.ts[f.i + 1].b is False: f.come(); op = '>>'
            if op == '?' and minp <= 0:
                f.come(); b = f.expr(); f.come(':'); c = f.expr()
                if 'L' in (b.t, c.t): b, c = largo(b), largo(c)
                elif 'f64' in (b.t, c.t): b, c = real(b), real(c)
                elif 'str' in (b.t, c.t): b, c = a_tipo(b, 'str'), a_tipo(c, 'str')
                a = X(f'if {logico(a).c} {{ {b.c} }} else {{ {c.c} }}', b.t or c.t, 0); continue
            if op not in PREC or PREC[op] < minp or PREC[op] == 0: return a
            f.come(); b = f.expr(PREC[op] + 0.01); a = f.op(a, op, b)
    def op(f, a, op, b):
        p = PREC[op]
        if op in ('&&', '||'): a, b = logico(a), logico(b); return X(f'{a.e(p)} {op} {b.e(p + 0.1)}', 'bool', p)
        ta, tb = a.t or '', b.t or ''
        if op in ('==', '!='):
            if b.c == 'nullptr' or a.c == 'nullptr':
                x = a if b.c == 'nullptr' else b
                return X(x.e(9) + ('.is_none()' if op == '==' else '.is_some()'), 'bool')
        if p == 3:
            if 'f64' in (ta, tb) and 'L' not in (ta, tb): a, b = real(a), real(b)
            elif 'L' in (ta, tb): a, b = (a if ta == 'L' else real(a)), (b if tb == 'L' else real(b))
            elif ta.startswith('E:') and tb.startswith('E:'): pass
            elif 'i64' in (ta, tb): a, b = entero(a), entero(b)
            return X(f'{a.e(7.5 if op in ("<", "<<") and " as " in a.c else 4)} {op} {b.e(4)}', 'bool', p)
        if ta.startswith('V:') or tb.startswith('V:') or ta.startswith('M:') or tb.startswith('M:'):
            return X(f'TODO!(r#"{a.c} {op} {b.c}"#)', ta or tb)
        if 'L' in (ta, tb): a, b = largo(a), largo(b); return X(f'{a.e(p)} {op} {b.e(p + 0.1)}', 'L', p)
        if 'f64' in (ta, tb):
            a, b = real(a), real(b)
            if op == '*': return X(f'{a.e(p)} * {b.e(p + 0.1)}', 'f64', p, m=None if CONSTANTE.fullmatch(a.c + ' ' + b.c) else (a, b))   # las constantes las multiplica el compilador
            if op in '+-' :
                if a.m: return X(f'fma({a.m[0].c}, {a.m[1].c}, {b.c if op == "+" else "-" + b.e(8)})', 'f64')
                if b.m: return X(f'fma({b.m[0].c if op == "+" else "-" + b.m[0].e(8)}, {b.m[1].c}, {a.c})', 'f64')
            return X(f'{a.e(p)} {op} {b.e(p + 0.1)}', 'f64', p)
        if ta in ('i64', 'bool', 'char') or ta.startswith('n:'): a = entero(a)
        if tb in ('i64', 'bool', 'char') or tb.startswith('n:'): b = entero(b)
        lit = None
        return X(f'{a.e(p)} {op} {b.e(p + 0.1)}', a.t or b.t, p)
    def unaria(f):
        o = f.ve()
        if o == '-':
            f.come(); a = f.unaria()
            if a.lit is not None: return X('-' + a.c, a.t, 8, lit='-' + a.lit)
            return X('-' + a.e(8), a.t, 8)
        if o == '+': f.come(); return f.unaria()
        if o in ('++', '--'): f.come(); a = f.unaria(); return X(f'{{ {a.c} {o[0]}= 1; {a.c} }}', a.t)
        if o == '!':
            f.come(); a = f.unaria()
            if (a.t or '').startswith('O'): return X(a.e(9) + '.is_none()', 'bool')
            if (a.t or '')[:2] in ('V:', 'M:'): return X(a.e(9) + ('.cells' if a.t[0] == 'M' else '') + '.is_empty()', 'bool')
            if a.t == 'char': return X(a.e(4) + " == '\\0'", 'bool', 3)
            if a.t in ('str', 'String') or (a.t or '')[:2] == 'o:': return X('false', 'bool')
            a = logico(a); return X('!' + a.e(8), 'bool', 8)
        if o == '&':
            f.come(); a = f.unaria()
            if a.c.endswith('[u(0)]') or re.search(r'\[p\((.*), 0\)\]$', a.c):
                a = X(a.c.removesuffix('[u(0)]') if a.c.endswith('[u(0)]') else re.sub(r'\[p\((.*), 0\)\]$', r'.row(\1 as usize)', a.c), 'V:' + (a.t or ''))
                if f.si('+'): k = f.expr(5.01); a = X(f'{f.ref(a, False)}[({k.c}) as usize..]', a.t)
                return a
            return X('&mut ' + a.e(8), a.t, 8)
        if o == '*':
            f.come(); a = f.unaria()
            if (a.t or '')[:3] == 'Op:': return X(f'*{a.c}.as_deref_mut().unwrap()', a.t[3:], 8)
            return X('*' + a.e(8), a.t, 8)
        if o == '~': f.come(); a = f.unaria(); return X('!' + a.e(8), a.t, 8)
        if o in ('my', 'thy', 'your', 'our', 'his', 'her', 'its'):
            f.come(); v = {'my': 'me', 'thy': 'thee', 'your': 'you', 'our': 'me', 'his': 'him', 'her': 'her', 'its': 'it'}[o]
            return f.sufijos(f.miembro(X(v, f.env.get(v))))
        return f.sufijos(f.primaria())
    def miembro(f, a):
        n = f.come(); t = a.t or ''
        if n == 'static_cast_move':
            f.come('<'); c = f.come()[6:]; f.come('>'); f.args(); return X(a.c, 'o:' + c) if a.t == 'o:' + c else X(f'baja::<{c}>({a.c})', 'o:' + c)
        if n == '__' : n = f.come()
        if f.ve() == '(': return f.metodo(a, n)
        if n == 'string' and t == 'String': return a
        if n == 'size' and t[:2] in ('V:', 'C:'): return X(a.e(9) + ('.at' if t[0] == 'C' else '') + '.len() as i64', 'i64', 7)
        if n == 'at' and t.startswith('C:'): return X(a.e(9) + '.at', 'V:o:' + t[2:])
        if n in ('nrow', 'ncol') and t.startswith('M:'): return X(f'{a.e(9)}.{n} as i64', 'i64', 7)
        if n == 'cells' and t.startswith('M:'): return X(a.e(9) + '.cells', 'V:' + t[2:])
        if t == 'col': return X(f"{a.e(9)}[{ {'red': 0, 'green': 1, 'blue': 2}[n]}]", 'f64')
        base = a.e(9)
        if t.startswith('OB:'): base += '.as_ref().unwrap()'; t = 'o:' + t[3:]
        if t.startswith('OP:'): base += '.unwrap()'; t = 'o:' + t[3:]
        if t == 'D:': base = f'funcion(&*{base})'; t = 'o:Function'
        if t.startswith('o:') and es_clase(t[2:], 'Collection'):
            if n == 'size': return X(base + '.items.len() as i64', 'i64', 7)
            if n == 'at': return X(base + '.items', 'V:D:')
        tt = campo(t[2:], n) if t.startswith('o:') else None
        if n in ('numberOfRows', 'numberOfColumns', 'min', 'max', 'first', 'last', 'mean', 'stdev', 'numerator', 'denominator') and tt is None: tt = {'min': 'f64', 'max': 'f64', 'mean': 'f64', 'stdev': 'f64', 'numerator': 'f64', 'denominator': 'i64'}.get(n, 'i64')
        if n == 'name': tt = 'OStr'
        if n == 'numericResult' and t == 'f64': return a
        if tt is None: f.avisos.append(f'campo {t}.{n}')
        return X(f'{base}.{nom(n)}', tt)
    def metodo(f, a, n):
        ar = f.args(); t = a.t or ''; b = a.e(9)
        if n in ('get', 'move', 'all', 'vec', 'transpose_no', 'static_cast_move'): return a
        if n in ('intervalTier_cast', 'textTier_cast') : return X(f'{b}.{n}({ar[0].c})', 'OP:IntervalTier' if n[0] == 'i' else 'OP:TextTier')
        if n == 'channel' and t == 'o:' + t[2:]: return X(f'{b}.z.row({entero(ar[0]).e(8)} as usize)', 'V:f64')
        if n == 'row' and t[0:1] == 'M': return X(f'{b}.row({entero(ar[0]).e(8)} as usize)', 'V:' + t[2:])
        if n == 'column' and t[0:1] == 'M': return X(f'columna(&{b}, {entero(ar[0]).e(8)} as usize).vec()', 'V:' + t[2:])
        if n == 'part' and len(ar) == 4: return X(f'part_MAT(&{b}, {", ".join(entero(x).c for x in ar)})', t)
        if n == 'verticalBand': return X(f'part_MAT(&{b}, 1, {b}.nrow as i64, {entero(ar[0]).c}, {entero(ar[1]).c})', t)
        if n == 'horizontalBand': return X(f'part_MAT(&{b}, {entero(ar[0]).c}, {entero(ar[1]).c}, 1, {b}.ncol as i64)', t)
        if n == 'asvector' and t[0:1] == 'M': return X(f'{b}.cells', 'V:' + t[2:])
        if n in ('real', 'imag'): return X(f'{b}.{0 if n == "real" else 1}', 'f64')
        if n == 'part': return X(f'part(&{b}, {entero(ar[0]).c}, {entero(ar[1]).c})', t)
        if n in ('resize', 'reset'):
            z = {'V:OStr': 'None', 'V:i64': '0', 'V:f64': '0.0'}.get(t, 'Default::default()')
            return X(f'{b}.resize({entero(ar[0]).e(8)} as usize, {z})' if ar else f'{b} = Default::default()', '()')
        if n == 'removeItem': return X(f'{b}.at.remove(u({entero(ar[0]).c}))', '()')
        if n == 'addItem_move': return X(f'{b}.at.push({ar[0].c})', '()')
        if n == 'removeAllItems': return X(f'{b}.at.clear()', '()')
        if n == 'insert' and t.startswith('V:'): return X(f'inserta(&mut {b}, {entero(ar[0]).c}, {ar[1].c if len(ar) > 1 else "Default::default()"})', '()')
        if n == 'remove' and t.startswith('V:'): return X(f'{b}.remove(u({entero(ar[0]).c}))', '()')
        ret = {'v_getValueAtSample': 'f64', 'v_getX': 'f64', 'v_getMatrix': 'f64', 'v_getVector': 'f64'}.get(n)
        return X(f'{b}.{n}({", ".join(x.c for x in ar)})', ret)
    def args(f):
        f.come('('); r = []
        while not f.si(')'):
            e = f.expr()
            if f.si('='): b = a_tipo(f.expr(), e.t); e = X(f'{{ {e.c} = {b.c}; {e.c} }}', e.t)
            r.append(e); f.si(',')
        return r
    def sufijos(f, a):
        while True:
            o = f.ve()
            if o == '[':
                f.come(); i = entero(f.expr()); f.come(']'); t = a.t or ''
                if t.startswith('M:'):
                    if f.ve() == '[':
                        f.come(); j = entero(f.expr()); f.come(']'); a = X(f'{a.e(9)}[p({i.c}, {j.c})]', t[2:])
                    else: a = X(f'{a.e(9)}.row({i.e(8)} as usize)', 'V:' + t[2:])
                elif t.startswith('V:') or not t: a = X(f'{a.e(9)}[u({i.c})]', t[2:] or None)
                elif t.startswith('C:'): a = X(f'{a.e(9)}.at[u({i.c})]', 'o:' + t[2:])
                elif t in ('str', 'OStr', 'String'): a = X(f'car({a_tipo(a, "str").c}, {i.c})', 'char')
                else: a = X(f'{a.e(9)}[u({i.c})]', None); f.avisos.append(f'índice en {t}')
            elif o in ('->', '.'): f.come(); a = f.miembro(a)
            elif o in ('++', '--') : f.come(); a = X(f'{{ {a.c} {o[0]}= 1; {a.c} {"-+"[o == "--"]} 1 }}', a.t)
            else: return a
    def primaria(f):
        t = f.ts[f.i]; f.i += 1; s = t.s
        if t.k == 'num' or re.match(r'\.?\d', s):
            x = re.sub(r'[uUlLfF]+$|_integer$', '', s) if not s.startswith('0x') else s
            if s.startswith('0x'): return X(x, 'i64', lit=None)
            if re.fullmatch(r'\d+', x): return X(x, 'i64', lit=x)
            if x.startswith('.'): x = '0' + x
            if x.endswith('.'): x += '0'
            return X(x, 'f64')
        if t.k == 'str':
            r = s
            while f.k() == 'str': r = r[:-1] + f.come().split('"', 1)[1]
            return X('"' + r.split('"', 1)[1], 'str')
        if t.k == 'ch': return X("'" + s.split("'", 1)[1], 'char')
        if s == '(':
            # ¿conversión de tipo?
            ty = tipo_c(f.ve()) if f.k() == 'id' else None
            if ty and f.ve(1) == ')' and f.ve() not in f.env: f.i += 2; return cast(f.unaria(), ty)
            a = f.expr()
            if f.si('='): b = a_tipo(f.expr(), a.t); f.come(')'); return X(f'{{ {a.c} = {b.c}; {a.c} }}', a.t)
            f.come(')'); return X(a.c, a.t, a.p, a.m, a.lit) if a.p >= 9 or a.m or a.lit else X(f'({a.c})', a.t)
        if s in ('true', 'false'): return X(s, 'bool')
        if s == 'undefined': return X('undefined', 'f64')
        if s == 'nullptr': return X('nullptr', 'nulo')
        if s == '{':
            r = []
            while not f.si('}'): r.append(f.expr()); f.si(',')
            y = X('{ ' + ', '.join(x.c for x in r) + ' }', 'lista'); y.r = r; return y
        if f.ve() == '::':
            f.come(); n = f.come()
            if s == 'std': s = n
            elif s == 'kGraphics_horizontalAlignment': return X('H::' + n.capitalize(), 'H')
            elif s == 'kGraphics_font': return X('Font::' + n.capitalize(), 'Font')
            else: return X(f'{s}::{n}', 'E:' + s)
        if s in f.env and f.ve() != '(':
            v = f.env[s]
            if s in f.opt: return X(nom(s), 'Op:' + v)
            return X(('*' if v and v.startswith('*') else '') + nom(s), v.lstrip('*') if v else v, 8 if v and v.startswith('*') else 10)
        if f.ve() == '<' and s in ('newvectorzero', 'newvectorraw', 'static_cast', 'newmatrixzero', 'reinterpret_cast', 'autovector'):
            f.come(); ty = tipo_c(f.ve()); f.come()
            while f.ve() != '>': f.come()
            f.come(); a = f.args()
            if 'vector' in s: return X(f'vec![Default::default(); {entero(a[0]).e(8)} as usize]', 'V:' + (ty or '?'))
            return cast(a[0], ty) if ty else a[0]
        if f.ve() == '(': return f.llamada(s)
        if s in GCONST: return X(*GCONST[s])
        if s not in f.env:
            if (f.env.get('me') or '').startswith('o:') and campo(f.env['me'][2:], s): return X('me.' + nom(s), campo(f.env['me'][2:], s))
            if s in CONST: return X(s, CONST[s])
            f.avisos.append(f'nombre {s}')
        return X(nom(s), None)
    # -- llamadas
    def mensaje(f, ar):
        """MelderArg…: todos los trozos en un format!."""
        fm, va = '', []
        for a in ar:
            t = a.t or ''
            if a.c.startswith('"') and t == 'str' and a.c.endswith('"'): fm += a.c[1:-1].replace('{', '{{').replace('}', '}}'); continue
            if t == 'nulo': continue
            fm += '{}'
            if t == 'f64': va.append(f'd({a.c})')
            elif t == 'L': va.append(f'd({a.c}.f64())')
            elif t == 'OStr': va.append(f's(&{a.c})')
            elif t == 'bool': va.append(f'if {a.c} {{ "yes" }} else {{ "no" }}')
            elif t.startswith('o:'): va.append(f'messageName({f.ref(a, False)})')
            else: va.append(a.c)
        if not va: return X('"' + fm.replace('{{', '{').replace('}}', '}') + '"', 'str')
        return X(f'format!("{fm}"' + ''.join(', ' + v for v in va) + ')', 'String')
    def ref(f, a, mut):
        if a.c in ('me', 'thee', 'you', 'him') and f.env.get('&' + a.c): return a.c
        if a.c.startswith('&'): a = X(a.c[1:].removeprefix('mut '), a.t)
        if f.env.get('&' + a.c): return '®' + a.c
        if (a.t or '') == 'D:' and '[' in a.c: return ('&mut *' if mut else '&*') + a.e(9)
        if (a.t or '').startswith('OB:'): return a.e(9) + ('.as_mut().unwrap()' if mut else '.as_ref().unwrap()')
        if '.row(' in a.c and mut and not a.c.startswith('part('): return a.c.replace('.row(', '.row_mut(')
        if a.c.startswith('part(') and mut: return re.sub(r'^part\(&(.*)\.row(?:_mut)?\(', r'part_mut(\1.row_mut(', a.c) if '.row' in a.c else a.c.replace('part(&', 'part_mut(&mut ')
        if a.c.startswith('part(') or a.c.endswith(')') and '.row' in a.c: return a.c
        return ('&mut ' if mut else '&') + a.e(9)
    def grafica(f, n):
        a = f.args(); c = [x.c for x in a]; g = f.ref(a[0], True); g = g.removeprefix('&mut ').removeprefix('®'); b = a[1:]
        S_ = GFIRMAS[n]; sal = [i for i, (v, t) in enumerate(S_) if t == '*']
        if sal:
            q = [x.c.removeprefix('&mut ') if x.c != 'nullptr' else '_' for x in b]; ent = [real(x).c for i, x in enumerate(b) if i not in sal]
            q = ['*' + x if f.env.get('&' + x) else x for i, x in enumerate(q) if i in sal]
            return X(f'[{", ".join(q)}] = {g}.{n}({", ".join(ent)})', '()')
        r = []
        for i, (v, t) in enumerate(S_):
            if t == 'cat':
                resto = b[i:] if i == len(S_) - 1 else b[i:i + 1]
                m = f.mensaje(resto) if len(resto) > 1 or b[i].t not in ('OStr', 'str', 'nulo') else b[i]
                x = a_tipo(m, 'str').c if m.t != 'String' else '&' + m.c
                if n.startswith('Graphics_mark') and n != 'Graphics_mark': x = 'None' if b[i].t == 'nulo' else f'Some({x})'
                elif b[i].t == 'nulo': x = '""'
                r.append(x)
                if i == len(S_) - 1: break
                continue
            if i >= len(b): break
            x = b[i]
            if t == 'M:f64': r.append(f'&filas({f.ref(x, False)})')
            elif t[:2] == 'V:': r.append(f.ref(x, False))
            elif t == 'usize': r.append(f'({x.c}) as usize')
            elif t == 'i32': r.append(x.lit or f'({x.c}) as i32')
            elif t in ('col', 'H', 'V', 'Font', 'vista'): r.append(x.c)
            else: r.append(a_tipo(x, t).c)
        e = n in GERR
        if e: f.R = True
        return X(f'{g}.{n}({", ".join(r)})' + ('?' if e else ''), GRET.get(n, '()'))
    def llamada(f, n):
        if n in GFIRMAS: return f.grafica(n)
        if n == 'Melder_sprint':
            a = f.args(); return X(f'{a[0].c.removeprefix("&mut ")} = Melder_sprint({a[1].c}, &{a_tipo(f.mensaje(a[2:]), "str").c})', '()')
        if n == 'constVEC': a = f.args(); return X(a[0].c.removeprefix('&mut ').removeprefix('&'), 'V:f64') if len(a) < 2 else X(f'part(&{a[0].c.removeprefix("&mut ").removeprefix("&")}, 1, {a[1].c})', 'V:f64')
        if n == 'MelderColour':
            a = [real(x).c for x in f.args()]; return X(f'[{", ".join(a)}]' if len(a) == 3 else f'[{a[0]}; 3]', 'col')
        ini = f.i
        if n in ESC or n in ('MelderArg',):
            a = f.args()
            if len(a) == 1 and n in ('autoSTRVEC', 'autoVEC', 'autoINTVEC') and a[0].t == 'i64': return X(f'vec![{ {"S": "None", "V": "0.0", "I": "0"}[n[4]] }; ({a[0].c}) as usize]', ESC.get(n))
            if len(a) == 1: return cast(a[0], ESC.get(n)) if ESC.get(n) else a[0]
            if not a: return X('Default::default()', ESC.get(n))
            return X(f'TODO!(r#"{n}({", ".join(x.c for x in a)})"#)', ESC.get(n))
        if n.startswith('auto') and n[4:] in CLASES: f.args(); return X(f'{n[4:]}::default()', 'o:' + n[4:])
        if n in ('Thing_new', 'MelderInfo_open', 'MelderInfo_close') and n == 'Thing_new': f.come('('); c = f.come(); f.come(')'); return X(f'{c}::default()', 'o:' + c)
        if n in ('Thing_isa',):
            f.come('('); o = f.expr(); f.come(','); c = f.come(); f.come(')'); return X(f'isa({f.ref(o, False)}, "{c[5:]}")', 'bool')
        a = f.args(); c = [x.c for x in a]
        if n in ('MelderString_copy', 'MelderString_append', 'MelderString_appendCharacter', 'MelderString_empty'):
            v = c[0].removeprefix('&mut ').removeprefix('&'); v = ('*' if f.env.get('&' + v) else '') + v
            if n == 'MelderString_empty' or len(a) == 1: return X(f'{v.lstrip("*")}.clear()', '()')
            m = f.mensaje(a[1:]); return X(f'{v} = {a_tipo(m, "String").c}' if n == 'MelderString_copy' else f'{v.lstrip("*")}.push_str({a_tipo(m, "str").c})', '()')
        if n == 'Formula_compile': f.R = True; return X(f'compila({c[0]}, {c[1]}, {c[2]})?', '()')
        if n == 'Formula_run': f.R = True; return X(f'{c[2].removeprefix("&mut ")} = celda(interpreter, {entero(a[0]).c}, {entero(a[1]).c})?', '()')
        if n == 'print4': return X(f'print4(&mut {c[0]}, {", ".join(c[1:])})', '()')
        if n == 'Melder_peek8to32_u': return X(c[0], a[0].t)
        if n == 'not': return X('!' + c[0], 'bool')
        if n in MATES: return X(f'{n}({", ".join(real(x).c for x in a)})', 'f64')
        if n in ('MelderInfo_writeLine', 'MelderInfo_write'): return X(f'{n}(&{f.mensaje(a).c})', '()')
        if n == 'move': return X(f'std::mem::take({f.ref(a[0], True)})', a[0].t)
        if n == 'integer_to_double_lossy': return X(f'{a[0].e(8)} as f64', 'f64', 8)
        if n == 'Thing_getName': return X(a[0].e(9) + '.name', 'OStr')
        if n == 'Thing_setName': return X(f'{a[0].e(9)}.name = {a_tipo(a[1], "OStr").c if a[1].t != "nulo" else "None"}', '()')
        if n == 'Melder_iroundUpToPowerOfTwo': return X(f'{n}({c[0]})', 'i64')
        if n == 'abs': return X(f'fabs({c[0]})', 'f64') if a[0].t == 'f64' else X(f'{a[0].e(9)}.abs()', 'i64')
        if n == 'integer_abs': return X(f'{a[0].e(9)}.abs()', 'i64')
        if n in ('isdefined', 'isundef'): return X(f'{n}({real(a[0]).c})', 'bool')
        if n == 'MelderFile_name': return X(f'nombre_de_archivo({c[0]})', 'str')
        if n in ('swap',): return X(f'std::mem::swap({f.ref(a[0], True)}, {f.ref(a[1], True)})', '()')
        if n in ('Melder_cat', 'Melder_dup', 'Melder_dup_f') and len(a) >= 1:
            if n != 'Melder_cat':
                return a[0] if a[0].t == 'OStr' else a_tipo(a[0], 'OStr')
            return f.mensaje(a)
        if n in ('Melder_double', 'Melder_integer', 'Melder_fixed', 'Melder_single', 'Melder_half', 'Melder_percent', 'Melder_bigInteger', 'Melder_boolean'):
            r = {'bigInteger': 'big_integer'}.get(n[7:], n[7:])
            return X(f'ftoa::{r}({", ".join((real(x) if i == 0 and r in ("double", "fixed", "single", "half", "percent") else x).c for i, x in enumerate(a))})', 'String')
        if n in ('Melder_equ', 'str32equ'):
            return X(f'{a_tipo(a[0], "str").c} == {a_tipo(a[1], "str").c}', 'bool', 3)
        if n == 'Thing_newFromClass': return X(f'{c[0]}()', '?')
        if n == 'Data_copy': return X(f'copia({f.ref(a[0], False)})', a[0].t)
        if n.startswith('zero_') or n.startswith('raw_'):
            t = {'VEC': ('0.0', 'V:f64'), 'INTVEC': ('0', 'V:i64'), 'BOOLVEC': ('false', 'V:bool'), 'STRVEC': ('None', 'V:OStr')}.get(n.split('_')[1])
            if t: return X(f'vec![{t[0]}; ({entero(a[0]).c}) as usize]', t[1])
            if n.endswith('_MAT'): return X(f'MAT::zero(({entero(a[0]).c}) as usize, ({entero(a[1]).c}) as usize)', 'M:f64')
            if n.endswith('_INTMAT'): return X(f'Mat::<i64>::zero(({entero(a[0]).c}) as usize, ({entero(a[1]).c}) as usize)', 'M:i64')
        if n in ('copy_VEC', 'copy_MAT', 'copy_STRVEC', 'copy_INTVEC'): return X(a[0].e(9) + ('.to_vec()' if n != 'copy_MAT' else '.clone()'), a[0].t)
        if n in ('Melder_clipped', 'Melder_clippedLeft', 'Melder_clippedRight', 'std_max', 'std_min', 'max', 'min', 'Melder_iclipped'):
            if any(x.t == 'f64' for x in a): a = [real(x) for x in a]
            else: a = [entero(x) for x in a]
            return X(f'{n.replace("std_", "")}({", ".join(x.c for x in a)})', a[0].t)
        if n in ('Melder_clip', 'Melder_clipLeft', 'Melder_clipRight', 'Melder_sort'):
            r = next((x.t for x in a if x.c.startswith('&mut') or x.c in f.env and (f.env[x.c] or '').startswith('*')), None)
            return X(f'{n}({", ".join(x.c if x.c.startswith("&mut") else a_tipo(x, r).c for x in a)})', '()')
        var = n.rstrip('_')
        g = FIRMAS.get(n) or LOTE.get(n)
        if a and (a[0].t or '').startswith('M:') and n + '_MAT' in FIRMAS: n += '_MAT'; g = FIRMAS[n]
        if not g:
            f.avisos.append(f'función {n}'); return X(f'{n}({", ".join(f.pasa(x) for x in a)})', None)
        r = []
        for i, x in enumerate(a):
            if i >= len(g['ps']): r.append(x.c); continue
            pn, pt = g['ps'][i]; t = rust_tipo(pt)
            if pt.startswith('Option<&mut') and (x.t or '')[:3] == 'Op:': r.append(x.c + '.as_deref_mut()'); continue
            if (x.t or '')[:3] == 'Op:': r.append(x.c + '.as_deref_mut().unwrap()'); continue
            if pt.startswith('Option<&mut'): r.append(f'Some({x.c})' if f.env.get('&' + x.c) else 'None' if x.t == 'nulo' else f'Some({f.ref(x, True)})' if x.c.startswith('&') else x.c); continue
            if x.t == 'nulo': r.append('None' if pt.startswith('Option') else 'Default::default()'); continue
            if pt.startswith('&mut '): r.append(x.c if x.c.startswith('&mut') and not (x.c[5:] in f.env and f.env.get('&' + x.c[5:])) else f.ref(x, True)); continue
            if re.fullmatch(r'Option<&\w+>', pt) and (x.t or '').startswith('o:'): r.append(f'Some({f.ref(x, False)})'); continue
            if pt == 'Option<&str>': r.append(f'Some({a_tipo(x, "str").c})'); continue
            if pt == '&str' or pt == "&'static str": r.append(a_tipo(x, 'str').c); continue
            if x.t == 'lista': r.append('&' + a_tipo(x, t).c); continue
            if pt.startswith('&'): r.append(f.ref(x, False)); continue
            r.append(a_tipo(x, t).c)
        for pn, pt in g['ps'][len(a):]: r.append(g.get('omision', {}).get(pn, 'TODO!()'))
        if g['R']: f.R = True
        if g.get('d') == 'algoritmos': n = 'alg::' + n
        return X(f'{n}({", ".join(r)})' + ('?' if g['R'] else ''), rust_tipo(g['ret']) if g['ret'] != '()' else '()')
    def pasa(f, x):
        t = x.t or ''
        return f.ref(x, False) if t[:2] in ('V:', 'M:', 'o:', 'C:', 'OB') and not x.c.startswith('&') else a_tipo(x, 'str').c if t in ('OStr', 'String') else x.c
    # -------------------------------------------- instrucciones
    def sangra(f, s, n): return '\n'.join('    ' * n + l if l else l for l in s.split('\n'))
    def bloque(f, solo=False):
        """{ … } o una sola instrucción."""
        r = []; env = dict(f.env)
        if f.si('{'):
            while not f.si('}'): r.append(f.inst())
        else: r.append(f.inst())
        f.env = env
        r = [x for x in r if x]
        return '{\n' + f.sangra('\n'.join(r), 1) + '\n}' if r else '{}'
    def modifica(f, v, a, b):
        t = f.ts[a:b]
        for i, x in enumerate(t):
            if x.s == v and (t[i + 1].s if i + 1 < len(t) else '') in ('=', '+=', '-=', '++', '--', '*=', '/=') and (i == 0 or t[i - 1].s not in ('->', '.', 'my', 'thy', 'your')): return True
            if x.s in ('++', '--') and i + 1 < len(t) and t[i + 1].s == v: return True
            if x.s == '&' and i + 1 < len(t) and t[i + 1].s == v and t[i - 1].s in ('(', ','): return True
        return False
    def fin_inst(f, i):
        """Índice tras la instrucción que empieza en i."""
        n = 0
        while True:
            s = f.ts[i].s
            if s in '([{' and f.ts[i].k == 'op': n += 1
            elif s in ')]}' and f.ts[i].k == 'op':
                n -= 1
                if n == 0 and s == '}' : return i + 1
            elif s == ';' and n == 0: return i + 1
            i += 1
    def cuerpo_hasta(f, i):
        """Fin del cuerpo de un for/while/if en i (con else)."""
        s = f.ts[i].s
        if s == '{': return f.fin_inst(i)
        if s in ('for', 'while', 'if'):
            j = i + 1; n = 0
            while True:
                if f.ts[j].s == '(': n += 1
                if f.ts[j].s == ')':
                    n -= 1
                    if n == 0: break
                j += 1
            j = f.cuerpo_hasta(j + 1)
            while s == 'if' and j < len(f.ts) and f.ts[j].s == 'else': j = f.cuerpo_hasta(j + 1)
            return j
        return f.fin_inst(i)
    def inst(f):
        a = f.i; env = dict(f.env)
        try: return f.inst_()
        except (Falla, KeyError, IndexError, AttributeError, TypeError) as e:
            f.env = env; f.i = f.cuerpo_hasta(a)
            t = ' '.join(x.s for x in f.ts[a:f.i])
            f.avisos.append(f'instrucción: {e}')
            return 'TODO!(r#"' + t[:1500] + '"#);'
    def inst_(f):
        s = f.ve()
        if s == ';': f.come(); return ''
        if s == '{': return f.bloque()
        if s == 'if':
            f.come(); f.come('(')
            c = f.expr(); f.come(')')
            opc = c.c.removesuffix('.is_some()') if c.c.removesuffix('.is_some()') in f.opt else None
            if opc: f.opt.discard(opc); f.env['&' + opc] = True
            b = f.bloque()
            if opc: f.opt.add(opc); f.env.pop('&' + opc, None); r = f'if let Some({opc}) = {opc}.as_deref_mut() {b}'
            else: r = f'if {logico(c).c} {b}'
            if f.si('else'): r += ' else ' + (f.inst() if f.ve() == 'if' else f.bloque())
            return r
        if s == 'while':
            f.come(); f.come('('); c = logico(f.expr()); f.come(')'); b = f.bloque()
            return (f'while {c.c} ' if c.c != 'true' else 'loop ') + b
        if s == 'do':
            f.come(); b = f.bloque(); f.come('while'); f.come('('); c = logico(f.expr()); f.come(')'); f.come(';')
            return 'loop ' + b[:-1].rstrip() + f'\n    if !({c.c}) {{ break }}\n}}'
        if s == 'for': return f.para()
        if s == 'switch':
            f.come(); f.come('('); c = f.expr(); c = c if (c.t or '').startswith('E:') else entero(c); f.come(')'); f.come('{'); r = []
            while not f.si('}'):
                et = []
                while f.ve() in ('case', 'default'):
                    if f.come() == 'default': et.append('_')
                    else: et.append(f.expr().c)
                    f.come(':')
                b = []
                while f.ve() not in ('case', 'default', '}'):
                    if f.ve() == 'break': f.come(); f.come(';'); break
                    if f.ve() == '{':
                        b.append(f.bloque()); continue
                    b.append(f.inst())
                r.append(f'{" | ".join(et)} => {{\n' + f.sangra('\n'.join(b), 1) + '\n}')
            if not any(x.startswith('_') for x in r): r.append('_ => {}')
            return f'match {c.c} {{\n' + f.sangra('\n'.join(r), 1) + '\n}'
        if s in ('break', 'continue'): f.come(); f.come(';'); return s + ';'
        if s == 'return':
            f.come()
            if f.si(';'): return 'return VACIO;'
            e = f.expr(); f.come(';')
            t = f.ret
            if e.c == 'nullptr': return 'return RET(TODO!("nullptr"));'
            if t.startswith('V:') and e.c.startswith('&'): e = X(e.c[1:], e.t)
            return f'return RET({a_tipo(e, t).c});'
        if s == 'try':
            f.come(); f.R = True; b = f.bloque(); f.come('catch'); f.come('('); f.come(); f.come(')'); f.come('{')
            if f.ve() == 'Melder_clearError' and f.ve(4) == '}': f.i += 5; return f'let _ = TRY{b};'
            if f.ve() == 'Melder_throw': f.come(); m = f.mensaje(f.args()); f.come(';'); f.come('}'); return f'TRY{b}CATCH({m.c})'
            f.i -= 1; c = f.bloque(); return f'TODO!("catch"); {b} {c}'
        if s == 'Melder_throw': f.come(); m = f.mensaje(f.args()); f.come(';'); f.R = True; return f'return throw({m.c});'
        if s in ('Melder_assert', 'trace', 'Melder_casual', 'autoMelderProgress'):
            f.i = f.fin_inst(f.i); return ''
        if s == 'Melder_require':
            f.come(); a = f.args(); f.come(';'); f.R = True; c = logico(a[0]); m = f.mensaje(a[1:])
            neg = c.c[1:] if c.c.startswith('!') else None
            m2 = re.fullmatch(r'(\S+|[^&|()]+?) (>=|<=|<|>|==|!=) (\S+|[^&|()]+?)', c.c)
            if m2 and 'f64' not in c.c: neg = f'!({c.c})'
            return f'if {neg or "!(" + c.c + ")"} {{ return throw({m.c}); }}'
        if s == 'my' and f.ve(1).startswith('struct') and f.ve(2) == '::' and f.ve(3) == 'v1_copy':
            c = f.ve(1)[6:]; f.i += 4; a = f.args(); f.come(';'); return f'{c}::v1_copy(me, {f.ref(a[0], True)});'
        d = f.declaracion()
        if d is not None: return d
        # asignación o expresión
        a = f.expr(); o = f.ve()
        if o == '<<=' and (a.t or '')[:2] in ('V:', 'M:'):
            f.come(); b = f.expr(); f.come(';')
            if b.t == a.t: return f'asigna({f.ref(a, True)}, {f.ref(b, False)});' if a.t[0] == 'V' else f'{a.c} = {b.c}.clone();'
            return f'llena({f.ref(X(a.c + (".cells" if a.t[0] == "M" else ""), "V:"), True)}, {a_tipo(b, a.t[2:]).c});'
        if o in ('=', '+=', '-=', '*=', '/=', '%='):
            f.come(); b = f.expr()
            if f.ve() == '=':   # asignaciones encadenadas
                izq = [a, b]
                while f.si('='): izq.append(f.expr())
                f.come(';'); v = izq.pop(); r = []
                for x in reversed(izq): r.append(f'{x.c} = {a_tipo(v, x.t).c};'); v = X(x.c, x.t, 10)
                return '\n'.join(r)
            if not f.si(','): f.come(';')
            if (a.t or '')[:2] in ('V:', 'M:') and o != '=':
                if b.t in ('f64', 'i64'): return f'for v_ in {f.ref(X(a.c + (".cells" if a.t[0] == "M" else ""), "V:"), True)}.iter_mut() {{ *v_ {o} {real(b).c}; }}'
                return f'TODO!("{a.c} {o} {b.c}");'
            if o == '=':
                b2 = a_tipo(b, a.t)
                if (a.t or '').startswith('V:') and b2.c.startswith('part'): b2 = X(b2.c + '.to_vec()', b2.t)
                if b.t == 'OStr' and b.c != 'None' and re.fullmatch(r'[\w.\[\]() ,+-]+', b.c) and '(' not in b.c.replace('u(', '').replace('p(', ''): b2 = X(b.c + '.clone()', 'OStr')
                if f.ts[f.i - 1].s == ',': return f'{a.c} = {b2.c};\n' + f.inst_()
                return f'{a.c} = {b2.c};'
            if a.t == 'L': return f'{a.c} {o} {largo(b).c};'
            if a.t == 'f64':
                b = real(b)
                if b.m and o in ('+=', '-='): return f'{a.c} = fma({"-" if o == "-=" else ""}{b.m[0].e(8) if o == "-=" else b.m[0].c}, {b.m[1].c}, {a.c});'
                return f'{a.c} {o} {b.c};'
            return f'{a.c} {o} {a_tipo(b, a.t).c};'
        if f.si(','): return SUELTO.sub(r'\1 \2 1', a.c) + ';\n' + f.inst_()
        f.come(';'); return SUELTO.sub(r'\1 \2 1', a.c) + ';'
    def args_c(f):
        f.come('['); f.expr(); f.come(']')
    def declaracion(f):
        i = f.i
        cte = False
        while f.ve() in ('const', 'static', 'constexpr', 'unsigned', 'volatile'): cte = True; f.come()
        t = tipo_c(f.ve()) if f.k() == 'id' else None
        if t is None or f.ve() in f.env and f.ve(1) in ('=', '.', '->', '['): f.i = i; return None
        n0 = f.ve()
        if f.ve(1) in ('(', '::', '.', '->') : f.i = i; return None
        f.come(); r = []
        if f.ve() == 'const': f.come()
        while f.ve() in ('*', '&'): f.come()
        while True:
            while f.ve() in ('*', '&'): f.come()
            v = f.come()
            fin = f.fin_inst(f.i)
            mut = f.uso_mutable(v) or n0.startswith('auto')
            if t == 'n:char' or t == 'char' and f.ve() == '[':
                if f.ve() == '[': f.args_c()
                if f.si('='): f.expr()
                f.env[v] = 'String'; r.append(f'let mut {nom(v)} = String::new();')
            elif f.ve() == '{' and t[:2] == 'V:':
                e = f.expr(); f.env[v] = t; r.append(f'let mut {nom(v)} = vec![{", ".join(a_tipo(y, t[2:]).c for y in e.r)}];')
            elif f.si('['):
                n = X('0', 'i64') if f.ve() == ']' else f.expr(); f.come(']'); f.env[v] = 'V:' + ('String' if t == 'str' else t); f.env['&' + v] = False
                if f.si('=') or f.ve() == '{': e = f.expr(); c = e.c.strip('{ }'); c = re.sub(r'("(?:[^"\\]|\\.)*")', r'\1.to_string()', c) if t == 'str' else re.sub(r'(?<![\w.])(\d+)(?![\w.])', r'\1.0', c) if t == 'f64' else c; r.append(f'let {"mut " if mut else ""}{nom(v)} = vec![{c}];')
                else: r.append(f'let mut {nom(v)}: Vec<{rust(t)}> = vec![Default::default(); ({n.c}) as usize];')
            elif f.si('='):
                e = f.expr(); tt = t
                if t == '?': tt = e.t
                else: e = a_tipo(e, t)
                f.env[v] = tt; f.env.pop('&' + v, None)
                c = e.c
                if tt and tt.startswith('o:') and not n0.startswith('auto') and not c.endswith('::default()'):
                    c = f.ref(e, mut and DATOS); f.env['&' + v] = True
                elif tt == 'V:f64' and not n0.startswith('auto') and tt[:2] == 'V:': c = f.ref(e, mut); f.env['&' + v] = True
                elif tt == 'OStr' and re.fullmatch(r'[\w.]+(\[u\(.*\)\])?', c) and c != 'None': c += '.clone()'
                r.append(f'let {"mut " if mut and not f.env.get("&" + v) else ""}{nom(v)} = {c};')
            elif f.ve() == '(':
                a = f.args(); f.env[v] = t
                r.append(f'let {"mut " if mut else ""}{nom(v)} = TODO!("{n0} ({", ".join(x.c for x in a)})");')
            else:
                f.env[v] = t
                cero = {'f64': '0.0', 'i64': '0', 'bool': 'false', 'str': '""', 'char': "'\\0'"}.get(t)
                r.append(f'let mut {nom(v)} = {cero};' if t in ('f64', 'i64') else f'let mut {nom(v)}: {rust(t)} = {cero};' if cero else f'let mut {nom(v)}: {rust(t)} = Default::default();')
            if f.si(','): continue
            f.come(';'); return '\n'.join(r)
    def uso_mutable(f, v):
        """¿Cambia la variable (o su contenido) más adelante?"""
        t = f.ts; n = len(t)
        prefijo = {'me': 'my', 'thee': 'thy', 'you': 'your', 'him': 'his'}.get(v)
        i = f.i
        while i < n:
            x = t[i].s
            if (x == v or x == prefijo) and t[i].k == 'id' and t[i - 1].s not in ('->', '.', 'my', 'thy', 'your', 'our'):
                j = i + 1
                # recorre my a -> b [..] . c hasta el operador
                while j < n:
                    if t[j].s == '[':
                        k = 1; j += 1
                        while k: k += {'[': 1, ']': -1}.get(t[j].s, 0); j += 1
                    elif t[j].s in ('->', '.'): j += 1
                    elif t[j].k == 'id' and (t[j - 1].s in ('->', '.') or t[j - 1].s == prefijo):
                        if t[j].s in ('row', 'part', 'all', 'column', 'get', 'verticalBand', 'horizontalBand') and t[j + 1].s == '(':
                            k = 1; j += 2
                            while k: k += {'(': 1, ')': -1}.get(t[j].s, 0); j += 1
                        else: j += 1
                    else: break
                if j < n and (t[j].s in ('=', '+=', '-=', '*=', '/=', '<<=', '++', '--') or t[j].s == '(' and t[j - 1].s in ('addItem_move', 'removeItem', 'removeAllItems', 'resize', 'insert', 'reset', 'remove', 'sort', 'append', 'move_', 'addItemAtPosition_move')): return True
                if t[i - 1].s in ('++', '--'): return True
                # pasada a una función
                k = i - 1; am = False
                if t[k].s == '&': am = True; k -= 1
                if t[k].s in ('(', ','):
                    pos = 0; m = 0
                    while k >= 0:
                        if t[k].s in ')]}': m += 1
                        elif t[k].s in '([{' and t[k].k == 'op':
                            if m == 0: break
                            m -= 1
                        elif t[k].s == ',' and m == 0: pos += 1
                        k -= 1
                    g = FIRMAS.get(t[k - 1].s) or LOTE.get(t[k - 1].s)
                    if t[k - 1].s == 'swap': return True
                    if g and pos < len(g['ps']):
                        if 'mut' in g['ps'][pos][1]: return True
                    elif am: return True
                    elif not g and t[k-1].s.endswith(('_inout', '_out')) and pos == 0: return True
            i += 1
        return False
    def para(f):
        f.come('for'); f.come('('); a = f.i
        # por rango
        m = [x.s for x in f.ts[a:a + 12]]
        if tipo_c(m[0]) == 'i64' and m[2] == '=':
            f.come(); v = f.come(); f.come('='); ini = entero(f.expr())
            if f.si(';') and f.ve() == v and f.ve(1) in ('<=', '<', '>=', '>'):
                f.come(); op = f.come(); b0 = f.i; fin = entero(f.expr()); b1 = f.i
                if f.si(';') and (f.ve() == v and f.ve(1) in ('++', '--') or f.ve(1) == v and f.ve() in ('++', '--')) and f.ve(2) == ')':
                    c = f.i + 3; d = f.cuerpo_hasta(c); sube = '++' in (f.ve(), f.ve(1))
                    lim = {x.s for x in f.ts[b0:b1] if x.k == 'id'}
                    if not f.modifica(v, c, d) and not any(f.modifica(x, c, d) for x in lim) and sube == (op[0] == '<'):
                        f.i = c; f.env[v] = 'i64'
                        pt = '..=' if '=' in op else '..'
                        rg = f'{ini.e(5)}{pt}{fin.e(5)}' if sube else (f'({fin.e(5)}..={ini.e(5)}).rev()' if op == '>=' else f'({fin.e(5)} + 1..={ini.e(5)}).rev()')
                        return f'for {nom(v)} in {rg} {f.bloque()}'
        f.i = a; ini = f.inst(); c = X('true', 'bool')
        if f.ve() != ';': c = logico(f.expr())
        f.come(';'); inc = []
        while f.ve() != ')':
            x = f.expr()
            if f.ve() in ('+=', '-=', '='): o = f.come(); y = f.expr(); x = X(f'{x.c} {o} {a_tipo(y, x.t).c}')
            inc.append(SUELTO.sub(r'\1 \2 1', x.c)); f.si(',')
        f.come(')'); ct = any(x.s == 'continue' for x in f.ts[f.i:f.cuerpo_hasta(f.i)]); b = f.bloque()
        if ct: f.avisos.append('continue en un for con avance propio'); b = b.replace('continue;', f'{"; ".join(inc)}; continue;')
        ini = ini.replace('let ', 'let mut ', 1).replace('mut mut', 'mut')
        return f'{ini}\nwhile {c.c} {b[:-1].rstrip()}\n    {"; ".join(inc)};\n}}'
class Falla(Exception): pass
LOTE = {}
DATOS = False   # las variables que apuntan a una parte de un objeto se toman para leer
GCONST = {'Graphics_LEFT': ('H::Left', 'H'), 'Graphics_CENTRE': ('H::Centre', 'H'), 'Graphics_RIGHT': ('H::Right', 'H'), 'Graphics_BOTTOM': ('V::Bottom', 'V'), 'Graphics_HALF': ('V::Half', 'V'), 'Graphics_TOP': ('V::Top', 'V'), 'Graphics_BASELINE': ('V::Baseline', 'V'),
    **{'Graphics_' + n: (str(i), 'i64') for i, n in enumerate(['DRAWN', 'DOTTED', 'DASHED', 'DASHED_DOTTED'])}, **{'Graphics_' + n: (str(i), 'i64') for i, n in enumerate(['NORMAL', 'BOLD', 'ITALIC', 'BOLD_ITALIC', 'CODE'])}}
GCONST |= {'Melder_' + n: ('Melder_' + n, 'col') for n in 'BLACK WHITE RED GREEN BLUE CYAN MAGENTA YELLOW MAROON LIME NAVY TEAL PURPLE OLIVE PINK SILVER GREY'.split()}
GFIRMAS, GERR, GRET = {}, set(), {}
def lee_graficas():
    """Los prototipos de Graphics.h y cuáles de las funciones de src/ pueden dar error."""
    h = re.sub(r'/\*.*?\*/|//[^\n]*', lambda m: ' CAT ' if 'cattable' in m[0] else ' ', (SRC / 'sys/Graphics.h').read_text(encoding='utf8'), flags=re.S)
    for m in re.finditer(r'^(void|double|bool|int|enum \w+|\w+) (Graphics_\w+)\s*\(\s*Graphics me\s*(?:,\s*([^;{]*?))?\);', h, re.M):
        ps = []
        for x in (m[3] or '').split(','):
            w = re.findall(r'\w+|\*|\[|&', x.replace('const', ' ').replace('conststring32', 'str '))
            w = [y for y in re.findall(r'\w+|\*|\[', re.sub(r'\bconst\b', ' ', x)) if y not in ('enum',)]
            if not w: continue
            if 'CAT' in w: t = 'cat'
            elif w[0] == 'constMATVU': t = 'M:f64'
            elif '[' in w or m[2] in ('Graphics_polyline', 'Graphics_polyline_closed', 'Graphics_fillArea') and '*' in w: t = 'V:f64'
            elif '*' in w: t = '*'
            elif m[2] == 'Graphics_setTextAlignment': t = 'H' if w[-1] == 'horizontal' else 'V'
            elif w[0] == 'conststring32': t = 'cat'
            else: t = {'double': 'f64', 'integer': 'i64', 'int': 'i32', 'bool': 'bool', 'MelderColour': 'col', 'kGraphics_font': 'Font', 'Graphics_Viewport': 'vista', 'kGraphics_colourScale': 'i32'}.get(w[0], w[0])
            if w[-1] in ('numberOfPoints', 'ix1', 'ix2', 'numberOfBorders'): t = 'usize'
            ps.append((w[-1], t))
        GFIRMAS[m[2]] = ps; GRET[m[2]] = {'void': '()', 'double': 'f64', 'bool': 'bool', 'int': 'i64', 'MelderColour': 'col', 'Graphics_Viewport': 'vista', 'enum kGraphics_font': 'Font'}.get(m[1], 'i64')
    for f in (crates / 'graficos/src').rglob('*.rs'):
        for m in re.finditer(r'fn (Graphics_\w+)\([^{]*?\)\s*->\s*Res\b', f.read_text(encoding='utf8')): GERR.add(m[1])
# ------------------------------------------------ funciones de un archivo
def sin_hilos(ts):
    """MelderThread_PARALLEL en un solo hilo; quita el progreso y las trazas."""
    r, i, n = [], 0, None
    def par(j):
        m = 1; j += 1
        while m: m += {'(': 1, ')': -1}.get(ts[j].s, 0); j += 1
        return j
    def inst(j):
        if ts[j].s != '{':
            while ts[j].s != ';': j += 1
            return j + 1
        m = 1; j += 1
        while m: m += {'{': 1, '}': -1}.get(ts[j].s, 0); j += 1
        return j
    mk = lambda s, t: T(s, 'num' if s.isdigit() else 'id' if s[0].isalpha() else 'op', t.f, t.l, False)
    while i < len(ts):
        s = ts[i].s
        if s == 'MelderThread_PARALLEL':
            j = i + 2; n = []
            while ts[j].s != ',': n.append(ts[j]); j += 1
            i = par(j - 1) if False else j
            while ts[i].s != ')': i += 1
            i += 1
        elif s == 'MelderThread_FOR':
            v = ts[i + 2]; r += [mk(x, v) for x in ('for', '(', 'integer')] + [v] + [mk(x, v) for x in ('=', '1', ';')] + [v, mk('<=', v)] + n + [mk(';', v), v, mk('++', v), mk(')', v)]; i += 4
        elif s == 'MelderThread_ENDPARALLEL':
            i += 1
            if ts[i].s == '(': i = par(i)
            if ts[i].s == ';': i += 1
        elif s == 'if' and ts[i + 2].s in ('MelderThread_IS_MASTER', 'MelderThread_TRACING') and ts[i + 3].s == ')': i = inst(i + 4)
        elif s in ('Melder_progress', 'autoMelderProgress', 'Melder_casual') and r and r[-1].s in (';', '{', '}'): i = inst(i)
        else: r.append(ts[i]); i += 1
    return r
def funciones(archivo):
    """(nombre, tipo devuelto, parámetros, inicio y fin del cuerpo, tokens)"""
    ts = sin_hilos([t for ln in lexico((SRC / archivo).read_text(encoding='utf8', errors='replace'), archivo) if ln and ln[0].s != '#' for t in ln])
    i, n, r = 0, 0, {}
    for x in ts:
        if x.k == 'id' and x.s in ('not', 'and', 'or'): x.s = {'not': '!', 'and': '&&', 'or': '||'}[x.s]; x.k = 'op'
    while i < len(ts):
        s = ts[i].s
        if s == '{' and ts[i].k == 'op': n += 1
        elif s == '}' and ts[i].k == 'op': n -= 1
        elif n == 0 and s == '(' and ts[i - 1].k == 'id':
            j = i + 1; m = 1
            while m: m += {'(': 1, ')': -1}.get(ts[j].s, 0); j += 1
            k = j
            while ts[k].s in ('const', 'override', 'noexcept'): k += 1
            if ts[k].s == '{':
                e = k + 1; m = 1
                while m: m += {'{': 1, '}': -1}.get(ts[e].s, 0) if ts[e].k == 'op' else 0; e += 1
                h = i - 1; nombre = ts[h].s; h -= 1
                while h >= 0 and ts[h].s not in (';', '}', ')'): h -= 1
                cab = [x.s for x in ts[h + 1:i - 1]]
                clase = None
                if len(cab) >= 2 and cab[-1] == '::' and cab[-2].startswith('struct'): clase = cab[-2][6:]; cab = cab[:-2]; nombre = clase + '_' + nombre
                while nombre in r: nombre += '_bis'   # sobrecargas
                r[nombre] = dict(cab=cab, ps=ts[i + 1:j - 1], cuerpo=ts[k:e], l=ts[i].l, clase=clase)
                i = e; continue
        i += 1
    return r
def firma(nombre, g):
    c = [x for x in g['cab'] if x not in ('static', 'const', 'inline', 'extern', 'void*', 'constexpr') and not x.startswith('"')]
    ret = tipo_c(c[0]) if c else '()'
    ps, a, n, omi = [], [], 0, {}
    for t in g['ps'] + [T(',', 'op', '', 0, False)]:
        if t.s in '([{' and t.k == 'op': n += 1
        if t.s in ')]}' and t.k == 'op': n -= 1
        if t.s == ',' and n == 0: ps.append(a); a = []
        else: a.append(t)
    r, env, opt = [], {}, set()
    f = Traductor(g['cuerpo'], {}, nombre); f.i = 0
    if g.get('clase'): env['me'] = 'o:' + g['clase']; env['&me'] = True; r.append(('me', '&' + g['clase']))
    for p in ps:
        x = [t.s for t in p if t.s not in ('const', '[[', 'maybe_unused', ']]', 'struct')]
        if '=' in x: x = x[:x.index('=')]
        if not x: continue
        if x[-1] in ('*', '&') or len(x) == 1: x.append('_nada')
        tabla = '[' in x
        if tabla: x = x[:x.index('[')]
        if len(x) == 1: x.append('_nada')
        tc, v = tipo_c(x[0]), x[-1]
        if tabla: tc = 'V:' + (tc or '?')
        if tc is None: tc = 'o:' + x[0]
        punt = '*' in x or '&' in x
        if not re.fullmatch(r'\w+', v): v = '_nada'
        if punt and '&' not in x and tc in ('f64', 'i64') and re.search(rf'\b{v} \[', ' '.join(t.s for t in g['cuerpo'])): tc = 'V:' + tc
        if punt and not (tc[:2] in ('V:', 'M:') or tc[:2] == 'o:' and not x[0].startswith('auto')):
            cu = ' '.join(t.s for t in g['cuerpo'])
            if re.search(rf'if \( {v} \)|if \( ! {v} \)|\b{v} &&|&& {v}\b', cu): r.append((v, f'Option<&mut {rust(tc)}>')); opt.add(v); env[v] = tc
            else: r.append((v, f'&mut {rust(tc)}')); env[v] = tc; env['&' + v] = True
        elif tc[:2] in ('V:', 'M:', 'o:', 'C:'):
            f.i = 0; m = f.uso_mutable(v) or x[0].startswith('mutable') or tc in ('o:Graphics', 'o:Praat'); r.append((v, rust(tc, '&mut ' if m else '&'))); env[v] = tc; env['&' + v] = True
        else: r.append((v, rust(tc))); env[v] = tc
    return dict(ps=r, ret=rust(ret) if ret else '()', R=False, env=env, opt=opt, rt=ret or '()', omision=omi)
def traduce(archivo, nombres=()):
    fs = funciones(archivo)
    fs = {n: g for n, g in fs.items() if nombres or not any(t.s in ('GuiDrawingArea', 'Editor', 'MelderFile') for t in g['ps']) and n != 'init' and not n.endswith(('v1_info', 'initClass', 'cb_expose'))}
    if nombres: fs = {n: g for n, g in fs.items() if n in nombres}
    for n in fs: FIRMAS.pop(n, None)
    for _ in range(3):
        for n, g in fs.items():
            R = LOTE.get(n, {}).get('R', False); LOTE[n] = firma(n, g); LOTE[n]['R'] = R
        for n, g in fs.items():
            f = Traductor(g['cuerpo'], LOTE[n]['env'], n); f.opt = set(LOTE[n]['opt']); f.ret = LOTE[n]['rt']
            f.come('{'); g['r'] = []
            while f.ve() != '}': g['r'].append(f.inst())
            if f.R: LOTE[n]['R'] = True
            g['avisos'] = f.avisos
    sal = []
    for n, g in fs.items():
        L = LOTE[n]; c = '\n'.join(x for x in g['r'] if x); ret = L['ret']
        # asigna los parámetros por valor que cambian
        f = Traductor(g['cuerpo'], {}, n)
        c = c.replace('(if ', '(if ').replace('*&mut ', '')
        ps = []
        for v, t in L['ps']:
            f.i = 0; ps.append(f'{"mut " if not t.startswith("&") and f.uso_mutable(v) or t.startswith("Option<&mut") else ""}{nom(v)}: {t}')
        for v, t in L['ps']:
            if t.startswith('&mut ') and t[5:] in ('f64', 'i64', 'bool', 'Largo'): c = re.sub(rf'(?<![\w.&*®])(?<!&mut ){v}\b(?!\()', f'*{v}', c); c = c.replace('**', '*')
        tr = (f'R<{ret}>' if L['R'] else ret)
        # try … catch
        def cierra(c, R):
            c = re.sub(r'return RET\((.*)\);', (r'return Ok(\1);' if R else r'return \1;'), c)
            return c.replace('return VACIO;', 'return Ok(());' if R else 'return;')
        c = c.replace('®', '')
        c = re.sub(r'let _ = TRY\{(.*?)\n( *)\};', lambda m: f'let _ = (|| -> R<()> {{{m[1]}\n{m[2]}    Ok(())\n{m[2]}}})();', c, flags=re.S)
        c = c.replace('TRY{', f'(|| -> R<{ret}> {{')
        c = re.sub(r'CATCH\((.*)\)$', lambda m: ')().context(|| ' + m[1] + ('.into()' if m[1].startswith('"') else '') + ')', c, flags=re.M)
        c = cierra(c, L['R'])
        c = re.sub(r'return throw\((.*)\);\n?\Z', r'throw(\1)', c)
        m = re.search(r'(?:^|\n)( *)return (.*);\Z', c)
        if m: c = c[:m.start()] + ('\n' if m.start() else '') + m[1] + m[2]
        elif L['R'] and ret == '()' and not c.rstrip().endswith(')') : c += '\nOk(())'
        c = re.sub(r'\n( +)return (.*);\n( *)\}\)\(\)\.context', r'\n\1\2\n\3})().context', c)
        if ')().context' in c and ret == '()': c = re.sub(r'(;|\})\n( *)\}\)\(\)\.context', r'\1\n\2    Ok(())\n\2})().context', c)
        av = sorted(set(g['avisos']))
        if av: sal.append('// REVISAR: ' + '; '.join(av)[:9000])
        sal.append(f'pub fn {n}({", ".join(ps)})' + (f' -> {tr}' if tr != '()' else '') + ' {\n' + Traductor.sangra(None, c, 1) + '\n}')
    return '\n'.join(sal) + '\n'
if __name__ == '__main__':
    lee_firmas(); lee_const(); lee_graficas()
    sys.stdout.reconfigure(encoding='utf8')
    print(traduce(sys.argv[1], sys.argv[2:]))
