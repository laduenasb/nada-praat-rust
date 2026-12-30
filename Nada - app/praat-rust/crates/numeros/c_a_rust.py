# SPDX-License-Identifier: GPL-3.0-or-later
"""Traduce a Rust el C que salió de f2c (LAPACK, BLAS) y el de NUMfft_core.h, función por función.
Aplica la misma regla que clang con -ffp-contract=on: dentro de una expresión, a*b±c es una sola operación (fma)."""
import re
TIPOS = {'integer': 'i64', 'int': 'i64', 'long': 'i64', 'double': 'f64', 'float': 'f32', 'bool': 'bool', 'char': 'u8',
         'FFT_DATA_TYPE': 'f64', 'void': '()'}
CALIF = {'static', 'const', 'constexpr', 'unsigned', 'inline', 'register'}
RESERV = {'in', 'ref', 'type', 'loop', 'move', 'match', 'mod', 'fn', 'use', 'as', 'box', 'final', 'where', 'impl', 'self', 'dyn', 'let', 'mut', 'pub', 'fma'}
TOK = re.compile(r"\s*(?:(\d+\.\d*(?:[eE][-+]?\d+)?[fL]?|\.\d+(?:[eE][-+]?\d+)?[fL]?|\d+[eE][-+]?\d+[fL]?|\d+(?:_integer|[uUlL]+)?)|([A-Za-z_]\w*)|(\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])*')|(<<=|>>=|\+\+|--|<<|>>|<=|>=|==|!=|&&|\|\||[-+*/%&|^]=|[-+*/%&|^!~<>=?:;,(){}\[\].]))")
def tokens(t):
    r = []; i = 0; t = t.rstrip()
    while i < len(t):
        m = TOK.match(t, i)
        assert m, t[i:i + 60]
        k = 'num' if m[1] else 'id' if m[2] else 'txt' if m[3] else 'op'
        r.append((k, m[0].strip())); i = m.end()
    return r

