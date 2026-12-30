# SPDX-License-Identifier: GPL-3.0-or-later
"""Pasa a Rust los cuerpos de las órdenes de praat_*.cpp: python generar/ordenes.py [-v regex]
Escribe src/ordenes_generadas.rs y src/dibujos_generados.rs (GRAPHICS, con ../graficos) con las que compilan (las que llaman a funciones ya traducidas) y generar/faltan.tsv con las demás y su motivo.
Las órdenes escritas a mano (src/a_mano/, src/dibujo.rs…) mandan sobre estas."""
import re, shlex, shutil, sys, subprocess, collections, os
import registro as reg
import cpp
from cpp import X, a_tipo, entero, real, Traductor, CLASES, FIRMAS
aqui = cpp.aqui
CUERPO = {}
_orden = reg.orden
def deduce(ts):
    """«autoDaata result = f (…)»: la clase es la que devuelve f."""
    for i, x in enumerate(ts):
        if x.s == 'autoDaata' and i + 3 < len(ts) and ts[i + 2].s == '=' and re.fullmatch(r'\w+', FIRMAS.get(ts[i + 3].s, {}).get('ret', '-')): x.s = 'auto' + FIRMAS[ts[i + 3].s]['ret']
    return ts
def orden(tipo, ts, i, fin):
    _orden(tipo, ts, i, fin)
    a, j = reg.argumentos(ts, i + 1)
    if tipo == 'FORM':
        while ts[j].s not in ('DO', 'DO_ALTERNATIVE'): j += 1
        j = reg.argumentos(ts, j + 1)[1] if ts[j].s == 'DO_ALTERNATIVE' else j + 1
    elif ts[j].s == '{': j += 1
    CUERPO[a[0][0].s] = deduce(ts[j:fin])   # termina en la } de la función
reg.orden = orden
TIPO = {**{t: ('r', 'f64') for t in 'REAL REAL_OR_UNDEFINED NONNEGATIVE POSITIVE'.split()}, **{t: ('i', 'i64') for t in 'INTEGER NATURAL0 NATURAL1 CHANNEL CHOICE OPTIONMENU LIST'.split()},
    **{t: ('s', 'str') for t in 'WORD SENTENCE TEXT FORMULA INFILE OUTFILE FOLDER CHOICESTR OPTIONMENUSTR LISTSTR CHOICE_ENUMSTR OPTIONMENU_ENUMSTR'.split()}, 'BOOLEAN': ('b', 'bool'),
    'REALVECTOR': ('v', 'V:f64'), 'POSITIVEVECTOR': ('v', 'V:f64'), 'INTEGERVECTOR': ('iv', 'V:i64'), 'NATURAL0VECTOR': ('iv', 'V:i64'), 'NATURAL1VECTOR': ('iv', 'V:i64'), 'REALMATRIX': ('m', 'M:f64'), 'STRINGARRAY': ('t', 'V:String')}
class OT(Traductor):
    def llamada(f, n):
        if n in ('Matrix_formula', 'praat_new', 'Matrix_formula_part'):
            f.R = True; a = f.args()
            if n == 'Matrix_formula' and a[0].c not in ('me', 'thee', 'you'): return X(f'con_formula(c, &mut {a[0].c}, {a[1].c})?', '()')
            if n == 'praat_new' and (a[0].t or '').startswith('o:'): return X(f'c.nuevo({a[0].c}, {f.nombre_(a[1:])})?', '()')
            raise cpp.Falla(n)
        if n == 'Melder_information': return X(f'c.informa({f.nombre_(f.args())})', '()')
        return super().llamada(n)
    def nombre_(f, a):
        m = f.mensaje(a); return ('&' if m.t == 'String' else '') + m.c if m.t in ('String', 'str') else '&' + m.c
