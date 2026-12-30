# SPDX-License-Identifier: GPL-3.0-or-later
"""Traduce a Rust, archivo por archivo, el C de external/espeak de Praat.
Hace de compilador: preprocesa con la configuración de Praat, analiza, calcula los tipos con las reglas de C (promociones, conversiones
implícitas, enteros de Windows) y escribe cada función con las mismas operaciones y en el mismo orden. Une a*b+c en una sola operación (FMA)
donde lo hace clang. No interpreta el código: lo que no entiende es un error y no se escribe. Lo usa espeak.py."""
import re
class T:
    __slots__ = 'k t l f h'.split()
    def __init__(s, k, t, l, f, h=frozenset()): s.k, s.t, s.l, s.f, s.h = k, t, l, f, h
    def __repr__(s): return f'{s.t}@{s.f}:{s.l}'
class Fallo(Exception): pass
LEX = re.compile(r'''(?P<num>0[xX][0-9a-fA-F]+[uUlL]*|(?:\d+\.\d*|\.\d+|\d+)(?:[eE][+-]?\d+)?[fFuUlL]*)|(?P<chr>L?'(?:\\.|[^'\\])+')|(?P<id>[A-Za-z_]\w*)|(?P<str>"(?:\\.|[^"\\])*")|(?P<op>\.\.\.|->|\+\+|--|<<=|>>=|<<|>>|<=|>=|==|!=|&&|\|\||[-+*/%&|^]=|::|\#\#|[-+*/%&|^~!<>=?:;,.(){}\[\]#\\@$`])|(?P<ws>\s+)''')
def sin_comentarios(s):
    s = s.replace('\r', '').replace('\\\n', ' ')
    return re.sub(r'"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])+\'|//[^\n]*|/\*.*?\*/', lambda m: m[0] if m[0][0] in '"\'' else ' ' + '\n' * m[0].count('\n'), s, flags=re.S)
def lexa(s, f, l0=1):
    r, i, l = [], 0, l0
    while i < len(s):
        m = LEX.match(s, i)
        if not m: raise Fallo(f'{f}:{l}: no entiendo {s[i:i+20]!r}')
        if m.lastgroup != 'ws': r.append(T(m.lastgroup, m[0], l, f))
        l += m[0].count('\n'); i = m.end()
    return r
I32, U32, I8, U8, I16, U16, I64, U64 = [('i', b, s) for b, s in ((32, 1), (32, 0), (8, 1), (8, 0), (16, 1), (16, 0), (64, 1), (64, 0))]
F32, F64, BOOL, VOID, NADA = ('f', 32), ('f', 64), ('bool',), ('void',), ('p', ('void',))
class Reg:
    def __init__(s, nombre, union, f): s.n, s.u, s.f, s.c = nombre, union, f, None
CLAVES = set('as break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self static struct super trait true type unsafe use where while async await box final macro override priv typeof unsized virtual yield try abstract do become gen'.split())
def rn(n): return n + '_' if n in CLAVES else n

class Mundo:   # lo común a todos los archivos
    def __init__(s, carpeta, previo, salta):
        s.dir, s.salta = carpeta, salta
        s.typedefs, s.tags, s.consts, s.globales, s.funciones = {}, {}, {}, {}, {}
        s.regs, s.datos, s.defs, s.constorden = [], {}, {}, []
        s.previo = previo; s.vistas = set(); s.faltan = {}
class Prepro:
    def __init__(s, m, cpp): s.m, s.mac, s.cpp = m, {}, cpp
    def texto(s, f): return s.m.previo if f == 'sistema.h' else (s.m.dir / f).read_text(encoding='utf8')
    def archivo(s, f):
        out, buf, pila = [], [], []   # pila: [activo, ya, padre activo]
        def suelta(): out.extend(s.expande(buf)); buf.clear()
        for n, linea in enumerate(sin_comentarios(s.texto(f)).split('\n'), 1):
            m = re.match(r'\s*#\s*(\w+)\s*(.*)', linea); vivo = all(p[0] for p in pila)
            if not m:
                if vivo and linea.strip(): buf.extend(lexa(linea, f, n))
                continue
            d, r = m[1], m[2].strip()
            if d in ('if', 'ifdef', 'ifndef'):
                c = vivo and (s.cond(r, f, n) if d == 'if' else (r.split()[0] in s.mac) == (d == 'ifdef')); pila.append([c, c, vivo])
            elif d == 'elif': p = pila[-1]; p[0] = p[2] and not p[1] and s.cond(r, f, n); p[1] = p[1] or p[0]
            elif d == 'else': p = pila[-1]; p[0] = p[2] and not p[1]; p[1] = True
            elif d == 'endif': pila.pop()
            elif not vivo: pass
            elif d == 'include':
                q = re.match(r'"([^"]+)"', r)
                if q and (s.m.dir / q[1]).exists() and q[1] not in ('espeak_praat.h',): suelta(); out += s.archivo(q[1])
            elif d == 'define':
                suelta()
                q = re.match(r'(\w+)(\(([^)]*)\))?\s*(.*)', r)
                s.mac[q[1]] = ([x.strip() for x in q[3].split(',')] if q[2] else None, lexa(q[4], f, n), f)
            elif d == 'undef': suelta(); s.mac.pop(r, None)
        suelta(); return out
    def cond(s, r, f, n):
        if '__has_' in r: return False
        r = re.sub(r'defined\s*\(?\s*(\w+)\s*\)?', lambda m: '1' if m[1] in s.mac else '0', r)
        t = s.expande(lexa(r, f, n), False)
        return bool(eval(' '.join({'&&': 'and', '||': 'or', '!': 'not '}.get(x.t, '0' if x.k == 'id' else re.sub('[uUlL]+$', '', x.t)) for x in t)))
    def expande(s, ts, const=True):
        out, i, ts = [], 0, list(ts)
        while i < len(ts):
            t = ts[i]
            if t.k != 'id' or t.t not in s.mac or t.t in t.h: out.append(t); i += 1; continue
            ps, cuerpo, f = s.mac[t.t]; h = t.h | {t.t}
            if ps is None:
                if const and s.constante(t.t, cuerpo, f): out.append(T('id', t.t, t.l, t.f, h)); i += 1; continue
                ts[i:i+1] = [T(x.k, x.t, t.l, t.f, x.h | h) for x in cuerpo]; continue
            if i + 1 >= len(ts) or ts[i+1].t != '(': out.append(t); i += 1; continue
            j, n, args = i + 2, 1, [[]]
            while n:
                x = ts[j]
                if x.t in '([{': n += 1
                if x.t in ')]}': n -= 1
                if n == 1 and x.t == ',': args.append([])
                elif n: args[-1].append(x)
                j += 1
            var = ps and ps[-1] == '...'
            a = {p: s.expande(x, const) for p, x in zip(ps, args)}
            r = []
            for x in cuerpo: r += [T(y.k, y.t, t.l, t.f, y.h) for y in a[x.t]] if x.k == 'id' and x.t in a and not var else [T(x.k, x.t, t.l, t.f, x.h | h)]
            ts[i:j] = r
        return out
    def constante(s, n, cuerpo, f):
        """¿Es la macro un número? Entonces se queda su nombre como constante."""
        if not cuerpo or not (len(cuerpo) == 1 or len(cuerpo) == 2 and cuerpo[0].t == '-' or cuerpo[0].t == '(' and s.cierra(cuerpo) == len(cuerpo) - 1): return False
        k = (n, s.cpp if f.endswith('.cpp') else 'h')
        if k in s.m.consts: return s.m.consts[k] is not None
        if cuerpo[0].k in ('str', 'id'): 
            if cuerpo[0].k == 'str': s.m.consts[k] = None; return False
        try:
            t = s.expande(cuerpo); p = Parser(s.m, t, s.cpp); e = p.expr(); v = p.ceval(e) if p.i == len(t) else None
        except (Fallo, IndexError): v = None
        s.m.consts[k] = v and (v[0], v[1], cuerpo[0].t if len(cuerpo) == 1 else '')
        if v: s.m.constorden.append(k)
        return bool(v)
    def cierra(s, c):
        n = 0
        for i, x in enumerate(c):
            n += (x.t == '(') - (x.t == ')')
            if not n: return i