class Func:
    def __init__(f, texto, firmas):
        f.firmas = firmas
        macros = {}; lineas = []
        for l in texto.split('\n'):
            m = re.match(r'\s*#\s*define\s+(\w+)\s+(.*)', l)
            if m: macros[m[1]] = m[2]; continue
            if re.match(r'\s*#', l): continue
            for k, v in macros.items(): l = re.sub(r'\b%s\b' % k, v.replace('\\', '\\\\'), l)
            lineas.append(l)
        t = '\n'.join(lineas).replace('std::', '').replace('std ::', '')
        t = re.sub(r'const_cast\s*<[^>]*>', '', t)
        f.t = tokens(t); f.i = 0; f.vars = {}; f.ini = {}; f.n = 0
    def ve(f, k=0): return f.t[f.i + k][1] if f.i + k < len(f.t) else ''
    def come(f, x=None):
        a = f.t[f.i][1]
        assert x is None or a == x, (f.nombre, x, [z[1] for z in f.t[f.i - 8:f.i + 8]])
        f.i += 1; return a
    def si(f, x):
        if f.ve() == x: f.i += 1; return True
        return False
    def nom(f, x): return x + '_r' if x in RESERV else x
    # ---- declaraciones
    def es_tipo(f, k=0): return f.ve(k) in TIPOS or f.ve(k) in CALIF
    def tipo(f):
        b = None; const = False
        while f.es_tipo():
            x = f.come()
            const |= x in ('const', 'constexpr')
            if x in TIPOS and not (b and x == 'int'): b = TIPOS[x]
            if x == 'unsigned' and f.ve() not in TIPOS: b = 'i64'
        return b
    def firma(f):
        f.ret = f.tipo(); f.nombre = f.come(); f.come('('); f.params = []
        while not f.si(')'):
            b = f.tipo(); e = 0
            while f.si('*'): e += 1
            n = f.nom(f.come())
            while f.si('['):
                e += 1
                while not f.si(']'): f.come()
            f.params.append((n, '*mut ' * e + b)); f.si(',')
        return f
    def declara(f):
        """Declaración: devuelve las asignaciones de sus valores iniciales."""
        estat = f.ve() == 'static'
        b = f.tipo(); r = []
        while True:
            e = 0
            while f.si('*'): e += 1
            n = f.nom(f.come()); t = '*mut ' * e + b; dims = 1; arr = False
            while f.si('['):
                arr = True; dims *= int(re.match(r'\d+', f.come())[0]); f.come(']')
            tt = ('arr', t, dims) if arr else t
            assert f.vars.get(n, tt) == tt, (f.nombre, n, tt, f.vars[n])
            f.vars[n] = tt
            if f.si('='):
                if arr:
                    v = []; d = 1
                    if f.t[f.i][0] == 'txt': f.come(); d = 0   # texto vacío
                    else: f.come('{')
                    while d:
                        if f.si('{'): d += 1
                        elif f.si('}'): d -= 1
                        elif not f.si(','): v.append(f.coac(f.expr(f.cond()), t))
                    f.ini[n] = v + [{'f64': '0.0', 'i64': '0', 'u8': '0', 'bool': 'false'}[t]] * (dims - len(v))
                else: r.append(('expr', ('as', '=', ('id', n), f.cond())))
            if not f.si(','): break
        f.come(';'); return r
    # ---- expresiones
    PREC = [['||'], ['&&'], ['|'], ['^'], ['&'], ['==', '!='], ['<', '>', '<=', '>='], ['<<', '>>'], ['+', '-'], ['*', '/', '%']]
    def coma(f):
        e = [f.asigna()]
        while f.si(','): e.append(f.asigna())
        return e[0] if len(e) == 1 else ('coma', e)
    def asigna(f):
        a = f.cond()
        if f.ve() in ('=', '+=', '-=', '*=', '/=', '%=', '<<=', '>>='): o = f.come(); return ('as', o, a, f.asigna())
        return a
    def cond(f):
        a = f.bina(0)
        if f.si('?'): b = f.coma(); f.come(':'); return ('cond', a, b, f.cond())
        return a
    def bina(f, p):
        if p == len(f.PREC): return f.una()
        a = f.bina(p + 1)
        while f.ve() in f.PREC[p] and f.t[f.i][0] == 'op': o = f.come(); a = ('bin', o, a, f.bina(p + 1))
        return a
    def una(f):
        x = f.ve()
        if f.t[f.i][0] == 'op' and x in ('-', '!', '&', '*', '++', '--', '+'):
            f.come(); a = f.una(); return a if x == '+' else ('un', x, a)
        if x == '(' and f.es_tipo(1):
            f.come(); b = f.tipo(); e = 0
            while f.si('*'): e += 1
            f.come(')'); return ('cast', '*mut ' * e + b, f.una())
        return f.post()
    def post(f):
        k, x = f.t[f.i]; f.i += 1
        if x == '(': a = f.coma(); f.come(')')
        elif k == 'num': a = ('num', x)
        elif k == 'txt': a = ('txt', x)
        else: a = ('id', f.nom(x))
        while True:
            if f.si('['): i = f.coma(); f.come(']'); a = ('idx', a, i)
            elif f.ve() == '(' and a[0] == 'id':
                f.come(); v = []
                while not f.si(')'): v.append(f.asigna()); f.si(',')
                a = ('call', a[1], v)
            elif f.ve() in ('++', '--') and f.t[f.i][0] == 'op': a = ('post', f.come(), a)
            else: return a
    # ---- de expresión a Rust: (código, tipo)
    def tdev(f, n):
        for p, t in f.params:
            if p == n: return t
        assert n in f.vars, (f.nombre, n); return f.vars[n]
    def coac(f, e, a):
        c, t = e
        if t == a or a == '()': return c
        if a == 'bool': return f'(!({c}).is_null())' if t.startswith('*') else f'(({c}) != {"0.0" if t[0] == "f" else "0"})'
        if t == 'bool' and a[0] == 'f': return f'(({c}) as i64 as {a})'
        if t == 'lit':
            if a[0] == 'f': return c + '.0'
            if a[0] == '*': return 'std::ptr::null_mut()'
            return c
        if a == 'lit': return c
        return f'(({c}) as {a})'
    def lugar(f, a):
        """Código de un lvalue y su tipo."""
        if a[0] == 'id': return a[1], f.tdev(a[1])
        if a[0] == 'un' and a[1] == '*': c, t = f.expr(a[2]); return f'*{c}', t[5:]
        if a[0] == 'idx': c, t = f.punt(a[1], a[2], '+'); return f'*{c}', t[5:]
        if a[0] == 'un' and a[1] in ('++', '--'): return f'*{{ {f.expr(a)[0]}; &raw mut {f.lugar(a[2])[0]} }}', f.lugar(a[2])[1]
        raise Exception((f.nombre, a))
    def punt(f, p, i, o):
        c, t = f.expr(p); d = f.coac(f.expr(i), 'i64')
        assert t.startswith('*'), (f.nombre, p, t)
        return f'{c}.offset(({"-" if o == "-" else ""}({d})) as isize)', t
    def comun(f, a, b):
        for t in ('f64', 'f32'):
            if t in (a, b): return t
        return 'lit' if a == b == 'lit' else 'i64'
    def prod(f, a):
        """¿Es un producto de reales? Devuelve (signo, x, y)."""
        s = ''
        if a[0] == 'un' and a[1] == '-': s = '-'; a = a[2]
        if a[0] == 'bin' and a[1] == '*':
            x, y = f.expr(a[2]), f.expr(a[3])
            if f.comun(x[1], y[1]) == 'f64': return s, f.coac(x, 'f64'), f.coac(y, 'f64')
    def suma(f, o, a, b):
        """a ± b con la contracción de clang; a y b son árboles."""
        p = f.prod(a)
        if p: return f'fma({p[0]}({p[1]}), {p[2]}, {"-" if o == "-" else ""}({f.coac(f.expr(b), "f64")}))'
        p = f.prod(b)
        if p: return f'fma({"" if (o == "-") == (p[0] == "-") else "-"}({p[1]}), {p[2]}, {f.coac(f.expr(a), "f64")})'
    def expr(f, a):
        k = a[0]
        if k == 'num':
            x = a[1]
            if re.match(r'^\d+(_integer|[uUlL]+)?$', x): return re.match(r'\d+', x)[0].lstrip('0') or '0', 'lit'
            t = 'f32' if x[-1] == 'f' else 'f64'; x = x.rstrip('fL')
            if x[0] == '.': x = '0' + x
            x = re.sub(r'\.(?=$|[eE])', '.0', x)
            return f'{x}_{t}', t
        if k == 'txt':
            if a[1][0] == "'": return f'(b{a[1]} as i64)', 'i64'
            return f'(b"{a[1][1:-1]}\\0".as_ptr() as *mut u8)', '*mut u8'
        if k == 'id' and a[1] in ('true', 'false'): return a[1], 'bool'
        if k == 'id':
            t = f.tdev(a[1])
            if isinstance(t, tuple): return f'(&raw mut {a[1]} as *mut {t[1]})', '*mut ' + t[1]
            return a[1], t
        if k == 'idx': c, t = f.lugar(a); return f'({c})', t
        if k == 'cast':
            e = f.expr(a[2])
            if a[1][0] == '*': return (e[0], a[1]) if e[1] == a[1] else (f'({e[0]} as {a[1]})', a[1])
            if e[1] == 'bool' and a[1] != 'bool': return f'({e[0]} as i64 as {a[1]})', a[1]
            return f.coac(e, a[1]), a[1]
        if k == 'coma': return '{ ' + '; '.join(f.expr(x)[0] for x in a[1][:-1]) + '; ' + f.expr(a[1][-1])[0] + ' }', f.expr(a[1][-1])[1]
        if k == 'cond':
            x, y = f.expr(a[2]), f.expr(a[3])
            t = x[1] if x[1] == y[1] else f.comun(x[1], y[1])
            return f'(if {f.coac(f.expr(a[1]), "bool")} {{ {f.coac(x, t)} }} else {{ {f.coac(y, t)} }})', t
        if k == 'post':
            l, t = f.lugar(a[2]); return f'{{ let t_ = {l}; {l} {"+" if a[1] == "++" else "-"}= 1; t_ }}', t
        if k == 'as':
            c, t = f.asig(a); l = f.lugar(a[2])[0]
            return f'{{ {c}; {l} }}', t
        if k == 'un':
            o = a[1]
            if o == '&':
                b = a[2]
                if b[0] == 'idx': return f.punt(b[1], b[2], '+')
                if b[0] == 'un' and b[1] == '*': return f.expr(b[2])
                n, t = f.lugar(b)
                if isinstance(t, tuple): return f.expr(b)
                return f'&raw mut {n}', '*mut ' + t
            if o == '*': c, t = f.lugar(a); return f'({c})', t
            if o in ('++', '--'):
                l, t = f.lugar(a[2])
                if t[0] == '*': return f'{{ {l} = {l}.offset({"" if o == "++" else "-"}1); {l} }}', t
                return f'{{ {l} {"+" if o == "++" else "-"}= 1; {l} }}', t
            if o == '!': return f'!({f.coac(f.expr(a[2]), "bool")})', 'bool'
            c, t = f.expr(a[2])
            if t == 'bool': c, t = f'({c} as i64)', 'i64'
            return (f'-{c}' if t == 'lit' else f'(-({c}))'), t
        if k == 'bin':
            o = a[1]
            if o in ('&&', '||'): return f'({f.coac(f.expr(a[2]), "bool")} {o} {f.coac(f.expr(a[3]), "bool")})', 'bool'
            x, y = f.expr(a[2]), f.expr(a[3])
            if x[1][0] == '*' and o in '+-': return f.punt(a[2], a[3], o)
            if y[1][0] == '*' and o == '+': return f.punt(a[3], a[2], o)
            if x[1] == y[1] == 'bool' and o in ('==', '!='): return f'({x[0]} {o} {y[0]})', 'bool'
            t = f.comun(x[1], y[1])
            if o in '+-' and t == 'f64':
                s = f.suma(o, a[2], a[3])
                if s: return s, t
            r = 'bool' if o in ('==', '!=', '<', '>', '<=', '>=') else t
            if t == 'lit' and o in ('/', '%', '<<', '>>', '-'): t = r = 'i64' if r != 'bool' else r; x = (x[0] + '_i64', 'i64')
            return f'({f.coac(x, t)} {o} {f.coac(y, t)})', r
        if k == 'call': return f.llama(a)
        raise Exception(a)
    def llama(f, a):
        n, v = a[1], a[2]
        if n in ('abs', 'fabs', 'sqrt', 'max', 'min', 'log', 'cos', 'sin', 'exp', 'pow', 'floor'):
            e = [f.expr(x) for x in v]
            t = e[0][1]
            for x in e[1:]: t = f.comun(t, x[1])
            if n not in ('abs', 'max', 'min') and t != 'f32': t = 'f64'
            if n in ('max', 'min'): return f'{n}_{"r" if t[0] == "f" else "i"}({", ".join(f.coac(x, t) for x in e)})', t
            if n in ('abs', 'fabs'): return f'({f.coac(e[0], t)}).abs()', t
            if n == 'sqrt': return f'({f.coac(e[0], t)}).sqrt()', t
            return f'{n}({", ".join(f.coac(x, t) for x in e)})', t
        assert n in f.firmas, (f.nombre, n)
        ps, r = f.firmas[n]
        return f'{n}({", ".join(f.coac(f.expr(x), p) for x, p in zip(v, ps))})', r
    def efecto(f, a):
        if not isinstance(a, (tuple, list)): return False
        return len(a) > 0 and (a[0] in ('as', 'post') or a[0] == 'un' and a[1] in ('++', '--')) or any(f.efecto(x) for x in a)
    def asig(f, a):
        """Asignación como sentencia (sin su valor)."""
        _, o, l, r = a
        n, t = f.lugar(l)
        if o == '=':
            if isinstance(t, tuple): raise Exception(n)
            return f'{n} = {f.coac(f.expr(r), t)}', t
        if t[0] == '*': return f'{n} = {f.punt(l, r, o[0])[0]}', t
        if f.efecto(l):
            # El lvalue cambia algo: se evalúa una sola vez y después de la derecha, como en C++17.
            p = f.prod(r) if t == 'f64' and o in ('+=', '-=') else None
            if p: return f'{{ let (x_, y_) = ({p[1]}, {p[2]}); let p_ = &raw mut {n}; *p_ = fma({"-" if (p[0] == "-") != (o == "-=") else ""}x_, y_, *p_) }}', t
            return f'{{ let v_ = {f.coac(f.expr(r), t)}; let p_ = &raw mut {n}; *p_ {o} v_ }}', t
        if t == 'f64' and o in ('+=', '-='):
            p = f.prod(r)
            if p: return f'{n} = {f.suma(o[0], l, r)}', t
        e = f.expr(r)
        if t == 'i64' and e[1][0] == 'f': return f'{n} = (({n} as {e[1]}) {o[0]} {e[0]}) as i64', t
        return f'{n} {o} {f.coac(e, t)}', t
    def sent_expr(f, a):
        if a[0] == 'coma': return '; '.join(f.sent_expr(x) for x in a[1])
        if a[0] == 'as': return f.asig(a)[0]
        if a[0] in ('post', 'un') and a[1] in ('++', '--'):
            l, t = f.lugar(a[2]); s = '+' if a[1] == '++' else '-'
            return f'{l} = {l}.offset({s if s == "-" else ""}1)' if t[0] == '*' else f'{l} {s}= 1'
        return f.expr(a)[0]
    # ---- sentencias
    def sent(f):
        x = f.ve()
        if x == '{':
            f.come(); r = []
            while not f.si('}'): r += f.sent()
            return r
        if x == ';': f.come(); return []
        if f.t[f.i][0] == 'id' and f.ve(1) == ':' and x != 'default': f.i += 2; return [('etiq', x)]
        if f.es_tipo(): return f.declara()
        if x == 'if':
            f.come(); f.come('('); c = f.coma(); f.come(')'); a = f.sent(); b = f.sent() if f.si('else') else []
            return [('if', c, a, b)]
        if x == 'while': f.come(); f.come('('); c = f.coma(); f.come(')'); return [('for', c, None, f.sent())]
        if x == 'for':
            f.come(); f.come('(')
            if f.es_tipo(): ini = f.declara()
            else:
                ini = [] if f.ve() == ';' else [('expr', f.coma())]; f.come(';')
            c = None if f.ve() == ';' else f.coma()
            f.come(';'); p = None if f.ve() == ')' else f.coma(); f.come(')')
            return ini + [('for', c, p, f.sent())]
        if x == 'switch':
            f.come(); f.come('('); c = f.coma(); f.come(')'); f.come('{'); r = []
            while not f.si('}'):
                f.come('case'); v = f.come(); f.come(':'); f.come('goto'); r.append((v, f.come())); f.come(';')
            return [('switch', c, r)]
        if x == 'goto': f.come(); e = f.come(); f.come(';'); return [('goto', e)]
        if x == 'return': f.come(); e = None if f.ve() == ';' else f.coma(); f.come(';'); return [('ret', e)]
        if x in ('break', 'continue'): f.come(); f.come(';'); return [(x,)]
        e = f.coma(); f.come(';'); return [('expr', e)]
    def salta(f, s, dentro=False):
        """¿Hay que deshacer la sentencia en bloques, por sus saltos o etiquetas?"""
        k = s[0]
        if k in ('goto', 'etiq', 'switch'): return True
        if k in ('break', 'continue'): return not dentro
        if k == 'if': return any(f.salta(x, dentro) for x in s[2] + s[3])
        if k == 'for': return any(f.salta(x, True) for x in s[3])
        return False
    def esc(f, s, lz=None):
        """Sentencia sin saltos, con la estructura de Rust. lz: bucle que la contiene."""
        k = s[0]
        if k == 'expr': return [f.sent_expr(s[1]) + ';']
        if k == 'ret': return ['return ' + (f.coac(f.expr(s[1]), f.ret) if s[1] and f.ret != '()' else '') + ';']
        if k == 'if':
            r = [f'if {f.coac(f.expr(s[1]), "bool")} {{'] + f.escs(s[2], lz)
            if s[3]: r += ['} else {'] + f.escs(s[3], lz)
            return r + ['}']
        if k == 'break': return [f'break {lz};']
        if k == 'continue': return [f"break {lz}c;"]
        if k == 'for':
            f.n += 1; l = f"'l{f.n}"
            cuerpo = f.escs(s[3], l)
            if any(f"{l}c;" in x for x in cuerpo): cuerpo = [f'{l}c: {{'] + cuerpo + ['}']
            ll = l + ': ' if any(f'break {l};' in x for x in cuerpo) else ''
            c = f.coac(f.expr(s[1]), 'bool') if s[1] else 'true'
            return [f'{ll}while {c} {{'] + cuerpo + ([f.sent_expr(s[2]) + ';'] if s[2] else []) + ['}']
        raise Exception(s)
    def escs(f, ss, lz=None): return [x for s in ss for x in f.esc(s, lz)]
    # ---- con saltos: máquina de estados
    def bloque(f): f.bl.append([]); return len(f.bl) - 1
    def pon(f, *l): f.bl[f.act] += l
    def ir(f, b): f.pon(f'pc = {b}; continue;')
    def etiq(f, e):
        if e not in f.et: f.et[e] = f.bloque()
        return f.et[e]
    def cfg(f, ss, br=None, co=None):
        for s in ss:
            k = s[0]
            if not f.salta(s): f.pon(*f.esc(s)); continue
            if k == 'goto': f.ir(f.etiq(s[1])); f.act = f.bloque()
            elif k == 'break': f.ir(br); f.act = f.bloque()
            elif k == 'continue': f.ir(co); f.act = f.bloque()
            elif k == 'etiq': b = f.etiq(s[1]); f.ir(b); f.act = b
            elif k == 'switch':
                c = f.coac(f.expr(s[1]), 'i64')
                f.pon(f'match {c} {{', *(f'{v} => {{ pc = {f.etiq(e)}; continue; }}' for v, e in s[2]), '_ => {}', '}')
            elif k == 'if':
                a, b, z = f.bloque(), f.bloque(), f.bloque()
                f.pon(f'pc = if {f.coac(f.expr(s[1]), "bool")} {{ {a} }} else {{ {b} }}; continue;')
                f.act = a; f.cfg(s[2], br, co); f.ir(z)
                f.act = b; f.cfg(s[3], br, co); f.ir(z)
                f.act = z
            elif k == 'for':
                c, u, p, z = f.bloque(), f.bloque(), f.bloque(), f.bloque()
                f.ir(c); f.act = c
                f.pon(f'pc = if {f.coac(f.expr(s[1]), "bool") if s[1] else "true"} {{ {u} }} else {{ {z} }}; continue;')
                f.act = u; f.cfg(s[3], z, p); f.ir(p)
                f.act = p
                if s[2]: f.pon(f.sent_expr(s[2]) + ';')
                f.ir(c); f.act = z
    def rust(f):
        cuerpo = f.sent()
        CERO = {'i64': '0', 'f64': '0.0', 'f32': '0.0', 'bool': 'false', 'u8': '0'}
        cero = lambda t: 'std::ptr::null_mut()' if t[0] == '*' else CERO[t]
        r = [f'pub unsafe fn {f.nombre}({", ".join(f"mut {n}: {t}" for n, t in f.params)})' + ('' if f.ret == '()' else f' -> {f.ret}') + ' {']
        if any(f.salta(s) for s in cuerpo):
            f.bl = []; f.et = {}; f.act = f.bloque(); f.cfg(cuerpo); f.pon(f'return {"" if f.ret == "()" else cero(f.ret)};')
            c = ['let mut pc = 0;', 'loop {', 'match pc {']
            for i, b in enumerate(f.bl): c += [f'{i if i < len(f.bl) - 1 else "_"} => {{'] + b + ['}']
            c += ['}', '}']
        else: c = f.escs(cuerpo) + ([] if f.ret == '()' else [cero(f.ret)])
        for n, t in f.vars.items():
            if isinstance(t, tuple): v = '[' + ', '.join(f.ini[n]) + ']' if n in f.ini else f'[{cero(t[1])}; {t[2]}]'; r.append(f'let mut {n}: [{t[1]}; {t[2]}] = {v};')
            else: r.append(f'let mut {n}: {t} = {cero(t)};')
        return sangra(r + c + ['}'])
def sangra(l):
    s = []; d = 0
    for x in l:
        if x.startswith('}'): d -= 1
        s.append('\t' * d + x)
        if x.endswith('{'): d += 1
    return '\n'.join(s)
def sin_comentarios(t): return re.sub(r'//.*', '', re.sub(r'/\*.*?\*/', '', t, flags=re.S))
def funciones(t):
    r = {}
    for m in re.finditer(r'^[ \t]*(?:static |inline )*(?:int|double|bool|integer|void)\s+(\w+)\s*\(([^;{}]*)\)\s*\{', t, flags=re.M):
        i = m.end(); d = 1
        while d: d += {'{': 1, '}': -1}.get(t[i], 0); i += 1
        r[m[1]] = t[m.start():i]
    return r
def traduce(textos, orden, a_mano):
    """textos: nombre → C; a_mano: nombre → (tipos de los parámetros, tipo que devuelve)."""
    firmas = dict(a_mano); fs = {}
    for n in orden:
        fs[n] = Func(textos[n], firmas).firma(); firmas[n] = ([t for _, t in fs[n].params], fs[n].ret)
    return '\n'.join(fs[n].rust() for n in orden)