MUT, REB, CAJA = set(), set(), set()   # arreglos según el error del compilador
NOMB = ['me', 'you', 'him', 'she']
def hazlo(n, o, *, grafico=False):
    ts = [t for t in CUERPO[n]]
    env = {'interpreter': 'interprete'}; cab = []
    usa = {t.s for t in ts if t.k == 'id'}
    for c in o['campos']:
        if c[0] in ('O', 'OX'): continue
        v = c[1].split()
        for k, x in enumerate(v):
            if not re.fullmatch(r'\w+', x): raise cpp.Falla(f'campo {c[1]}')
            if len(v) > 1: g = ('i', 'i64') if k == 0 else ('s', 'str')
            elif c[0].endswith('_ENUM'): g = ('E', 'E:' + c[4])
            elif c[0] in TIPO: g = TIPO[c[0]]
            else: raise cpp.Falla(f'campo {c[0]}')
            env[x] = g[1]
            if g[1][:2] in ('V:', 'M:'): env['&' + x] = True
            if x in usa: cab.append(f'let mut {cpp.nom(x)} = ' + (f'{c[4]}(a.i("{x}") as i32);' if g[0] == 'E' else f'a.{g[0]}("{x}");'))
    if o['tipo'] in ('FORM_READ', 'FORM_SAVE'): env['file'] = 'str'; cab.append('let file = a.s("file");')
    f = OT(ts, env, n); f.ret = '()'; r = []; cola = []; pre = []
    mod = o['modelo'].split(' ')[0]
    def objeto(k, v, ob, mut, exacto=True):
        env_ = f.env; env_[v] = 'o:' + k; env_['&' + v] = True
        return f'let {v} = &{"mut " if mut else ""}*{"cambia" if mut else "ver"}::<{k}>({ob});'
    while f.ve() != '}' or f.i < len(ts) - 1:
        s = f.ve()
        if f.i >= len(ts): break
        if s in ('END_WITH_NEW_DATA', 'END_NO_NEW_DATA'): f.come(); f.si(';'); f.si('}'); continue
        if not (reg.es_modelo(s) or s in ('READ_ONE', 'CREATE_ONE', 'CREATE_MULTIPLE')) and not s.endswith('_END'): r.append(f.inst()); continue
        f.come(); ks = []
        if not s.endswith('_END') and f.ve() == '(':
            q, f.i = reg.argumentos(f.ts, f.i); ks = [x[0].s for x in q]
            ks = [re.sub('^(mutable|const)(?=[A-Z])', '', k) for k in ks]
            for k in ks[:3]:
                if k not in CLASES: raise cpp.Falla(f'clase {k}')
        if s.endswith('_END'):
            a = f.args() if f.ve() == '(' else []; f.si(';')
            b = s[:-4]
            if b.startswith('QUERY') or b.startswith('INFO'):
                m = re.search(r'FOR_(\w+)$', b); m = m[1] if m else 'INFO'
                if m in ('REAL', 'INTEGER', 'BOOLEAN'):
                    e = {'REAL': 'result', 'INTEGER': 'result', 'BOOLEAN': 'result'}[m]; t = f.env.get('result')
                    x = real(X('result', t)) if m != 'INTEGER' else entero(X('result', t))
                    r.append(f'c.{ {"REAL": "real", "INTEGER": "entero", "BOOLEAN": "logico"}[m]}({x.c}, {f.nombre_(a) if a else chr(34) * 2});')
                elif m in ('STRING', 'AUTOSTRING'): r.append(f'c.informa({a_tipo(X("result", f.env.get("result")), "str").c});')
                elif m == 'REAL_VECTOR': r.append('c.vector(result);' if not f.env.get('&result') else 'c.vector(result.to_vec());')
                elif m == 'MATRIX': r.append('c.matriz(result);')
                elif m == 'STRING_ARRAY': r.append('c.textos(result);')
                elif m == 'INFO': r.append('' if any('c.informa(' in x for x in r) else 'c.informa(&info_escrita());')
                else: raise cpp.Falla(s)
            elif b.startswith('MODIFY'): r.append('')
            elif b == 'READ_ONE': r.append('c.h.nuevo(Box::new(result), Some(file), &nombre_de_archivo(file))?;')
            elif 'TO_MULTIPLE' in b or b == 'CREATE_MULTIPLE': r.append('c.devuelve(ReturnType::OBJECT_);')
            elif b.startswith(('CONVERT', 'COMBINE', 'CREATE_ONE')):
                t = f.env.get('result') or ''
                if t.startswith('o:Collection') or t == '?': raise cpp.Falla('result ' + t)
                r.append(f'c.nuevo({"*" if n in CAJA else ""}result, {f.nombre_(a) if a else chr(34) * 2})?;')
            else: raise cpp.Falla(s)
            if cola: r.append(cola.pop())
            continue
        s0 = s.replace('_WEAK', '')
        if s0 in ('CREATE_ONE', 'CREATE_MULTIPLE', 'READ_ONE', 'INFO_NONE', 'QUERY_NONE_FOR_REAL', 'QUERY_NONE_FOR_COMPLEX', 'PRAAT'): continue
        if (s0 == 'MODIFY_EACH' or s == 'CONVERT_EACH_WEAK_TO_ONE') and not grafico:
            r.append(f'c.modifica_cada::<{ks[0]}>(|c, o_| {{\n' + objeto(ks[0], 'me', 'o_', True))
            cola.append('Ok(())\n})?;')
            continue
        m = re.fullmatch(r'(MODIFY|CONVERT)_EACH(_TO_ONE|_TO_MULTIPLE)?', s0)
        if m:
            r.append(f'for o_ in c.todos::<{ks[0]}>() {{\n' + objeto(ks[0], 'me', '&o_.0', m[1] == 'MODIFY' or n in MUT)); cola.append('}'); continue
        q = s0.split('_FOR_')[0].split('_TO_')[0]; q = re.sub(r'^(MODIFY_FIRST_OF|MODIFY|CONVERT|COMBINE|QUERY|INFO|FIND)_', '', q).replace('_WITH_IOBJECT', '')
        mm = s0.startswith('MODIFY')
        def uno(k, v, mut=False, i=0):
            mut = mut or n in MUT and v == 'me'; r.append(f'let o_{v} = c.n_esimo::<{k}>({i});\n' + objeto(k, v, f'&o_{v}.0', mut))
        def lista(k, L=None):
            if L and n not in REB:
                f.env['list'] = 'o:' + L; r.append(f'let mut list = {L}::default(); for o_ in c.todos::<{k}>() {{ list.items.push(Box::new(ver::<{k}>(&o_.0).clone())); }}')
            else:
                f.env['list'] = 'V:&' + k; f.env['&list'] = True
                r.append(f'let os_ = c.todos::<{k}>(); let rs_: Vec<_> = os_.iter().map(|o| ver::<{k}>(&o.0)).collect(); let list: Vec<&{k}> = rs_.iter().map(|r| &**r).collect(); let list = &list[..];')
        q = q.replace('ONE_AND_ONE_GENERIC', 'ONE_AND_ONE')
        if q == 'ONE': uno(ks[0], 'me', mm)
        elif q == 'TWO': uno(ks[0], 'me', mm); uno(ks[0], 'you', False, 1)
        elif q in ('ONE_AND_ONE', 'ONE_AND_ONE_AND_ONE', '1_1_1_1', 'ONE_AND_ONE_AND_ONE_AND_ONE'):
            for i, k in enumerate(ks[:4]): uno(k, NOMB[i], mm and i == 0)
        elif q == 'TWO_AND_ONE': uno(ks[0], 'me', mm); uno(ks[0], 'you', False, 1); uno(ks[1], 'him')
        elif q == 'ONE_AND_TWO': uno(ks[0], 'me', mm); uno(ks[1], 'you'); uno(ks[1], 'him', False, 1)
        elif q == 'ALL': lista(ks[0])
        elif q == 'ALL_LISTED': lista(ks[0], ks[1])
        elif q == 'ONE_AND_ALL': uno(ks[0], 'me', mm); lista(ks[1])
        elif q == 'ONE_AND_ALL_LISTED': uno(ks[0], 'me', mm); lista(ks[1], ks[2])
        elif q == 'ONE_AND_ONE_AND_ALL': uno(ks[0], 'me', mm); uno(ks[1], 'you'); lista(ks[2])
        else: raise cpp.Falla(s)
    c = '\n'.join(x for x in r if x)
    c = re.sub(r'messageName\((Function_getUnitText\((?:[^()]|\([^()]*\))*\))\)', r'\1', c).replace('.asAnyTier()', '')
    # hoist: primero se toman los objetos y luego se prestan, que «me» puede ir prestado para cambiarlo
    for pat in (r'let o_\w+ = c\.n_esimo::<\w+>\(\d\);\n', r'let os_ = c\.todos::<\w+>\(\); '):
        q_ = re.findall(pat, c)
        if q_ and 'for o_ in' not in c.split(q_[0])[0]:
            i_ = min(c.index(x) for x in q_ + re.findall(r'let o_\w+ = ', c)[:1])
            for x in q_: c = c.replace(x, '')
            c = c[:i_] + ''.join(x.rstrip() + '\n' for x in q_) + c[i_:]
    c = re.sub(r'messageName\(&?((?:Function_getUnitText|kFormant_unit_getText|(?:alg::)?KlattGrid_getFormantName)\((?:[^()]|\([^()]*\))*\))\)', r'\1', c)
    c = re.sub(r'\b(k\w+?)_getText\((\w+)\)', r'\2.text()', c)
    c = re.sub(r'let result =', 'let mut result =', c)
    for n_ in re.findall(r'let (\w+) = vec!\[[^;]*\];', c): c = re.sub(rf'\b{n_}\[u\((\w+)\)\]', rf'{n_}[\1 as usize]', c)   # vectores de C, desde 0
    c = re.sub(r'(\.check(?:Index|ConstraintNumber|TableauNumber|TableauAndCandidateNumber)\([^;]*\));', r'\1?;', c)
    c = re.sub(r'if (\w+) \{ (&mut \w+) \} else \{ nullptr \}', r'if \1 { Some(\2) } else { None }', c).replace('nullptr', 'None')
    c = re.sub(r'copia\((me\.\w+)\.as_ref\(\)\.unwrap\(\)\)', r'copia(&**\1.as_ref().unwrap())', c)
    c = re.sub(r'con_formula\(c, &mut (me\.\w+), ', r'con_formula(c, &mut **\1.as_mut().unwrap(), ', c)
    c = re.sub(r'((?:Interval|Text)Tier_downto_TableOfReal\(me, )label\)', r'\1Some(label))', c)
    if 'Distributions_to_Transition(' in c:
        m_ = re.search(r'Distributions_to_Transition\((.*?)\)\?', c); v_ = m_[1].split(', ')
        for i_ in (1, 3): v_[i_] = f'Some({v_[i_]})' if v_[i_] in ('you', 'him') else 'None'
        c = c.replace(m_[0], f'Distributions_to_Transition({", ".join(v_)})?')
    cab = [re.sub(r'(?<!")\blambda\b(?!")', 'lambda_', x) for x in cab]; c = ''.join(x if k % 2 else re.sub(r'\blambda\b', 'lambda_', x) for k, x in enumerate(re.split(r'("(?:[^"\\]|\\.)*")', c)))   # hay una constante con ese nombre
    g = re.sub(r'return VACIO;', 'return Ok(());', c).replace('®', '')
    for clase in ('KlattTable', 'KlattGrid'):
        g = g.replace(f'alg::{clase}_to_Sound(', f'crate::a_mano::klattgrid::{clase}_to_Sound(')
    if 'TODO!' in g or 'TRY{' in g: raise cpp.Falla(re.search(r'TODO!.{0,120}|TRY', g)[0])
    fa = [x[8:] for x in f.avisos if x.startswith('función ')]
    if fa: raise cpp.Falla('falta ' + ', '.join(sorted(set(fa))))
    return f'pub fn o_{n}(c: &mut Ctx) -> R<()> {{\n    let a = std::mem::take(&mut c.a);\n' + Traductor.sangra(None, '\n'.join(cab) + ('\n' if cab else '') + g, 1) + '\n    Ok(())\n}'