ESPEC = set('static extern const volatile register inline typedef struct union enum unsigned signed char short int long float double void bool'.split())
def escapes(s):
    b, i, s = bytearray(), 0, s.encode()
    E = {110: 10, 116: 9, 114: 13, 48: 0, 92: 92, 34: 34, 39: 39, 97: 7, 98: 8, 102: 12, 118: 11}
    while i < len(s):
        if s[i] != 92: b.append(s[i]); i += 1; continue
        m = re.match(rb'\\x([0-9a-fA-F]+)|\\([0-7]{1,3})', s[i:])
        if m: b.append(int(m[1], 16) & 255 if m[1] else int(m[2], 8) & 255); i += m.end()
        else: b.append(E[s[i+1]]); i += 2
    return bytes(b)
def envuelve(v, t):
    if t[0] == 'i':
        v &= (1 << t[1]) - 1
        if t[2] and v >> (t[1] - 1): v -= 1 << t[1]
    return v
def promo(t):
    if t == BOOL or t[0] == 'i' and t[1] < 32: return I32
    return t
def comun(a, b):
    a, b = promo(a), promo(b)
    if a[0] == 'f' or b[0] == 'f': return F64 if F64 in (a, b) else F32
    if a == b: return a
    if a[1] != b[1]: return a if a[1] > b[1] else b
    return ('i', a[1], 0)
