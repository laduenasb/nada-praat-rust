# SPDX-License-Identifier: GPL-3.0-or-later
# Genera src/kar_datos.rs y src/numrandom_datos.rs a partir de las fuentes de Praat.
# Uso: python tablas.py "ruta a praat-fuente"
import re, sys, os
F = sys.argv[1]
AQUI = os.path.dirname(os.path.abspath(__file__))
lee = lambda r: open(os.path.join(F, r), encoding='utf-8').read()
CAB = '// SPDX-License-Identifier: GPL-3.0-or-later\n// Generado por tablas.py. No editar.\n'

# --- kar/UCD_features_generated.h ---
mascaras = {}
for m in re.finditer(r'(mUCD_\w+)\s*=\s*\(([^)]*)\)', lee('melder/melder_kar.h')):
    v = 0
    for t in m[2].split('|'):
        t = t.strip()
        v |= 1 << int(t[5:]) if t.startswith('1 <<') else mascaras[t]
    mascaras[m[1]] = v
filas, descomp, trig = [], [], {}
pat = re.compile(r"\{\s*([^,{}]+?),\s*(0x[0-9A-F]+),\s*(0x[0-9A-F]+),\s*(0x[0-9A-F]+),\s*(nullptr|U\"[^\"]*\"(?:\s*U?\"[^\"]*\")*),\s*('(?:\\?.|\\')'),\s*('(?:\\?.|\\')')\s*\}")
car = lambda s: 0 if s == r"'\0'" else ord(s[1:-1].replace("\\\\", "\\").replace("\\'", "'")) if len(s) <= 4 else 1/0
texto = lee('kar/UCD_features_generated.h')
for i, m in enumerate(pat.finditer(texto)):
    f = 0
    for t in m[1].split('|'):
        t = t.strip()
        f |= int(t, 0) if t[0].isdigit() else 0 if t == 'kUCD_UNASSIGNED' else mascaras[t]
    filas.append((f,) + tuple((int(m[k], 16) - i) for k in (2, 3, 4)))
    if m[5] != 'nullptr': descomp.append((i, ''.join(re.findall(r'"([^"]*)"', m[5]))))
    if car(m[6]): trig[i] = (car(m[6]), car(m[7]))
assert len(filas) == 0x2FA1D + 1, len(filas)
unicos = sorted(set(filas))
indice = {f: i for i, f in enumerate(unicos)}
B = 128
bloques, etapa1 = {}, []
filas += [filas[-1]] * (-len(filas) % B)
etapa2 = []
for i in range(0, len(filas), B):
    b = tuple(indice[f] for f in filas[i:i + B])
    if b not in bloques:
        bloques[b] = len(bloques)
        etapa2 += b
    etapa1.append(bloques[b])
# --- kar/longchar.cpp ---
unicode = {m[1]: int(m[2], 16) for m in re.finditer(r'#define (UNICODE_\w+)\s+(0x[0-9A-Fa-f]+)', lee('kar/UnicodeData.h'))}
largo = []
patl = re.compile(r"^\{\s*('(?:\\.|[^\\])')\s*,\s*('(?:\\.|[^\\])')\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*\{\s*\"([^\"]*)\"\s*,([^}]*)\}\s*,([^,]*),([^,]*),([^,]*),([^,]*),\s*(\w+)\s*\}", re.M)
num = lambda s: str(ord(s.strip()[1])) if s.strip().startswith("'") else s.strip()
for m in patl.finditer(lee('kar/longchar.cpp')):
    a = [x.strip() for x in m[6].split(',') if x.strip()]
    assert len(a) == 10
    c = lambda s: ord(s[1:-1].replace('\\\\', '\\').replace("\\'", "'").replace('\\"', '"'))
    u = unicode[m[11]] if m[11] in unicode else int(m[11], 0)
    largo.append((c(m[1]), c(m[2]), m[3], m[4], m[5], a, [num(m[k]) for k in (7, 8, 9, 10)], u))