# Órdenes de dibujo. Clases con métodos virtuales: el objeto se pasa con su clase verdadera.
TIPO['COLOUR'] = ('c', 'col')
VIRT = {'FunctionSeries': 'serie_dibujable', 'Spline': 'serie_dibujable', 'FilterBank': 'filtro_dibujable', 'BandFilterSpectrogram': 'banda_dibujable'}
def hazlo_dibujo(n):
    """Las macros GRAPHICS_ se leen como MODIFY_: mismos objetos, sin objeto nuevo."""
    for t in CUERPO[n]:
        if t.s == 'GRAPHICS_NONE': t.s = 'QUERY_NONE_FOR_REAL'
        elif t.k == 'id' and re.match(r'GRAPHICS_(NONE|EACH|ONE_AND_ONE|TWO|TWO_AND_ONE)(_END)?$', t.s): t.s = 'MODIFY' + t.s[8:]
        elif t.s == 'GRAPHICS_NONE_END': t.s = 'MODIFY_NONE_END'
    o = dict(reg.ORDENES[n]); o['modelo'] = o['modelo'].replace('GRAPHICS', 'MODIFY')
    a, b = hazlo(n, o, grafico=True).split('let a = std::mem::take(&mut c.a);\n', 1)
    b = re.sub(r'\ba\.c\((".*?")\)', r'color(a.c(\1))', b); b = re.sub(r'\binterpreter\b', 'c.p', b); b = re.sub(r'&mut c\.p\b', 'c.p', b)
    b = re.sub(r'&mut GRAPHICS\b', 'GRAPHICS', b)
    if ' BandFilterSpectrogram_' in b: b = re.sub(r'<(Bark|Mel)Spectrogram>', '<BandFilterSpectrogram>', b)   # GRAPHICS_EACH no mira la clase
    b = re.sub(r'let me = &mut \*cambia::<(\w+)>\(&(o_\w*)\.0\);', lambda m: f'let b_ = {m[2]}.0.borrow(); let me = {VIRT[m[1]]}(&**b_);' if m[1] in VIRT else m[0], b)
    b = re.sub(r'alg::(Table_extractRowsWhere(?:_e)?\()', r'\1', b); b = b.replace('(me, you, Default::default(), GRAPHICS', '(me, you, None, GRAPHICS')
    b = re.sub(r'\b(lineType), (fitMethod)\b', r'alg::kCepstrum_trendType(\1.0), alg::kCepstrum_trendFit(\2.0)', b).replace('Artword_draw(me, GRAPHICS, muscle,', 'Artword_draw(me, GRAPHICS, kArt_muscle(muscle as i32),')
    return a + 'let a = std::mem::take(&mut c.a);\n    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();\n' + b