class Parser:
    def __init__(s, m, ts, cpp): s.m, s.ts, s.i, s.cpp = m, ts, 0, cpp
    def err(s, x): raise Fallo(f'{s.ts[min(s.i, len(s.ts)-1)]}: {x}')
    def p(s, o=0): return s.ts[s.i+o].t if s.i + o < len(s.ts) else ''
    def k(s, o=0): return s.ts[s.i+o].k if s.i + o < len(s.ts) else ''
    def n(s): s.i += 1; return s.ts[s.i-1].t
    def a(s, t):
        if s.p() == t: s.i += 1; return True
    def e(s, t):
        if not s.a(t): s.err(f'esperaba {t}, hay {s.p()}')
    # --- tipos
    def tipo_aqui(s, o=0): t = s.p(o); return s.k(o) == 'id' and (t in ESPEC or t in s.m.typedefs or t in s.m.tags)
    def espec(s):
        fl, w, t = set(), [], None
        while True:
            x = s.p()
            if x in ('static', 'extern', 'const', 'volatile', 'register', 'inline', 'typedef'): fl.add(x); s.i += 1
            elif x in ('struct', 'union'): s.i += 1; t = s.registro(x == 'union')
            elif x == 'enum': s.i += 1; t = s.enum()
            elif x in ESPEC: w.append(x); s.i += 1
            elif t is None and not w and x in s.m.typedefs: t = s.m.typedefs[x]; s.i += 1
            elif t is None and not w and x in s.m.tags and s.k() == 'id': t = s.m.tags[x]; s.i += 1
            else: break
        if t is None:
            u = 0 if 'unsigned' in w else 1
            if not w: s.err('esperaba un tipo')
            t = VOID if 'void' in w else BOOL if 'bool' in w else F64 if 'double' in w else F32 if 'float' in w else ('i', 8, u) if 'char' in w else ('i', 16, u) if 'short' in w else ('i', 64, u) if w.count('long') == 2 else ('i', 32, u)
        return t, fl
    def registro(s, union):
        tag = s.n() if s.k() == 'id' else None
        if not tag and s.p() == '{' and s.ts[s.i].f.endswith('.h'): tag2 = f'@{s.ts[s.i].f}:{s.ts[s.i].l}'
        else: tag2 = tag
        if tag2 in s.m.tags: t = s.m.tags[tag2]
        else:
            t = ('s', Reg(tag, union, s.ts[s.i-1].f))
            if tag2: s.m.tags[tag2] = t
        if s.a('{'):
            c = []
            while not s.a('}'):
                b, _ = s.espec()
                while True:
                    n, q = s.declarador(b); c.append((n, q))
                    if b[0] == 's' and b[1].n is None: b[1].n = 'Campo_' + n
                    if s.a(':'): s.err('campo de bits')
                    if not s.a(','): break
                s.e(';')
            if t[1].c is None: t[1].c = c; s.m.regs.append(t[1])
            elif [x[0] for x in t[1].c] != [x[0] for x in c]: s.err(f'dos registros {tag} distintos')
        return t
    def enum(s):
        if s.k() == 'id': s.m.tags[s.n()] = I32
        if s.a('{'):
            v = 0
            while not s.a('}'):
                n = s.n()
                if s.a('='): v = s.ceval(s.asig())[1]
                f = s.ts[s.i-1].f; k = (n, s.cpp if f.endswith('.cpp') else 'h')
                if k not in s.m.consts: s.m.consts[k] = (I32, v, ''); s.m.constorden.append(k)
                v += 1; s.a(',')
        return I32
    def declarador(s, b):
        while True:
            if s.a('*'): b = ('p', b)
            elif s.p() in ('const', 'volatile', '__restrict'): s.i += 1
            else: break
        if s.p() == '(' and s.p(1) != ')' and (not s.tipo_aqui(1) or s.p(2) == ')' and s.p(3) == '('):
            i0 = s.i + 1; n = 0
            while True:
                n += (s.p() == '(') - (s.p() == ')'); s.i += 1
                if not n: break
            b = s.sufijo(b); fin = s.i; s.i = i0; r = s.declarador(b); s.i = fin; return r
        n = s.n() if s.k() == 'id' else None
        return n, s.sufijo(b)
    def sufijo(s, b):
        if s.a('['):
            n = None
            if not s.a(']'):
                v = s.ceval(s.asig()); s.e(']')
                if not v: s.err('tamaño no constante')
                n = v[1]
            b = s.sufijo(b); return ('a', b, n)
        if s.a('('):
            ps, var = [], False
            if s.p() == 'void' and s.p(1) == ')': s.i += 1
            while not s.a(')'):
                if s.a('...'): var = True; continue
                t, _ = s.espec(); n, t = s.declarador(t)
                if t[0] == 'a': t = ('p', t[1])
                if t[0] == 'fn': t = ('p', t)
                ps.append((n, t)); s.a(',')
            return ('fn', b, tuple(ps), var)
        return b
    def tipo_nombre(s): t, _ = s.espec(); return s.declarador(t)[1]
    # --- expresiones
    def expr(s):
        e = s.asig()
        while s.a(','): e = ['comma', e, s.asig()]
        return e
    def asig(s):
        a = s.terna()
        if s.p() in ('=', '+=', '-=', '*=', '/=', '%=', '&=', '|=', '^=', '<<=', '>>='): o = s.n(); return ['asg', o[:-1], a, s.asig()]
        return a
    def terna(s):
        c = s.bin(0)
        if s.a('?'): a = s.expr(); s.e(':'); return ['cond', c, a, s.asig()]
        return c
    P = [['||'], ['&&'], ['|'], ['^'], ['&'], ['==', '!='], ['<', '>', '<=', '>='], ['<<', '>>'], ['+', '-'], ['*', '/', '%']]
    def bin(s, n):
        if n == 10: return s.un()
        a = s.bin(n + 1)
        while s.p() in s.P[n] and s.k() == 'op': o = s.n(); a = ['bin', o, a, s.bin(n + 1)]
        return a
    def un(s):
        t = s.p()
        if s.k() == 'op':
            if t in ('++', '--'): s.i += 1; return ['pre', t, s.un()]
            if t in ('-', '+', '!', '~', '*', '&'): s.i += 1; return ['un', t, s.un()]
            if t == '(' and s.tipo_aqui(1): s.i += 1; q = s.tipo_nombre(); s.e(')'); return ['cast', q, s.un()]
        if t == 'sizeof':
            s.i += 1
            if s.p() == '(' and s.tipo_aqui(1): s.i += 1; q = s.tipo_nombre(); s.e(')'); return ['sizeT', q]
            return ['sizeE', s.un()]
        if t == 'static_cast': s.i += 1; s.e('<'); q = s.tipo_nombre(); s.e('>'); s.e('('); e = s.expr(); s.e(')'); return ['cast', q, e]
        return s.post()
    def post(s):
        k, t = s.k(), s.n()
        if k == 'num': e = ['num', *s.numero(t), t]
        elif k == 'chr': b = escapes(t[t.index("'")+1:-1]); e = ['num', I32 if len(b) > 1 else I8, int.from_bytes(b, 'big') if len(b) > 1 else envuelve(b[0], I8), "'" + chr(b[0])]
        elif k == 'str':
            b = escapes(t[1:-1])
            while s.k() == 'str': b += escapes(s.n()[1:-1])
            e = ['str', b]
        elif t == '(': e = ['par', s.expr()]; s.e(')')
        elif t in ('NULL', 'nullptr'): e = ['null']
        elif t in ('true', 'false'): e = ['bool', t]
        elif k == 'id': e = ['id', t]
        else: s.i -= 1; s.err('expresión')
        while True:
            if s.a('['): x = s.expr(); s.e(']'); e = ['idx', e, x]
            elif s.a('('):
                a = []
                while not s.a(')'): a.append(s.asig()); s.a(',')
                e = ['call', e, a]
            elif s.a('.'): e = ['mem', e, s.n()]
            elif s.a('->'): e = ['mem', ['un', '*', e], s.n()]
            elif s.p() in ('++', '--'): e = ['post', s.n(), e]
            else: return e
    def numero(s, t):
        if re.match('0[xX]', t): m = re.match('(0[xX][0-9a-fA-F]+)(.*)', t); v = int(m[1], 16); u = m[2].lower(); hexa = True
        elif re.search(r'[.eE]|f$|F$', t): return (F32, float(t[:-1])) if t[-1] in 'fF' else (F64, float(t))
        else: m = re.match(r'(\d+)(.*)', t); u = m[2].lower(); hexa = m[1][0] == '0' and len(m[1]) > 1; v = int(m[1], 8 if hexa else 10)
        for q in ((U32, U64) if 'u' in u else (I32, U32, I64, U64) if hexa else (I32, I64)):
            if u.count('l') < 2 or q[1] == 64:
                if v < 1 << (q[1] - q[2]): return q, v
    def tam(s, t):
        if t[0] in 'if' and t[0] != 'fn': return t[1] // 8, t[1] // 8
        if t == BOOL or t == VOID: return 1, 1
        if t[0] == 'p': return 8, 8
        if t[0] == 'a': a, b = s.tam(t[1]); return a * t[2], b
        if t[0] == 's':
            o = al = 0
            for _, q in t[1].c:
                a, b = s.tam(q); al = max(al, b)
                if t[1].u: o = max(o, a)
                else: o = (o + b - 1) // b * b + a
            return (o + al - 1) // al * al, al
        raise Fallo('sizeof ' + str(t))
    def const(s, n): return s.m.consts.get((n, s.cpp)) or s.m.consts.get((n, 'h'))
    def ceval(s, e):
        """(tipo, valor) si la expresión es constante."""
        k = e[0]
        if k == 'num': return e[1], e[2]
        if k == 'par': return s.ceval(e[1])
        if k == 'bool': return BOOL, int(e[1] == 'true')
        if k == 'id': c = s.const(e[1]); return c and c[:2]
        if k == 'sizeT': return U64, s.tam(e[1])[0]
        if k == 'sizeE': return s.ceval_sizeof(e[1])
        if k == 'cast':
            v = s.ceval(e[2])
            if v and e[1][0] == 'i': return e[1], envuelve(int(v[1]), e[1])
            if v and e[1][0] == 'f': return e[1], float(v[1])
        if k == 'un' and e[1] in '-+~!':
            v = s.ceval(e[2])
            if v and v[0][0] in ('i', 'f', 'bool'):
                t = promo(v[0]); x = v[1]
                if e[1] == '!': return BOOL, int(not x)
                return t, envuelve({'-': lambda: -x, '+': lambda: x, '~': lambda: ~x}[e[1]](), t)
        if k == 'cond':
            c = s.ceval(e[1]); a, b = s.ceval(e[2]), s.ceval(e[3])
            if c and a and b: return a if c[1] else b
        if k == 'bin':
            a, b = s.ceval(e[2]), s.ceval(e[3])
            if not a or not b: return None
            o, x, y = e[1], a[1], b[1]
            if o in ('<', '>', '<=', '>=', '==', '!='): return BOOL, int(eval(f'x{o}y'))
            if o == '&&': return BOOL, int(bool(x and y))
            if o == '||': return BOOL, int(bool(x or y))
            if o in ('<<', '>>'): t = promo(a[0]); return t, envuelve(x << y if o == '<<' else x >> y, t)
            t = comun(a[0], b[0])
            if t[0] == 'f':
                x, y = float(x), float(y); v = x + y if o == '+' else x - y if o == '-' else x * y if o == '*' else x / y
                import struct
                return t, struct.unpack('f', struct.pack('f', v))[0] if t == F32 else v
            if o == '/': v = abs(x) // abs(y) * (1 if (x < 0) == (y < 0) else -1)
            elif o == '%': v = abs(x) % abs(y) * (-1 if x < 0 else 1)
            else: v = eval(f'x{o}y')
            return t, envuelve(v, t)
    def ceval_sizeof(s, e):
        while e[0] == 'par': e = e[1]
        g = e[0] == 'id' and (s.m.globales.get((e[1], s.cpp)) or s.m.globales.get(e[1]))
        return (U64, s.tam(g)[0]) if g else None
    # --- sentencias y declaraciones
    def bloque(s):
        s.e('{'); r = []
        while not s.a('}'): r.append(s.sent())
        return ['block', r]
    def decl(s):
        t, fl = s.espec(); r = []
        while s.p() != ';':
            n, q = s.declarador(t); i = None
            if s.a('='): i = s.ini()
            r.append((n, s.completa(q, i), i, fl))
            if not s.a(','): break
        s.e(';'); return ['decl', r]
    def ini(s):
        if s.a('{'):
            r = []
            while not s.a('}'):
                if s.p() in ('.', '[') : s.err('inicializador con nombre')
                r.append(s.ini()); s.a(',')
            return ['init', r]
        return s.asig()
    def completa(s, t, i):
        if t[0] == 'a' and t[2] is None and i:
            if i[0] == 'str': return ('a', t[1], len(i[1]) + 1)
            if t[1][0] in ('a', 's') and not (i[1] and i[1][0][0] == 'init') and not (t[1][0] == 'a' and i[1][0][0] == 'str'): s.err('llaves omitidas en un vector sin tamaño')
            return ('a', t[1], len(i[1]))
        return t
    def sent(s):
        t, l = s.p(), s.ts[s.i].l
        if t == '{': return s.bloque()
        if t == ';': s.i += 1; return ['vacia']
        if s.k() == 'id':
            if t == 'if':
                s.i += 1; s.e('('); c = s.expr(); s.e(')'); a = s.sent(); b = s.sent() if s.a('else') else None; return ['if', c, a, b]
            if t == 'while': s.i += 1; s.e('('); c = s.expr(); s.e(')'); return ['while', c, s.sent()]
            if t == 'do': s.i += 1; b = s.sent(); s.e('while'); s.e('('); c = s.expr(); s.e(')'); s.e(';'); return ['do', b, c]
            if t == 'for':
                s.i += 1; s.e('(')
                if s.a(';'): a = None
                elif s.tipo_aqui(): a = s.decl()
                else: a = ['expr', s.expr()]; s.e(';')
                c = None if s.p() == ';' else s.expr(); s.e(';')
                n = None if s.p() == ')' else s.expr(); s.e(')'); return ['for', a, c, n, s.sent()]
            if t == 'switch': s.i += 1; s.e('('); c = s.expr(); s.e(')'); return ['switch', c, s.sent()]
            if t == 'case': s.i += 1; c = s.terna(); s.e(':'); return ['case', c]
            if t == 'default': s.i += 1; s.e(':'); return ['default']
            if t in ('break', 'continue'): s.i += 1; s.e(';'); return [t]
            if t == 'goto': s.i += 1; n = s.n(); s.e(';'); return ['goto', n]
            if t == 'return': s.i += 1; e = None if s.p() == ';' else s.expr(); s.e(';'); return ['return', e]
            if s.p(1) == ':' and s.p(2) != ':': s.i += 2; return ['label', t]
            if s.tipo_aqui() and not (s.p(1) in ("(", "=", "[", ".", "->", "++", "--", "+=") and t not in ESPEC): return s.decl()
        e = s.expr(); s.e(';'); return ['expr', e]
    def unidad(s):
        while s.i < len(s.ts):
            if s.a(';'): continue
            t0 = s.ts[s.i]; t, fl = s.espec(); td = 'typedef' in fl
            if s.a(';'): continue
            while True:
                n, q = s.declarador(t)
                if td:
                    if t[0] == 's' and t[1].n is None and q is t: t[1].n = n
                    s.m.typedefs.setdefault(n, q)
                elif q[0] == 'fn':
                    if q[1] != VOID or True: s.m.funciones[(n, s.cpp) if 'static' in fl and t0.f.endswith('.cpp') else n] = q
                    if s.p() == '{':
                        if n in s.m.salta: s.salta_bloque(); break
                        s.m.defs.setdefault(t0.f, {})[n] = (q, s.bloque(), 'static' in fl, t0.l); break
                else:
                    i = None
                    if s.a('='): i = s.ini()
                    q = s.completa(q, i)
                    kn = (n, s.cpp) if 'static' in fl and t0.f.endswith('.cpp') else n
                    g = s.m.globales.get(kn)
                    if 'extern' not in fl or i: s.m.datos.setdefault(t0.f, {}); d = s.m.datos[t0.f]; d[n] = (q, i, 'static' in fl) if n not in d or i else d[n]
                    if g is None or 'extern' not in fl: s.m.globales[kn] = q
                    if 'const' in fl and i and q[0] in 'if':
                        v = s.ceval(i)
                        if v: s.m.consts.setdefault(('=' + n, s.cpp), v)
                if s.a(','): continue
                s.e(';'); break
    def salta_bloque(s):
        n = 0
        while True:
            n += (s.p() == '{') - (s.p() == '}'); s.i += 1
            if not n: return