n = len(re.findall(r"^\{\s*'", lee('kar/longchar.cpp'), re.M)) - 1
assert len(largo) == n, (len(largo), n)
lista = lambda t, v, n=24: 'pub static %s: [%s; %d] = [\n%s];\n' % (t[0], t[1], len(v), ''.join('    ' + ' '.join('%s,' % x for x in v[i:i + n]) + '\n' for i in range(0, len(v), n)))
with open(os.path.join(AQUI, 'src/kar_datos.rs'), 'w', encoding='utf-8', newline='\n') as s:
    s.write(CAB + '// Fuentes: kar/UCD_features_generated.h, kar/UnicodeData.h, kar/longchar.cpp (Paul Boersma, David Weenink)\n')
    s.write('/// (features, mayúscula − kar, minúscula − kar, título − kar)\n')
    s.write(lista(('PROPIEDADES', '(u32, i32, i32, i32)'), ['(%d, %d, %d, %d)' % f for f in unicos], 6))
    s.write(lista(('ETAPA1', 'u16'), etapa1)); s.write(lista(('ETAPA2', 'u16'), etapa2))
    s.write('/// `decomposed`\n')
    s.write('pub static DESCOMPOSICION: [(u32, &str); %d] = [\n' % len(descomp))
    for i in range(0, len(descomp), 6):
        s.write('    ' + ' '.join('(0x%X, "%s"),' % (k, re.sub(r'\\u([0-9A-Fa-f]{4})|\\U([0-9A-Fa-f]{8})', lambda m: '\\u{%s}' % (m[1] or m[2]).lstrip('0'), d)) for k, d in descomp[i:i + 6]) + '\n')
    s.write('];\n/// first, second, alphabet, isDiacritic, nombre y anchuras PostScript, códigos xwin, win, mac y ps, unicode\n')
    s.write('#[allow(clippy::type_complexity)]\npub static LONGCHAR: [(u8, u8, u8, bool, &str, [i16; 10], [u16; 4], u32); %d] = [\n' % len(largo))
    for l in largo:
        s.write('    (%d, %d, %s, %s, "%s", [%s], [%s], 0x%04X),\n' % (l[0], l[1], l[2], 'true' if l[3] != '0' else 'false', l[4], ', '.join(l[5]), ', '.join(l[6]), l[7]))
    s.write('];\n')
print(len(unicos), 'propiedades;', len(bloques), 'bloques;', len(descomp), 'descomposiciones;', len(largo), 'longchar;', len(trig), 'trígrafos en la tabla UCD')
# --- melder/NUMrandom.cpp ---
claves = re.findall(r'case\s+(\d+): keys \[2\] = UINT64_C \(\s*(\d+)\); keys \[3\] = UINT64_C \(\s*(\d+)\)', lee('melder/NUMrandom.cpp'))
assert [int(c[0]) for c in claves] == list(range(403))
with open(os.path.join(AQUI, 'src/numrandom_datos.rs'), 'w', encoding='utf-8', newline='\n') as s:
    s.write(CAB + '// Fuente: melder/NUMrandom.cpp (Paul Boersma): claves 2 y 3 de cada canal.\n')
    s.write(lista(('CLAVES', '(u64, u64)'), ['(%s, %s)' % c[1:] for c in claves], 4))
# --- external/gsl ---
sale = []
quita = lambda t: re.sub(r'//.*', '', re.sub(r'/\*.*?\*/', '', t, flags=re.S))
for f, nombres in (('gamma', 'gstar_a gstar_b lanczos_7_c gamma_5_10'), ('erfc', 'erfc_xlt1 erfc_x15 erfc_x510'),
        ('bessel_I0', 'bi0 ai0 ai02'), ('bessel_I1', 'bi1 ai1 ai12'), ('bessel_K0', 'bk0 ak0 ak02'), ('bessel_K1', 'bk1 ak1 ak12'),
        ('log', 'lopx lopxmx'), ('trig', 'sinc sin cos'), ('psi', 'psi_table psi_1_table'), ('zeta', 'hzeta_c')):
    t = quita(lee('external/gsl/gsl_specfunc__%s.c' % f))
    for n in nombres.split():
        m = re.search(r'static\s+(?:const\s+)?double\s+%s(?:_data)?\s*\[[^\]]*\]\s*=\s*\{([^}]*)\}' % n, t)
        v = [x.strip() for x in m[1].split(',') if x.strip()]
        v = [str(eval(x)) if re.search(r'\d\s*[*/]\s*\d', x) else re.sub(r'(?<!\d)\.', '0.', re.sub(r'\.(?=$|e)', '.0', x)) for x in v]
        cs = re.search(r'%s_cs\s*=\s*\{\s*%s_data\s*,\s*(\d+)\s*,\s*-1\s*,\s*1\s*,' % (n, n), t)
        assert not cs or int(cs[1]) == len(v) - 1, (f, n)
        sale.append((n, v))
t = quita(lee('external/gsl/gsl_specfunc__gamma.c'))
t = t[t.index('fact_table['):t.index('doub_fact_table[')]
sale.append(('fact_table', [x for x in re.findall(r'\{\s*\d+,\s*([\d.e+]+),', t)]))
assert len(sale[-1][1]) == 171
with open(os.path.join(AQUI, 'src/gsl/datos.rs'), 'w', encoding='utf-8', newline='\n') as s:
    s.write(CAB + '// Fuente: external/gsl/gsl_specfunc__*.c (G. Jungman, B. Gough y otros, GNU Scientific Library).\nuse super::{M_EULER, M_PI};\n')
    for n, v in sale: s.write(lista((n + '_' * (n in ('sin', 'cos')), 'f64'), v, 4))
print(len(sale), 'tablas de GSL')
