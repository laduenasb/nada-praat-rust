# SPDX-License-Identifier: GPL-3.0-or-later
"""Escribe src/clases.rs: ver un objeto como cualquiera de sus clases madre (la conversión implícita de C++)."""
import re, pathlib
aqui = pathlib.Path(__file__).resolve().parent.parent
t = ''.join((aqui.parent / 'objetos/src' / x).read_text(encoding='utf8') for x in ('clases.rs', 'longsound.rs'))
base = {m[1]: m[2].split('::')[-1] for m in re.finditer(r'pub struct (\w+) \{\s*pub base: ([\w:]+)', t)}
objetos = re.findall(r'data_class!\((\w+),', t)
def desciende(c, a):
    while c != a:
        if c not in base: return False
        c = base[c]
    return True
s = ['// SPDX-License-Identifier: GPL-3.0-or-later', '//! Generado por generar/clases.py a partir de praat-objetos. No editar.', 'use praat_objetos::{clases::*, longsound::LongSound, thing::Data};',
     'pub trait Clase: Data { const NOMBRE: &\'static str; fn de(x: &dyn Data) -> Option<&Self>; fn de_mut(x: &mut dyn Data) -> Option<&mut Self>; }',
     'macro_rules! clase { ($a:ident: $($c:ident)*) => { impl Clase for $a {',
     '    const NOMBRE: &\'static str = stringify!($a);',
     '    fn de(x: &dyn Data) -> Option<&Self> { let x = x.as_any(); $(if x.is::<$c>() { let y: &$a = x.downcast_ref::<$c>()?; return Some(y); })* None }',
     '    fn de_mut(x: &mut dyn Data) -> Option<&mut Self> { let x = x.as_any_mut(); $(if x.is::<$c>() { let y: &mut $a = x.downcast_mut::<$c>()?; return Some(y); })* None }',
     '} } }']
for a in objetos: s.append(f'clase!({a}: ' + ' '.join(c for c in objetos if desciende(c, a)) + ');')
(aqui / 'src/clases.rs').write_text('\n'.join(s) + '\n', encoding='utf8', newline='\n')
print(len(objetos), 'clases')