# ---------------------------------------------------------------- escritura en Rust
def ty(t):
    k = t[0]
    if k == 'i': return ('i' if t[2] else 'u') + str(t[1])
    if k == 'f': return f'f{t[1]}'
    if k == 'bool': return 'bool'
    if k == 'void': return 'u8'
    if k == 'p': return tyfn(t[1]) if t[1][0] == 'fn' else '*mut ' + ty(t[1])
    if k == 'a': return f'[{ty(t[1])}; {t[2]}]'
    if k == 's': return rn(t[1].n)
    if k == 'fn': return tyfn(t)
def tyfn(f): return 'Option<unsafe fn(' + ', '.join(ty(q) for _, q in f[2]) + ')' + ('' if f[1] == VOID else ' -> ' + ty(f[1])) + '>'
def np(c):
    """Quita unos paréntesis que abarquen todo."""
    while c.startswith('('):
        n = 0
        for i, x in enumerate(c):
            n += (x == '(') - (x == ')')
            if not n: break
        if i != len(c) - 1 or c[1] == '{': return c
        c = c[1:-1]
    return c
SIMPLE = re.compile(r'^(a0\(&raw mut [\w.]+\)|c!\("[^"]*"\)|[\w.]+(\[\d+\])?)$')
def par(c): return c if SIMPLE.match(c) or c.startswith('(') and np('(' + c + ')') != '(' + c + ')' and _abarca(c) else f'({c})'
def _abarca(c):
    n = 0
    for i, x in enumerate(c):
        n += (x == '(') - (x == ')')
        if not n: return i == len(c) - 1
# Estáticas de C que usan las funciones hechas a mano de apoyo.rs.
VISIBLES = {'voices_list', 'n_voices_list', 'ReadVoiceFile'}
def cero(t):
    k = t[0]
    if k == 'i': return '0'
    if k == 'f': return '0.0'
    if k == 'bool': return 'false'
    if k == 'p': return 'None' if t[1][0] == 'fn' else 'null_mut()'
    if k == 'a': return f'[{cero(t[1])}; {t[2]}]'
    return 'zeroed()'