def picture():
    """Las órdenes de praat_picture.cpp, con los métodos de Picture del mismo nombre. Devuelve {orden: función} y {orden: motivo}."""
    M = {}; b = {}; mal = {}
    for p in (cpp.crates / 'graficos/src').glob('*.rs'):
        for m in re.finditer(r'pub fn ((?:GRAPHICS)_\w+)\(&(?:mut )?self,?([^)]*)\)\s*(->[^{]*)?\{', p.read_text(encoding='utf8')):
            if 'impl ' not in m[2]: M[m[1]] = ([x.split(':', 1)[1].strip() for x in m[2].split(',') if x], m[3] or '')
    for n, o in reg.ORDENES.items():
        if not o['f'].startswith('sys/praat_picture') or not n.startswith('GRAPHICS') or o['tipo'] in ('FORM_READ', 'FORM_SAVE'): continue
        if n not in M: mal[n] = 'sin método en Picture'; continue
        ps, ret = M[n]; c = [x for x in o['campos'] if x[0] not in ('O', 'OX')]
        if len(ps) != len(c): mal[n] = f'{len(ps)} argumentos en vez de {len(c)}'; continue
        q = []
        for p, x in zip(ps, c):
            v = x[1].split()[0]
            q.append({'f64': f'a.r("{v}")', 'bool': f'a.i("{v}") != 0' if x[0] == 'CHOICE' else f'a.b("{v}")', 'i64': f'a.i("{v}")', '&str': f'a.s("{v}")', 'Colour': f'color(a.c("{v}"))', 'H': f'h(a.i("{v}"))', 'V': f'v(a.i("{v}"))', 'Font': f'letra(a.i("{v}"))'}[p])
        ll = f'dibujo(c).{n}({", ".join(q)})'; mm = {True: ' (world coordinates)', False: ' mm'}[n.endswith('oordinates')]
        k = f'let x = {ll}?; c.real(x, "{mm}");' if 'f64' in ret else f'let x = {ll}; c.informa(&x);' if 'String' in ret else ll + ('?;' if 'Res' in ret else ';')
        b[n] = f'pub fn o_{n}(c: &mut Ctx) -> R<()> {{ ' + ('let a = std::mem::take(&mut c.a); ' if q else '') + k + ' Ok(()) }'
    return b, mal
