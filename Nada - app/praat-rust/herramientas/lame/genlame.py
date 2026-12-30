import re,os
S=os.environ['S']; L='../../../Laboratorio/praat-fuente/external/lame/'
sg=open(S+'/sg_limpio.c',encoding='utf8').read()
def cab(f,quita=0):
    t=open(L+f,encoding='latin1').read(); i=t.index('/*',quita); return f'// external/lame/{f} (Praat 7.0.04)\n'+t[i:t.index('*/',i)+2].replace('\r','')+'\n'
# --- set_get
F=re.findall(r'^(int|float|void|unsigned long|MPEG_mode|vbr_mode|Padding_type|static int)\s*(?:CDECL)?\n(\w+)\(([^)]*(?:\([^)]*\)[^)]*)*)\)\n\{\n(.*?)^\}',sg,re.S|re.M)
T={'int':'i32','float':'f32','unsigned long':'u32','double':'f64','MPEG_mode':'MPEG_mode','vbr_mode':'vbr_mode'}
cero={'i32':'0','f32':'0.0','u32':'0','MPEG_mode':'NOT_SET','vbr_mode':'vbr_off'}
P=[];Q=[];G=[];I=[];resto=[]
for r,n,a,b in F:
    s=re.sub(r'\s+',' ',b).strip()
    m=re.match(r'if \(is_lame_global_flags_valid\(gfp\)\) \{ (?:if \(([^)]*)\) ?return -1; )?gfp->(\w+) = (\w+); return 0; \} return -1;$',s)
    if m:
        t,p=re.search(r', (.*?)(\w+)$',a).groups(); t=T[t.strip()]; assert p==m[3]
        if m[1]:
            k=re.match(r'0 > (\w+) \|\| 1 < (\w+)$',m[1]) 
            if not k: resto.append((n,s)); continue
            Q.append(f'{n} {m[2]} {p}')
        else: P.append(f'{n} {m[2]} {p} {t}')
        continue
    m=re.match(r'if \(is_lame_global_flags_valid\(gfp\)\) \{ (?:assert\((.*?)\); )?return gfp->(\w+); \} return (\w+);$',s)
    if m:
        g=m[1]
        if g:
            k=re.match(r'0 <= gfp->\w+ && 1 >= gfp->\w+$',g); 
            g=' 1' if k else None
            if g is None: resto.append((n,s)); continue
        G.append(f'{n} {m[2]} {T[r]} {m[3] if T[r]!="f32" else "0.0"}'+(g or '')); continue
    m=re.match(r'if \(is_lame_global_flags_valid\(gfp\)\) \{ lame_internal_flags const \*const gfc = gfp->internal_flags; if \(is_lame_internal_flags_valid\(gfc\)\) \{ return (?:\(float\) )?gfc->([\w.]+); \} \} return 0;$',s)
    if m: I.append(f'{n} {m[1]} {T[r]} {cero[T[r]]}'); continue
    resto.append((n,s))
print(len(F),len(P),len(Q),len(G),len(I),'resto',[x[0] for x in resto]); 
f=lambda v:''.join(f'    {x};\n' for x in v)
A=cab('set_get.c',30)+'''#![allow(non_snake_case, non_camel_case_types, clippy::manual_range_contains)]
use super::bitstream::compute_flushbits;
use super::lame::{is_lame_global_flags_valid, is_lame_internal_flags_valid};
use super::presets::apply_preset;
use super::tipos::*;
use super::util::SmpFrqIndex;

// Las funciones de C que solo cambian con el campo salen de estas macros; las demás van detrás una a una.
macro_rules! PONE { ($($n:ident $c:ident $p:ident $t:ty;)*) => { $(pub fn $n(gfp: &mut lame_global_flags, $p: $t) -> i32 {
    if is_lame_global_flags_valid(Some(gfp)) != 0 { gfp.$c = $p; return 0; }
    -1
})* } }
/// Solo admite 0 y 1.
macro_rules! PONE01 { ($($n:ident $c:ident $p:ident;)*) => { $(pub fn $n(gfp: &mut lame_global_flags, $p: i32) -> i32 {
    if is_lame_global_flags_valid(Some(gfp)) != 0 { if 0 > $p || 1 < $p { return -1; } gfp.$c = $p; return 0; }
    -1
})* } }
/// Con un 1 al final, C comprueba con assert que el campo valga 0 o 1.
macro_rules! LEE { ($($n:ident $c:ident $t:ident $o:expr $(, $u:literal)?;)*) => { $(pub fn $n(gfp: &lame_global_flags) -> $t {
    if is_lame_global_flags_valid(Some(gfp)) != 0 { $(debug_assert!(0 <= gfp.$c && $u >= gfp.$c);)? return gfp.$c; }
    $o
})* } }
macro_rules! LEE_GFC { ($($n:ident $a:ident.$c:ident $t:ident $o:expr;)*) => { $(pub fn $n(gfp: &lame_global_flags) -> $t {
    if is_lame_global_flags_valid(Some(gfp)) != 0 { let gfc = gfp.internal_flags.as_deref(); if is_lame_internal_flags_valid(gfc) != 0 { return gfc.unwrap().$a.$c; } }
    $o
})* } }

'''
G=[re.sub(r' 1$',', 1',x) if x.count(' ')==4 else x for x in G]
A+='PONE! {\n'+f(P)+'}\nPONE01! {\n'+f(Q)+'}\nLEE! {\n'+f(G)+'}\nLEE_GFC! {\n'+f(I)+'}\n'
A+=open(S+'/sg_mano.rs',encoding='utf8').read()
open('audio/src/lame/set_get.rs','w',encoding='utf8',newline='\n').write(A)
# --- gain_analysis
g=open(L+'gain_analysis.c',encoding='latin1').read()
def tab(n):
    t=g[g.index('static const Float_t '+n):]; t=t[t.index('= {')+2:t.index('};')+1]; t=re.sub(r'/\*.*?\*/','',t,flags=re.S)
    v=[[x.strip() for x in l.split(',') if x.strip()] for l in re.findall(r'\{([^{}]*)\}',t)]; return v
Y,B=tab('ABYule'),tab('ABButter'); assert [len(x) for x in Y]==[21]*9 and [len(x) for x in B]==[5]*9
fl=lambda v:''.join('    ['+', '.join(l)+'],\n' for l in v)
R=cab('gain_analysis.c')+open(S+'/ga_mano.rs',encoding='utf8').read().replace('@YULE',fl(Y)).replace('@BUTTER',fl(B))
open('audio/src/lame/gain_analysis.rs','w',encoding='utf8',newline='\n').write(R)
# --- id3tag
d=open(S+'/id3_limpio.c',encoding='utf8').read()
x=d[d.index('genre_names[] = {')+17:]; x=x[:x.index('};')]; nombres=re.findall(r'"[^"]*"',x)
x=d[d.index('genre_alpha_map[] = {')+21:]; x=x[:x.index('};')]; mapa=re.findall(r'\d+',x); print(len(nombres),len(mapa))
def parte(v,k): return ''.join('    '+', '.join(v[i:i+k])+',\n' for i in range(0,len(v),k))
R=cab('id3tag.c')+open(S+'/id3_mano.rs',encoding='utf8').read().replace('@NG',str(len(nombres))).replace('@NOMBRES',parte(nombres,8)).replace('@NM',str(len(mapa))).replace('@MAPA',parte(mapa,20))
open('audio/src/lame/id3tag.rs','w',encoding='utf8',newline='\n').write(R)