def esp(t): return t[0] == 'p'
class Emisor:
    def __init__(s, m, cpp, nombres): s.m, s.cpp, s.G, s.ps = m, cpp, nombres, Parser(m, [T('op', '', 0, cpp)], cpp)
    def err(s, x): raise Fallo(f'{s.cpp}: {s.fn}: {x}')
    # nombres
    def busca(s, n):
        for a in reversed(s.amb):
            if n in a: return a[n]
        g = s.m.globales.get((n, s.cpp)) or s.m.globales.get(n)
        if g: return rn(n), g
    def nuevo(s, n, t):
        r = rn(n)
        while r in s.G or r in s.estaticas: r += '_'
        s.amb[-1][n] = (r, t); return r
    def ce(s, e): return s.ps.ceval(e)
    def lit(s, e):
        while e[0] == 'par': e = e[1]
        if e[0] == 'num': return e[1], e[2], e[3]
        if e[0] == 'un' and e[1] == '-' and e[2][0] == 'num': q = promo(e[2][1]); return q, -e[2][2], ''
    def num(s, t, v, txt=''):
        if t[0] == 'f':
            if t == F32:
                import struct; v = struct.unpack('f', struct.pack('f', float(v)))[0]; r = repr(float(v)); 
            else: r = repr(float(v))
            return r if r[0] != '-' else f'({r})'
        if t == BOOL: return 'true' if v else 'false'
        w = envuelve(int(v), t)
        if txt[:1] == "'" and w == v and v < 127 and txt[1].isprintable():
            c = {"'": "\\'", '\\': '\\\\'}.get(txt[1], txt[1]); return f"(b'{c}' as {ty(t)})" if t != U8 else f"b'{c}'"
        r = txt.lower().rstrip('ul') if txt[:2].lower() == '0x' and w == v else str(w)
        return r if w >= 0 else f'({r})'
    # conversiones
    def conv(s, c, a, b):
        if a == b: return c
        ka, kb = a[0], b[0]
        if kb == 'void': return c
        if kb == 'bool':
            if ka == 'p': return f'{par(c)}.is_some()' if a[1][0] == 'fn' else f'(!{par(c)}.is_null())'
            return f'({c} != 0.0)' if ka == 'f' else f'({c} != 0)'
        if ka == 'bool': return f'({c} as {ty(b)})' if kb == 'i' else f'({c} as i32 as {ty(b)})'
        if ka == 'f' and kb == 'i': return f'(d2i{64 if b in (U32, I64, U64) else 32}({np(c)}{"" if a == F64 else " as f64"}) as {ty(b)})' if b not in (I32, I64) else f'd2i{b[1]}({np(c)}{"" if a == F64 else " as f64"})'
        if ka == 'p' and kb == 'p':
            if a[1] == b[1]: return c
            if b[1][0] == 'fn' or a[1][0] == 'fn':
                if b[1][0] == 'fn' and a[1][0] == 'fn' and tyfn(a[1]) == tyfn(b[1]): return c
                return f'core::mem::transmute::<{ty(a)}, {ty(b)}>({c})'
            return f'({c} as {ty(b)})'
        if kb == 'p': return f'({c} as isize as {ty(b)})'
        if kb in 'if' and ka in ('i', 'f', 'p'): return f'({c} as {ty(b)})'
        s.err(f'conversión de {a} a {b}: {c}')
    def cv(s, e, b):
        """Valor de e convertido a b."""
        x = e
        while x[0] == 'par': x = x[1]
        if x[0] == 'null': return cero(b) if b[0] == 'p' else s.num(b, 0)
        l = s.lit(x)
        if l and b[0] in ('i', 'f', 'bool') and not (l[0][0] == 'f' and b[0] == 'i'): return s.num(b, l[1], l[2])
        if l and l[1] == 0 and b[0] == 'p': return cero(b)
        c, t = s.rv(x); return s.conv(c, t, b)
    def cond(s, e):
        while e[0] == 'par': e = e[1]
        l = s.lit(e)
        if l: return 'true' if l[1] else 'false'
        if e[0] == 'un' and e[1] == '!':
            x = e[2]
            while x[0] == 'par': x = x[1]
            c, t = s.rv(x) if not (x[0] in ('un', 'bin') and x[1] in ('!', '&&', '||')) else (s.cond(x), BOOL)
            if t[0] == 'i': return f'({c} == 0)'
            if t[0] == 'p': return f'{par(c)}.is_none()' if t[1][0] == 'fn' else f'{par(c)}.is_null()'
            if t[0] == 'f': return f'({c} == 0.0)'
            return f'!{par(c)}'
        if e[0] == 'bin' and e[1] in ('&&', '||'): return f'({s.cond(e[2])} {e[1]} {s.cond(e[3])})'
        c, t = s.rv(e); return s.conv(c, t, BOOL)
    # lugares
    def lv(s, e):
        k = e[0]
        if k == 'par': return s.lv(e[1])
        if k == 'id':
            b = s.busca(e[1])
            if b: return b
        if k == 'un' and e[1] == '*':
            c, t = s.rv(e[2])
            if t[0] != 'p': s.err('* de algo que no es puntero')
            return f'(*{c})', t[1]
        if k == 'idx':
            c, t = s.rv(e[1])
            if t[0] != 'p': s.err('índice de algo que no es puntero')
            l = s.ce(e[2]) if e[2][0] in ('num', 'id') else None; x = e[1]
            while x[0] == 'par': x = x[1]
            if l and c.startswith('a0('):
                q = s.lv(x)[1]
                if 0 <= l[1] < q[2]: return f'{c[12:-1]}[{l[1] if e[2][0] == "num" else rn(e[2][1]) + " as usize"}]', t[1]
            return f'(*{par(c)}.offset({s.isize(e[2])}))', t[1]
        if k == 'mem':
            c, t = s.lv(e[1])
            if t[0] != 's': s.err(f'campo {e[2]} de {t}')
            for n, q in t[1].c:
                if n == e[2]: return f'{c}.{rn(n)}', q
            s.err(f'no hay campo {e[2]} en {t[1].n}')
        if k == 'str': return '*' + s.cadena(e[1]), ('a', I8, len(e[1]) + 1)
        if k in ('call', 'cast', 'cond', 'asg'): return s.rv(e)
        s.err(f'no es un lugar: {e[:2]}')
    def isize(s, e, neg=False):
        l = s.lit(e)
        if l: return str(-l[1] if neg else l[1])
        c, t = s.rv(e); c = f'({c} as isize)'
        return '-' + c if neg else np(c)
    def cadena(s, b):
        x = ''.join('\\"' if c == 34 else '\\\\' if c == 92 else chr(c) if 32 <= c < 127 else f'\\x{c:02x}' for c in b + b'\0').replace('\\x00', '\\0')
        return f'(b"{x}".as_ptr() as *mut i8)' if '\\x' in x or not x.endswith('\\0') or '\\0' in x[:-2] else f'c!("{x[:-2]}")'
    def puro(s, e): return not isinstance(e, list) or e[0] not in ('asg', 'pre', 'post', 'call') and all(s.puro(x) for x in e)
    def dir(s, e):
        while e[0] == 'par': e = e[1]
        if e[0] == 'un' and e[1] == '*': return s.rv(e[2])
        if e[0] == 'idx': c, t = s.rv(e[1]); return f'{par(c)}.offset({s.isize(e[2])})', t
        if e[0] == 'id' and not s.busca(e[1]): return s.rv(e)
        c, t = s.lv(e); return f'(&raw mut {np(c) if c.startswith("(") and _abarca(c) else c})', ('p', t)
    # valores
    def rv(s, e):
        k = e[0]
        if k == 'par': return s.rv(e[1])
        if k == 'num': return s.num(promo(e[1]) if e[1][0] == 'i' else e[1], e[2], e[3]), promo(e[1])
        if k == 'str': return s.cadena(e[1]), ('p', I8)
        if k == 'null': return 'null_mut::<u8>()', NADA
        if k == 'bool': return e[1], BOOL
        if k == 'sizeT': return f'(size_of::<{ty(e[1])}>() as u64)', U64
        if k == 'sizeE':
            x = e[1]
            while x[0] == 'par': x = x[1]
            t = s.lv(x)[1] if x[0] in ('id', 'idx', 'mem', 'str') or x[0] == 'un' and x[1] == '*' else s.rv(x)[1]
            return f'(size_of::<{ty(t)}>() as u64)', U64
        if k == 'id':
            if s.busca(e[1]): return s.decae(*s.lv(e))
            c = s.ps.const(e[1])
            if c: s.usadas.add(e[1]); return rn(e[1]), c[0]
            f = s.m.funciones.get((e[1], s.cpp)) or s.m.funciones.get(e[1])
            if f: return f'Some({rn(e[1])} as {tyfn(f)[7:-1]})', ('p', f)
            s.err('nombre desconocido ' + e[1])
        if k in ('idx', 'mem'): return s.decae(*s.lv(e))
        if k == 'cast':
            if e[1] == VOID: c, t = s.rv(e[2]); return c, VOID
            return s.cv(e[2], e[1]), e[1]
        if k == 'un':
            o = e[1]
            if o == '*': return s.decae(*s.lv(e))
            if o == '&': return s.dir(e[2])
            if o == '!': return s.cond(e), BOOL
            c, t = s.rv(e[2]); q = promo(t); c = s.conv(c, t, q)
            if o == '+': return c, q
            if o == '~': return f'(!{par(c)})', q
            if q[0] == 'i' and not q[2]: return f'{s.recv(c, q)}.wrapping_neg()', q
            return f'(-{par(c)})', q
        if k == 'cond':
            c = np(s.cond(e[1])); a, b = e[2], e[3]
            na, nb = s.nulo(a), s.nulo(b)
            ta = NADA if na else s.rv(a)[1]; tb = NADA if nb else s.rv(b)[1]
            t = (tb if na or s.cero_lit(a) and tb[0] == 'p' else ta) if 'p' in (ta[0], tb[0]) else ta if ta == tb else comun(ta, tb)
            return f'(if {c} {{ {np(s.cv(a, t))} }} else {{ {np(s.cv(b, t))} }})', t
        if k == 'comma': return f'({{ {s.efecto(e[1])} {np(s.rv(e[2])[0])} }})', s.rv(e[2])[1]
        if k in ('pre', 'post'):
            c, t = s.dir(e[2]); return f'{k}({np(c)}, {1 if e[1] == "++" else -1})', t[1]
        if k == 'asg':
            p, t = s.lv(e[2])
            if e[1] == '':
                v = np(s.cv(e[3], t))
                if s.puro(e[2]): return f'({{ let v_: {ty(t)} = {v}; {np(p)} = v_; v_ }})', t
                q, _ = s.dir(e[2]); return f'({{ let v_: {ty(t)} = {v}; *{par(q)} = v_; v_ }})', t
            if s.puro(e[2]): return f'({{ {s.compuesta(e)} {np(p)} }})', t
            q, _ = s.dir(e[2]); return f'({{ let q_ = {np(q)}; {s.compuesta(e, "(*q_)")} *q_ }})', t
        if k == 'call': return s.llama(e)
        if k == 'bin':
            o, a, b = e[1:]
            if o in ('&&', '||'): return s.cond(e), BOOL
            na, nb = s.nulo(a), s.nulo(b)
            if o in ('==', '!=') and (na or nb):
                c, t = s.rv(b if na else a)
                if t[0] == 'p':
                    f = '.is_none()' if t[1][0] == 'fn' else '.is_null()'
                    return (f'{par(c)}{f}' if o == '==' else f'(!{par(c)}{f})'), BOOL
            return s.binaria(o, a, b, *s.rv(a), *s.rv(b))
        s.err(f'expresión {k}')
    def nulo(s, e):
        while e[0] == 'par' or e[0] == 'cast' and e[1][0] == 'p': e = e[-1]
        return e[0] == 'null'
    def cero_lit(s, e): l = s.lit(e); return l and l[1] == 0 or s.nulo(e)
    def decae(s, c, t):
        if t[0] == 'a': return f'a0(&raw mut {c})', ('p', t[1])
        if t[0] == 'fn': return c, ('p', t)
        return c, t
    def recv(s, c, t): return f'({c} as {ty(t)})' if re.match(r'^[0-9]', c) else par(c)
    def producto(s, e, t):
        """Factores de e si es un producto de tipo t (para FMA)."""
        while e and e[0] == 'par': e = e[1]
        if e and e[0] == 'bin' and e[1] == '*' and not s.ce(e):
            a, b = s.rv(e[2]), s.rv(e[3])
            if comun(a[1], b[1]) == t: return s.cv(e[2], t), s.cv(e[3], t)
    def binaria(s, o, a, b, ca, ta, cb, tb):
        """a y b son los árboles (None si ya no lo hay)."""
        if o in ('<', '>', '<=', '>=', '==', '!='):
            if ta[0] == 'p' or tb[0] == 'p':
                if ta[0] != 'p': ca, ta = s.conv(ca, ta, tb), tb
                return f'({ca} {o} {s.conv(cb, tb, ta)})', BOOL
            t = comun(ta, tb) if (ta, tb) != (BOOL, BOOL) else BOOL
            return f'({s.cx(a, ca, ta, t)} {o} {s.cx(b, cb, tb, t)})', BOOL
        if ta[0] == 'p' and tb[0] == 'p' and o == '-': return f'dif({np(ca)}, {np(cb)})', I64
        if ta[0] == 'p' and o in '+-': return f'{par(ca)}.offset({s.isize(b, o == "-") if b else ("-" if o == "-" else "") + "(" + cb + " as isize)"})', ta
        if tb[0] == 'p' and o == '+': return f'{par(cb)}.offset({s.isize(a)})', tb
        if o in ('<<', '>>'):
            t = promo(ta); l = b and s.lit(b)
            return f'({s.cx(a, ca, ta, t)} {o} {l[1] if l else "(" + np(s.conv(cb, tb, I32)) + ")"})', t
        t = comun(ta, tb)
        if t[0] == 'f' and o in '+-':
            m = a and ta == t and s.producto(a, t)
            if m: return f'{s.recf(m[0], t)}.mul_add({np(m[1])}, {"-" + par(s.cx(b, cb, tb, t)) if o == "-" else np(s.cx(b, cb, tb, t))})', t
            m = b and tb == t and s.producto(b, t)
            if m: return f'({"-" if o == "-" else ""}{s.recf(m[0], t)}).mul_add({np(m[1])}, {np(s.cx(a, ca, ta, t))})', t
        x, y = s.cx(a, ca, ta, t), s.cx(b, cb, tb, t)
        if t[0] == 'i' and not t[2] and o in '+-*': return f'{s.recv(x, t)}.wrapping_{ {"+": "add", "-": "sub", "*": "mul"}[o]}({np(y)})', t
        return f'({x} {o} {y})', t
    def recf(s, c, t): return f'({c} as {ty(t)})' if re.match(r'^\(?-?[0-9]', c) else par(c)
    def cx(s, e, c, t, u): return s.cv(e, u) if e and s.lit(e) else s.conv(c, t, u)
    def compuesta(s, e, lugar=None):
        o, a, b = e[1:]; p, t = s.lv(a); p = lugar or p
        if t[0] == 'p': return f'{np(p)} = {np(s.binaria(o, None, b, p, t, *s.rv(b))[0])};'
        cb, tb = s.rv(b); c, q = s.binaria(o, None, b, p, t, cb, tb)
        if q == t and c == f'({p} {o} {s.cx(b, cb, tb, t)})': return f'{np(p)} {o}= {np(s.cx(b, cb, tb, t))};'
        return f'{np(p)} = {np(s.conv(c, q, t))};'
    def efecto(s, e):
        """La expresión como sentencia."""
        while e[0] == 'par': e = e[1]
        k = e[0]
        if k == 'cast' and e[1] == VOID: return '' if s.puro(e[2]) else s.efecto(e[2])
        if k == 'comma': return s.efecto(e[1]) + ' ' + s.efecto(e[2])
        if k == 'cond': return f'if {np(s.cond(e[1]))} {{ {s.efecto(e[2])} }} else {{ {s.efecto(e[3])} }}'
        if k in ('pre', 'post'):
            if s.puro(e[2]): return s.compuesta(['asg', e[1][0], e[2], ['num', I32, 1, '1']])
            return s.rv(e)[0] + ';'
        if k == 'asg':
            p, t = s.lv(e[2])
            if e[1] == '': return f'{np(p)} = {np(s.cv(e[3], t))};'
            if s.puro(e[2]): return s.compuesta(e)
            q, _ = s.dir(e[2])
            return f'{{ let r_ = {np(s.rv(e[3])[0])}; let q_ = {np(q)}; {s.compuesta_r(e, t)} }}' if not s.puro(e[3]) and not s.lit(e[3]) else f'{{ let q_ = {np(q)}; {s.compuesta(e, "(*q_)")} }}'
        if s.puro(e): return ''
        return np(s.rv(e)[0]) + ';'
    def compuesta_r(s, e, t):
        tb = s.rv(e[3])[1]; c, q = s.binaria(e[1], None, None, '(*q_)', t, 'r_', tb); return f'*q_ = {np(s.conv(c, q, t))};'
    def llama(s, e):
        f = e[1]
        while f[0] == 'par' or f[0] == 'un' and f[1] == '*': f = f[-1]
        if f[0] == 'id' and not s.busca(f[1]):
            q = s.m.funciones.get((f[1], s.cpp)) or s.m.funciones.get(f[1])
            if not q: s.m.faltan[f[1]] = s.cpp; return '0', I32
            c = rn(f[1]); s.llamadas.add(f[1])
        else:
            c, q = s.rv(f)
            if q[0] != 'p' or q[1][0] != 'fn': s.err('llamada a algo que no es función')
            q = q[1]; c = f'{par(c)}.unwrap()'
        a = [np(s.cv(x, t)) for x, (_, t) in zip(e[2], q[2])]
        if len(e[2]) < len(q[2]) or len(e[2]) > len(q[2]) and not q[3]: s.err(f'argumentos de {c}')
        if q[3]:
            v = []
            for x in e[2][len(q[2]):]:
                w, t = s.rv(x)
                if t[0] == 'p': v.append(f'arg_({np(w)})')
                elif t[0] == 'f': v.append(f'V::D({np(s.conv(w, t, F64))})')
                else: v.append(f'V::I({np(s.conv(w, t, I64))})')
            a.append('&[' + ', '.join(v) + ']')
        return f'{c}({", ".join(a)})', q[1]
    # inicializadores
    def ini(s, t, i):
        if i is None: return cero(t)
        if t[0] in ('a', 's') and i[0] == 'init': return s.toma(t, list(i[1]))
        if t[0] == 'a' and i[0] == 'str':
            b = i[1] + b'\0' * (t[2] - len(i[1])); return '[' + ', '.join(str(envuelve(x, t[1])) for x in b) + ']'
        if i[0] == 'init': return s.ini(t, i[1][0]) if i[1] else cero(t)
        v = s.ce(i) if t[0] in ('i', 'f') and i[0] not in ('id',) and s.estatico else None
        return s.num(t, v[1], s.lit(i)[2] if s.lit(i) else '') if v else np(s.cv(i, t))
    def toma(s, t, it):
        def uno(q):
            if it[0][0] == 'init' or q[0] not in ('a', 's') or q[0] == 'a' and it[0][0] == 'str': return s.ini(q, it.pop(0))
            if q[0] == 's' and s.tipo_de(it[0]) == q: return s.ini(q, it.pop(0))
            return s.toma(q, it)
        if t[0] == 'a':
            r = []
            while it and len(r) < t[2]: r.append(uno(t[1]))
            z = cero(t[1]); 
            if not r or all(x == z for x in r): return cero(t)
            return '[' + ', '.join(r + [z] * (t[2] - len(r))) + ']'
        c = []
        for n, q in t[1].c[:1] if t[1].u else t[1].c: c.append(f'{rn(n)}: {uno(q) if it else cero(q)}')
        return f'{ty(t)} {{ {", ".join(c)} }}'
    def tipo_de(s, e):
        try: return s.lv(e)[1] if e[0] in ('id', 'mem', 'idx') else s.rv(e)[1]
        except Fallo: return None
    # sentencias
    def linea(s, x):
        if x: s.out.append('    ' * s.ni + x)
    def funcion(s, n, q, cuerpo, est, l, archivo):
        s.fn, s.amb, s.out, s.ni, s.nl, s.saltos, s.usos, s.estaticas, s.ret, s.estatico = n, [{}], [], 1, 0, [], set(), set(), q[1], False
        def rec(x):
            if isinstance(x, list):
                if x and x[0] == 'decl': s.estaticas |= {d[0] for d in x[1] if 'static' in d[3]}
                for y in x: rec(y)
        rec(cuerpo)
        ps = ', '.join(f'mut {s.nuevo(a or f"p{i}_", t)}: {ty(t)}' for i, (a, t) in enumerate(q[2]))
        s.bloque(cuerpo[1])
        if q[1] != VOID and not (cuerpo[1] and cuerpo[1][-1][0] == 'return'): s.linea(cero(q[1]))
        return f'/// {archivo}:{l}\n{"" if est and archivo.endswith(".cpp") and n not in VISIBLES else "pub "}unsafe fn {rn(n)}({ps}){"" if q[1] == VOID else " -> " + ty(q[1])} {{\n' + (f'    pasa("{archivo}:{n}");\n' if s.m.huella else '') + '\n'.join(s.out) + '\n}\n'
    def etiqueta(s, p): s.nl += 1; return f"'{p}{s.nl}"
    def dentro(s, f):
        o, s.out = s.out, []; s.ni += 1; f(); s.ni -= 1; o, s.out = s.out, o; return o
    def bloque(s, ss, alza=False):
        """Sentencias de un bloque. Con etiquetas de goto, las variables se declaran antes."""
        s.amb.append({}); et = [x[1] for x in ss if x[0] == 'label']; base = len(s.out)
        if et:
            s.alza(ss); base = len(s.out)
            for n in et: s.saltos.append(('goto', "'" + n, n))
        for x in ss:
            if x[0] == 'label':
                r = s.out[base:]; del s.out[base:]
                s.linea(f"'{x[1]}: {{"); s.out += r; s.linea('}'); s.saltos = [y for y in s.saltos if y[2] != x[1]]
            else: s.sent(x, bool(et) or alza)
        s.amb.pop()
    def alza(s, ss):
        for x in ss:
            if x[0] == 'decl':
                for n, t, i, fl in x[1]:
                    if 'static' not in fl: s.linea(f'let mut {s.nuevo(n, t)}: {ty(t)} = {cero(t)};')
    def llaves(s, cab, x, fin='}'):
        s.linea(cab + ' {'); r = s.dentro(lambda: s.bloque(x[1] if x[0] == 'block' else [x])); s.out += r; s.linea(fin)
    def sent(s, x, alzada=False):
        k = x[0]
        if k == 'vacia': return
        if k == 'expr':
            e = x[1]
            while e[0] == 'par': e = e[1]
            return s.linea(s.efecto(e))
        if k == 'decl':
            for n, t, i, fl in x[1]:
                if 'static' in fl:
                    s.estatico = True; s.linea(f'static mut {rn(n)}: {ty(t)} = {s.ini(t, i)};'); s.estatico = False; s.amb[-1][n] = (rn(n), t)
                elif alzada:
                    if i: s.linea(f'{s.busca(n)[0]} = {s.ini(t, i)};')
                else:
                    if t[0] == 'fn': continue
                    v = s.ini(t, i); s.linea(f'let mut {s.nuevo(n, t)}: {ty(t)} = {v};')
            return
        if k == 'block': return s.llaves('', x) if x[1] else None
        if k == 'if':
            s.llaves('if ' + np(s.cond(x[1])), x[2], '}'); y = x[3]
            while y:
                s.out.pop()
                if y[0] == 'if': s.llaves('} else if ' + np(s.cond(y[1])), y[2]); y = y[3]
                else: s.llaves('} else', y); y = None
            return
        if k in ('while', 'for', 'do'): return s.bucle(x)
        if k == 'switch': return s.switch(x)
        if k == 'break':
            for y in reversed(s.saltos):
                if y[0] in ('bucle', 'switch'): s.usos.add(y[1]); return s.linea(f'break {y[1]};')
        if k == 'continue':
            for y in reversed(s.saltos):
                if y[0] == 'bucle': s.usos.add(y[2]); return s.linea(f'{y[3]} {y[2]};')
        if k == 'goto':
            for y in s.saltos:
                if y[0] == 'goto' and y[2] == x[1]: return s.linea(f'break {y[1]};')
            s.err('goto hacia atrás')
        if k == 'return':
            if x[1] is None: return s.linea('return;')
            if s.ret == VOID: s.linea(s.efecto(x[1])); return s.linea('return;')
            return s.linea(f'return {np(s.cv(x[1], s.ret))};')
        s.err(f'sentencia {k}')
    def bucle(s, x):
        k = x[0]; s.amb.append({}); L = s.etiqueta('l'); inc = ''
        if k == 'while': c, cuerpo = x[1], x[2]
        elif k == 'do': c, cuerpo = x[2], x[1]
        else:
            _, ini, c, n, cuerpo = x
            if ini and ini[0] == 'decl': s.linea('{'); s.ni += 1
            if ini: s.sent(ini)
            inc = s.efecto(n) if n else ''
        c = 'true' if c is None else np(s.cond(c))
        C = s.etiqueta('c') if inc or k == 'do' else L
        s.saltos.append(('bucle', L, C, 'break' if C != L else 'continue'))
        r = s.dentro(lambda: s.bloque(cuerpo[1] if cuerpo[0] == 'block' else [cuerpo]))
        s.saltos.pop()
        if C != L and C in s.usos: r = ['    ' * (s.ni + 1) + C + ': {'] + ['    ' + y for y in r] + ['    ' * (s.ni + 1) + '}']
        e = L + ': ' if L in s.usos else ''
        s.linea(e + ('loop {' if k == 'do' or c == 'true' else f'while {c} {{'))
        s.out += r; s.ni += 1
        s.linea(inc)
        if k == 'do': s.linea('' if c == 'true' else 'break;' if c == 'false' else f'if !({c}) {{ break; }}')
        s.ni -= 1; s.linea('}')
        if k == 'for' and x[1] and x[1][0] == 'decl': s.ni -= 1; s.linea('}')
        s.amb.pop()
    def acaba(s, ss):
        if not ss: return False
        x = ss[-1]
        if x[0] in ('break', 'return', 'continue', 'goto'): return True
        if x[0] == 'block': return s.acaba(x[1])
        if x[0] == 'if': return bool(x[3]) and s.acaba([x[2]]) and s.acaba([x[3]])
        return False
    def switch(s, x):
        ss = x[2][1]; g = []
        for y in ss:
            if y[0] in ('case', 'default'):
                if not g or g[-1][1]: g.append(([], []))
                g[-1][0].append(y)
            elif g: g[-1][1].append(y)
            elif y[0] != 'decl': s.err('switch raro')
        def anidado(y): return isinstance(y, list) and (bool(y) and y[0] in ('case', 'default') or y[:1] != ['switch'] and any(anidado(z) for z in y))
        for _, c in g:
            if any(anidado(y) for y in c): s.err('case dentro de otro bloque')
        v, t = s.rv(x[1]); t2 = promo(t); v = np(s.conv(v, t, t2)); L = s.etiqueta('s'); s.amb.append({})
        hoist = any(y[0] == 'decl' for y in ss)
        if hoist: s.linea('{'); s.ni += 1; s.alza(ss)
        def patron(cs):
            r, coment = [], []
            for y in cs:
                if y[0] == 'default': r.append('_'); continue
                c = s.ce(y[1]); e = y[1]
                while e[0] == 'par': e = e[1]
                if not c: s.err('case no constante')
                if e[0] == 'id' and c[0] == t2: s.usadas.add(e[1]); r.append(rn(e[1]))
                else:
                    r.append(str(envuelve(c[1], t2)))
                    if e[0] == 'id' or e[0] == 'num' and e[3][0] == "'": coment.append(e[1] if e[0] == 'id' else e[3].replace('*/', '* /'))
            if '_' in r: r = ['_']
            return ' | '.join(dict.fromkeys(r)) + (f' /* {" ".join(coment)} */' if coment else '')
        cae = any(c and not s.acaba(c) for _, c in g[:-1])
        s.saltos.append(('switch', L, None)); defecto = any(y[0] == 'default' for a, _ in g for y in a)
        g = sorted(g, key=lambda a: any(y[0] == 'default' for y in a[0])) if not cae else g
        if not cae:
            brazos = []
            for a, c in g:
                c = list(c)
                if c and c[-1] == ['break']: c = c[:-1]
                elif len(c) == 1 and c[0][0] == 'block' and c[0][1] and c[0][1][-1] == ['break']: c = [['block', c[0][1][:-1]]]
                if len(c) == 1 and c[0][0] == 'block': c = c[0][1]; z = False
                else: z = hoist
                s.ni += 1; r = s.dentro(lambda: s.bloque(c, z)); s.ni -= 1; brazos.append((patron(a), r))
            s.saltos.pop()
            s.linea((L + ': { ' if L in s.usos else '') + f'match {v} {{'); s.ni += 1
            for p, r in brazos: s.linea(p + ' => {' + ('' if r else '}')); s.out += r; s.linea('}' if r else '')
            if not defecto: s.linea('_ => {}')
            s.ni -= 1; s.linea('} }' if L in s.usos else '}')
        else:
            K = [s.etiqueta('k') for _ in g]; s.linea(L + ': {'); s.ni += 1
            for q in reversed(K): s.linea(q + ': {')
            s.linea(f'match {v} {{'); s.ni += 1
            for (a, _), q in sorted(zip(g, K), key=lambda z: any(y[0] == 'default' for y in z[0][0])): s.linea(f'{patron(a)} => break {q},')
            if not defecto: s.linea(f'_ => break {L},')
            s.ni -= 1; s.linea('}')
            for (a, c), q in zip(g, K):
                s.linea('}'); s.linea('// ' + patron(a)); s.bloque(c, hoist)
            s.saltos.pop(); s.ni -= 1; s.linea('}')
        if hoist: s.ni -= 1; s.linea('}')
        s.amb.pop()
    def datos(s, f):
        r = []; s.fn, s.amb, s.estaticas, s.estatico, s.llamadas = f, [{}], set(), True, getattr(s, 'llamadas', set())
        for n, (t, i, est) in s.m.datos.get(f, {}).items(): r.append(f'{"" if est and f.endswith(".cpp") and n not in VISIBLES else "pub "}static mut {rn(n)}: {ty(t)} = {s.ini(t, i)};')
        s.estatico = False; return r
