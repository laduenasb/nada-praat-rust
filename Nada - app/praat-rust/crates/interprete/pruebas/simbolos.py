# SPDX-License-Identifier: GPL-3.0-or-later
# Genera src/simbolos.rs a partir de la lista de símbolos y la tabla de nombres de sys/Formula.cpp.
import re, os, sys
aqui = os.path.dirname(os.path.abspath(__file__))
fuente = os.path.join(aqui, '..', '..', '..', '..', '..', 'Laboratorio', 'praat-fuente', 'sys', 'Formula.cpp')
t = open(fuente, encoding='utf8').read()
def limpio(x):
    x = re.sub(r'/\*.*?\*/', '', x, flags=re.S)
    return re.sub(r'//[^\n]*', '', x)
a = t.index('enum { NO_SYMBOL_'); b = t.index('};', a)
cuerpo = limpio(t[a + 6:b]); sim = []; defs = []
for l in cuerpo.split('\n'):
    m = re.match(r'\s*#define\s+(\w+)\s+(\w+)\s*$', l)
    if m: defs.append(m.groups()); continue
    if '#define' in l or re.match(r'\s*symbol,', l): continue
    for m in re.finditer(r'DECLARE_WITH_TENSORS\s*\((\w+)\)|(\w+)', l):
        if m[1]: sim += [m[1], m[1] + 'VEC_', m[1] + 'MAT_']
        else: sim.append(m[2])
a = t.index('static const conststring32 Formula_instructionNames'); b = t.index('};', a)
c = limpio(t[a:b]); c = c[c.index('{') + 1:]; c = re.sub(r'#define[^\n]*\\\n[^\n]*\n', '\n', c)
nom = []
for m in re.finditer(r'NAME_WITH_TENSORS\s*\((\w+)\)|U"([^"]*)"', c):
    if m[1]: nom += [m[1], m[1] + '#', m[1] + '##']
    else: nom.append(m[2])
assert len(sim) == len(nom), (len(sim), len(nom))
ind = {s: i for i, s in enumerate(sim)}; d = dict(defs)
def val(x):
    while x in d: x = d[x]
    return x
r = ['// SPDX-License-Identifier: GPL-3.0-or-later', '//! sys/Formula.cpp (Paul Boersma): símbolos y Formula_instructionNames. Generado por pruebas/simbolos.py.', '#![allow(dead_code)]']
r += [f'pub const {s}: i64 = {i};' for i, s in enumerate(sim)]
r += [f'pub const {k}: i64 = {val(v)};' for k, v in defs if val(v) in ind]
r += ['pub const NOMBRES: [&str; %d] = [' % len(nom)]
r += ['    ' + ', '.join('"%s"' % n for n in nom[i:i + 10]) + ',' for i in range(0, len(nom), 10)] + ['];', '']
open(os.path.join(aqui, '..', 'src', 'simbolos.rs'), 'w', encoding='utf8', newline='\n').write('\n'.join(r))
print(len(sim), [k for k, v in defs])
