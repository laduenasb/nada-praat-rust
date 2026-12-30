# SPDX-License-Identifier: GPL-3.0-or-later
# Saca de *_prefs.h y *_enums.h las preferencias y enumeraciones de los editores: src/prefs.txt y src/enums.rs.
import re,pathlib
aqui=pathlib.Path(__file__).resolve().parent.parent
F=next(p/'Laboratorio/praat-fuente' for p in aqui.parents if (p/'Laboratorio/praat-fuente').is_dir())
CARPETAS='melder sys fon foned dwtools stat gram LPC EEG artsynth'.split()
def limpia(p):
    s=p.read_text(encoding='utf8'); s=re.sub(r'/\*.*?\*/','',s,flags=re.S)
    return re.sub(r'(?m)^((?:[^"\n]|"(?:\\.|[^"\\])*")*?)//.*$',r'\1',s)
enums={}
for c in CARPETAS:
    for p in sorted((F/c).glob('*_enums.h')):
        for m in re.finditer(r'enums_(begin|add|alt|end)\s*\(([^\n]*)\)',limpia(p)):
            q,a=m.groups(); t=re.search(r'U"((?:\\.|[^"\\])*)"',a); t=t and t[1]
            v=[x.strip() for x in a.split(',')]; e=enums.setdefault(v[0],dict(v=[],alt=[],d=None,de=p.name))
            if q=='add': e['v'].append((int(v[1]),v[2],t))
            elif q=='alt': e['alt'].append((v[1],t))
            elif q=='end': e['d']=v[2]
prefs=[];usadas=set()
const={}   # valores de fábrica que están en constantes: TranscriptionDefaults::includeWords…
for m in re.finditer(r'namespace (\w+) \{(.*?)\n\}',(F/'fon/SpeechRecognizer.h').read_text(encoding='utf8'),re.S):
    for x in re.finditer(r'constexpr \w+ (\w+) = (.*?);',m[2]): const[m[1]+'::'+x[1]]=x[2]
for c in CARPETAS:
    for p in sorted((F/c).glob('*_prefs.h')):
        for m in re.finditer(r'(Class|Instance)Prefs_(add|override)(\w+)\s*\(([^\n]*)\)',limpia(p)):
            q,a,t,r=m.groups(); s=re.search(r'U"((?:\\.|[^"\\])*)"',r); v=[const.get(x.strip(),x.strip()) for x in r.split(',')]; s=s or re.search(r'U"(.*)"',v[3])
            k,n,ver=v[:3]
            if t=='Enum':
                usadas.add(v[3]); e=enums[v[3]]; d=v[4]
                if d=='DEFAULT': d=e['d']
                d=str(next(x[0] for x in e['v'] if x[1]==d))
            elif t=='Bool': d={'true':'1','false':'0'}[v[3]]
            else: d=s[1] if s else v[3]
            prefs.append('\t'.join([k,q[0],a[0],n,t,ver,d]))
s='\n'.join(prefs)+'\n'
(aqui/'src/prefs.txt').write_text(s,encoding='utf8',newline='\n')
o=['// SPDX-License-Identifier: GPL-3.0-or-later','//! Las enumeraciones de *_enums.h, con sus números y textos. Lo escribe generar/tablas.py. Copyright (C) 1992-2026 Paul Boersma, David Weenink.',
 '/// `textos` empieza en MIN. `otros` son los textos de antes (enums_alt).','pub struct Enum { pub nombre: &\'static str, pub min: i32, pub omision: i32, pub textos: &\'static [&\'static str], pub otros: &\'static [(i32, &\'static str)] }',
 'impl Enum {','    pub fn texto(&self, v: i32) -> &\'static str { self.textos.get((v - self.min) as usize).copied().unwrap_or("") }',
 '    /// _getValue: −1 si no está.','    pub fn valor(&self, s: &str) -> i32 {',
 '        let i = |x: &str| x == s || { let (mut a, mut b) = (x.chars(), s.chars()); a.next().map(|c| c.to_lowercase().to_string()) == b.next().map(|c| c.to_lowercase().to_string()) && a.as_str() == b.as_str() };',
 '        self.textos.iter().position(|x| i(x)).map(|p| p as i32 + self.min).or_else(|| self.otros.iter().find(|x| i(x.1)).map(|x| x.0)).unwrap_or(-1)','    }','}']
for n,e in sorted(enums.items()):
    if not e['v'] or not e['d']: continue
    fon=e['de'].split('_enums')[0]
    d=next((x[0] for x in e['v'] if x[1]==e['d']),e['v'][0][0]); mn=e['v'][0][0]
    if any(x[0]!=mn+i for i,x in enumerate(e['v'])) : print('con huecos',n); continue
    c=' '.join(f'pub const {x[1]}: i32 = {x[0]};' for x in e['v'])
    alt=', '.join(f'({next(x[0] for x in e["v"] if x[1]==a)}, "{t}")' for a,t in e['alt'])
    o.append(f'pub mod {n} {{ {c} pub static E: super::Enum = super::Enum {{ nombre: "{n}", min: {mn}, omision: {d}, textos: &['+', '.join(f'"{x[2]}"' for x in e['v'])+f'], otros: &[{alt}] }}; }}')
(aqui/'src/enums.rs').write_text('\n'.join(o)+'\n',encoding='utf8',newline='\n')
print(len(prefs),'preferencias',len(o)-12,'enumeraciones')