CAB_D = '''// SPDX-License-Identifier: GPL-3.0-or-later
//! Generado por generar/ordenes.py desde los praat_*.cpp de Praat (Paul Boersma, David Weenink y otros). No editar.
#![allow(unused, clippy::all)]
use crate::{contexto::{cambia, ver, Ctx}, dibujo::{color, dibujo, h, letra, v}, Tabla};
use praat_graficos::comun::*;
'''
CAB = '''// SPDX-License-Identifier: GPL-3.0-or-later
//! Generado por generar/ordenes.py desde los praat_*.cpp de Praat (Paul Boersma, David Weenink y otros). No editar.
#![allow(unused_variables, unused_mut, unused_assignments, unused_parens, unused_imports, clippy::all)]
use crate::{comun::*, contexto::*, fon::*, stat::*, dw::*, Tabla};
use crate::dw::{SVD_createFromGeneralMatrix, SVD_getConditionNumber, SVD_getEffectiveDegreesOfFreedom, SVD_getMinimumNumberOfSingularValues, SVD_getRank, SVD_getShrinkageParameter, SVD_getSumOfSingularValues, SVD_getSumOfSingularValuesAsFractionOfTotal};
use praat_interprete::interprete::ReturnType;
use praat_objetos::clases::SVD;
'''
def con_aviso(cuerpo):
    """praatM.h FIRST_STRONG_END__ y FIRST_WEAK_END__, tras soltar los préstamos."""
    if not cuerpo.startswith(('pub fn o_MODIFY', 'pub fn o_QUERY_ONE_WEAK', 'pub fn o_CONVERT_ONE_WEAK')) or 'c.modifica_cada::' in cuerpo:
        return cuerpo
    primero = re.search(r'^    let o_me = c\.n_esimo::<\w+>\(0\);\n', cuerpo, re.M)
    if not primero:
        raise ValueError(cuerpo.splitlines()[0])
    antes, dentro = cuerpo[:primero.end()], cuerpo[primero.end():]
    assert dentro.endswith('\n}')
    return antes + '    c.modifica_primero(&o_me.0, |c| {\n' + '\n'.join(
        '    ' + linea if linea else '' for linea in dentro[:-2].splitlines()
    ) + '\n    })\n}'

