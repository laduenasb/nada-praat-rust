# SPDX-License-Identifier: GPL-3.0-or-later
# Reparte las funciones de src/puente.rs según lo que ya haya en ../numeros. Ejecutar desde crates/interprete cada vez que praat-numeros gane funciones; después, pruebas/puente_md.py.
import re,glob
f='src/puente.rs'; p=open(f,encoding='utf-8').read()
t='\n'.join(open(g,encoding='utf-8').read() for g in glob.glob('../numeros/src/**/*.rs',recursive=True))
th={}
for m in re.finditer(r'pub fn (\w+)\s*(?:<[^>]*>)?\(([^{]*?)\)(?: -> ([^{]*?))? \{',t): th.setdefault(m[1],m[3])
for n in 'sin cos tan asin acos atan exp sinh cosh tanh asinh acosh atanh log log10 pow atan2'.split(): th[n]='f64'  # las declara cmath.rs
falta=[]
def bloque(m):
    g={'directas':[], 'falibles':[], 'pendiente':[]}; doc=[]
    for l in m[2].split('\n'):
        if l.strip().startswith('///'): doc.append(l); continue
        k=re.match(r'    fn (\w+)\(.*\) -> (.*);$',l)
        if not k: continue
        n=k[1]
        if n not in th: c='pendiente'; falta.append(n)
        else: c='falibles' if (th[n] or '').startswith('R<') else 'directas'
        g[c]+=doc+[l]; doc=[]
    return ''.join(('enlaza! { %s;\n'%k if k!='pendiente' else 'pendiente! {\n')+'\n'.join(v)+'\n}\n' for k,v in g.items() if v)
p=re.sub(r'(pendiente|enlaza)! \{(?: \w+;)?\n(.*?)\n\}\n',bloque,p,flags=re.S)
p=p.replace('''macro_rules! directas {
    ($($f:ident ($($a:ident),*) = $e:expr;)*) => { $(pub fn $f($($a: f64),*) -> R<f64> { Ok($e) })* };
}''','''/// Funciones de praat-numeros que siempre dan resultado (directas) o que pueden dar error (falibles).
macro_rules! enlaza {
    (directas; $($(#[$m:meta])* fn $f:ident ($($a:ident : $t:ty),*) -> $r:ty;)*) => { $($(#[$m])* pub fn $f($($a: $t),*) -> R<$r> { Ok(praat_numeros::$f($($a),*)) })* };
    (falibles; $($(#[$m:meta])* fn $f:ident ($($a:ident : $t:ty),*) -> $r:ty;)*) => { $($(#[$m])* pub fn $f($($a: $t),*) -> R<$r> { praat_numeros::$f($($a),*) })* };
}''')
open(f,'w',encoding='utf-8',newline='\n').write(p); print('sin traducir:',falta)