def escribe(b, f='ordenes_generadas', CAB=CAB):
    if f == 'ordenes_generadas':
        b = {n: con_aviso(cuerpo) for n, cuerpo in b.items()}
    (aqui / f'src/{f}.rs').write_text(CAB + 'pub fn apunta(t: &mut Tabla) {\n' + ''.join(f'    t.insert("{n}", o_{n});\n' for n in b) + '}\n' + '\n'.join(b.values()) + '\n', encoding='utf8', newline='\n')
def compila():
    # El entorno de Rust de este proyecto (en D:), salvo que ya haya otro.
    e = dict(os.environ); e.setdefault('CARGO_HOME', r'D:\Rust\cargo'); e.setdefault('RUSTUP_HOME', r'D:\Rust\rustup'); e.setdefault('CARGO_TARGET_DIR', r'D:\Rust\obra\nada-ordenes')
    e['PATH'] = os.pathsep.join([e['CARGO_HOME'] + r'\bin', e['RUSTUP_HOME'] + r'\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained', e.get('PATH', '')])
    s = subprocess.run([shutil.which('cargo', path=e['PATH']), *shlex.split(os.environ.get('CARGO_EXTRA', '')), 'build', '--release', '--offline', '--message-format', 'short'], cwd=aqui, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=e).stdout.decode('utf8', 'replace')
    return [l for l in s.split('\n') if ' error' in l or l.startswith('error')]
if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf8')
    cpp.lee_firmas(); reg.lee()   # en este orden: deduce mira las firmas
    (aqui / 'src/alg.rs').write_text('// SPDX-License-Identifier: GPL-3.0-or-later\n//! Generado por generar/ordenes.py: todo praat-algoritmos (dwsys/, dwtools/, LPC/), menos lo de fon/, que aquí está completo.\n#![allow(unused_imports, ambiguous_glob_reexports)]\n' + ''.join(f'pub use praat_algoritmos::{m}::*;\n' for m in cpp.MODS), encoding='utf8', newline='\n')
    # lo desactivado no existe
    off = set()
    for d in ('fon', 'stat', 'dw'):
        for p in (aqui / 'src' / d).glob('*.rs'): off |= set(re.findall(r'#\[cfg\(any\(\)\)\].*\npub fn (\w+)', p.read_text(encoding='utf8')))
    amano = set()
    for p in [*(aqui / 'src/a_mano').glob('*.rs'), aqui / 'src/anfitrion.rs', aqui / 'src/dibujo.rs', aqui / 'src/lectores.rs', aqui / 'src/guarda.rs']:
        x = p.read_text(encoding='utf8'); amano |= set(re.findall(r'"([A-Za-z0-9]+_[A-Za-z0-9_]+)"', x)) & set(reg.ORDENES)
    # el dibujo, con las firmas de ../graficos
    cpp.lee_firmas(True); cpp.lee_const(); cpp.lee_graficas()
    bd, mal = picture()
    for n, o in reg.ORDENES.items():
        if not o['modelo'].startswith('GRAPHICS_') or o['f'].startswith('sys/praat_picture') or n in amano or n not in CUERPO: continue
        try: bd[n] = hazlo_dibujo(n)
        except cpp.Falla as e: mal[n] = str(e).replace('\n', ' ')
        except Exception as e: mal[n] = f'interno {type(e).__name__} {e}'
    for n in amano: mal.pop(n, None); bd.pop(n, None)
    print('dibujo:', len(bd), 'escritas,', len(mal), 'no')
    cpp.lee_firmas(); cpp.lee_const()
    for n in off: FIRMAS.pop(n, None)
    b = {}
    for n, o in reg.ORDENES.items():
        m = o['modelo']
        if n not in CUERPO or m.startswith(('GRAPHICS', 'HELP', 'EDITOR', 'SAVE', 'PLAY', 'MOVIE', 'RECORD', 'PREFS', 'CREATION', 'SINGLETON', 'APPEND')) or n in amano or n in bd or n in mal: continue
        try: b[n] = hazlo(n, o)
        except cpp.Falla as e: mal[n] = str(e).replace('\n', ' ')
        except Exception as e: mal[n] = f'interno {type(e).__name__} {e}'
    print(len(b), 'escritas,', len(mal), 'no')
    if '-n' in sys.argv: escribe(b); escribe(bd, 'dibujos_generados', CAB_D); sys.exit()
    for v in range(8):
        escribe(b); escribe(bd, 'dibujos_generados', CAB_D); e = compila(); q = set(); otros = []
        LL = {f: (aqui / f'src/{f}.rs').read_text(encoding='utf8').split('\n') for f in ('ordenes_generadas', 'dibujos_generados')}
        for l in e:
            m = re.match(r'src[\\/](ordenes_generadas|dibujos_generados)\.rs:(\d+):\d+: (.*)', l)
            if not m: otros.append(l); continue
            L = LL[m[1]]; i = int(m[2]) - 1; ln = L[i].strip()
            while not L[i].startswith('pub fn '): i -= 1
            n = re.match(r'pub fn o_(\w+)', L[i])
            if n: q.add(n[1]); mal.setdefault(n[1], m[3][:200] + ' «' + ln[:200] + '»')
        print('errores', len(e), 'fuera', len(q))
        for n in q:
            m = mal[n]
            if bd.pop(n, None): continue
            b.pop(n, None)
            G = MUT if 'types differ in mutability' in m or 'as mutable' in m or 'in a `&` reference' in m else REB if 'expected `&[&' in m and ('List`' in m or 'Bag`' in m) else CAJA if 'bound `Box<' in m else None
            if G is not None and n not in G:
                G.add(n); mal.pop(n)
                try: b[n] = hazlo(n, reg.ORDENES[n])
                except Exception as e: mal[n] = str(e)
        if not q: print(*[x for x in otros if 'could not compile' not in x][:10], sep='\n'); break
    print(len(b), 'órdenes y', len(bd), 'de dibujo compilan')
    (aqui / 'generar/faltan.tsv').write_text('\n'.join(f'{n}\t{reg.ORDENES[n]["f"]}\t{m}' for n, m in mal.items()) + '\n', encoding='utf8', newline='\n')
