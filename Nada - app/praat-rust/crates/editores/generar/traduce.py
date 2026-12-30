# SPDX-License-Identifier: GPL-3.0-or-later
# Primera pasada de la traducción de un editor: convierte el C++ de Praat, muy regular, en Rust con los nombres de nucleo.rs y EditorM.rs.
# Lo que sale se repasa a mano contra la fuente y desde entonces manda el archivo .rs. Uso: python traduce.py foned/SoundArea.cpp > borrador.rs
import re,sys,pathlib
aqui=pathlib.Path(__file__).resolve().parent.parent
F=next(p/'Laboratorio/praat-fuente' for p in aqui.parents if (p/'Laboratorio/praat-fuente').is_dir())
virt={}
for m in re.finditer(r'(?m)^    (v\w*|maximumInitialLengthOfWindow)\((.*?)\)(?: -> (.*?))?;',(aqui/'src/nucleo.rs').read_text(encoding='utf8')): virt[m[1]]=([a.strip() for a in re.split(r',\s*(?=\w+:)',m[2]) if a],m[3])
prefs={}
for l in (aqui/'src/prefs.txt').read_text(encoding='utf8').splitlines():
    c=l.split('\t'); prefs[c[3]]=c[4]
LETRA=lambda t:{'Bool':'B','Int':'I','Integer':'I','Double':'R','Enum':'E'}.get(t,'S')
TIPOS={'double':'f64','integer':'i64','int':'i32','long':'i64','bool':'bool','conststring32':'&str','autostring32':'String','char32':'char','uint32':'u32','void':'()','MelderColour':'MelderColour','autoMelderString':'String'}
CERO={'double':'0.0','integer':'0','int':'0','bool':'false','conststring32':'""','autostring32':'String::new()'}
PTR=set('d_spectrogramList d_pitch d_intensity d_formant d_pulses graphics area sound longSound textArea undoButton data windowForm drawingArea quantizer textGrid menuItem'.split())
AUTO=set('d_spectrogramList d_pitch d_intensity d_formant d_pulses sound textGrid spectrogram spectrum pitch pitchTier realTier publish extraction'.split())
BASE0=set('rect marker theGroupMembers functionAreas methodString strings'.split())
CADENA=set('Melder_cat Melder_throw MelderInfo_writeLine MelderInfo_write MelderInfo_writeLineIf Melder_warning Melder_information'.split())
FORMA=set('REAL REAL_OR_UNDEFINED POSITIVE NONNEGATIVE INTEGER NATURAL0 NATURAL1 NATURAL WORD SENTENCE COLOUR CHANNEL BOOLEAN HEADING COMMENT MUTABLE_COMMENT CAPTION MUTABLE_CAPTION TEXTFIELD FORMULA INFILE OUTFILE FOLDER REALVECTOR NATURAL0VECTOR NATURAL1VECTOR CHOICE CHOICESTR OPTIONMENU OPTIONMENUSTR OPTION CHOICE_ENUM OPTIONMENU_ENUM LIST LISTSTR'.split())
TIPOCAMPO=dict(REAL='real',REAL_OR_UNDEFINED='real',POSITIVE='real',NONNEGATIVE='real',INTEGER='entero',NATURAL0='entero',NATURAL1='entero',NATURAL='entero',WORD='texto',SENTENCE='texto',CHANNEL='entero',BOOLEAN='logico',TEXTFIELD='texto',FORMULA='texto',INFILE='texto',OUTFILE='texto',FOLDER='texto',CHOICE='opcion',OPTIONMENU='opcion',CHOICE_ENUM='opcion',OPTIONMENU_ENUM='opcion',LIST='entero',CHOICESTR='texto',OPTIONMENUSTR='texto',COLOUR='colour',REALVECTOR='vector')
SUELTAS=FORMA|{x+'_FIELD' for x in FORMA}|set('SET_REAL SET_INTEGER SET_INTEGER_AS_STRING SET_BOOLEAN SET_OPTION SET_STRING SET_ENUM SET_LIST EDITOR_FORM EDITOR_FORM_SAVE EDITOR_FORM_READ EDITOR_DO_ALTERNATIVE MODIFY_DATA HELP CONVERT_DATA_TO_ONE_END CREATE_ONE_END QUERY_EDITOR_FOR_REAL_END QUERY_DATA_FOR_REAL_END QUERY_EDITOR_FOR_INTEGER_END QUERY_DATA_FOR_INTEGER_END'.split())
SOLAS=set('EDITOR_OK EDITOR_DO EDITOR_END EDITOR_DO_SAVE EDITOR_DO_READ VOID_EDITOR VOID_EDITOR_END PLAY_DATA PLAY_DATA_END INFO_EDITOR INFO_EDITOR_END INFO_DATA INFO_DATA_END QUERY_EDITOR_FOR_REAL QUERY_DATA_FOR_REAL QUERY_EDITOR_FOR_INTEGER QUERY_DATA_FOR_INTEGER QUERY_EDITOR_FOR_STRING QUERY_DATA_FOR_STRING QUERY_EDITOR_FOR_STRING_END QUERY_DATA_FOR_STRING_END MODIFY_DATA_END CONVERT_DATA_TO_ONE CREATE_ONE'.split())
FORMULARIO={}   # las variables de los formularios que llenan los métodos virtuales
for c in 'sys fon foned dwtools gram EEG artsynth'.split():
    for h in (F/c).glob('*.cpp'):
        for m in re.finditer(r'(\w+)_VARIABLE \((?:\w+, )?(v_form\w+)\)',h.read_text(encoding='utf8')): FORMULARIO[m[2]]=TIPOCAMPO[m[1]]
        for m in re.finditer(r'static (bool|double|integer|conststring32) (v_form\w+)',h.read_text(encoding='utf8')): FORMULARIO[m[2]]={'bool':'logico','double':'real','integer':'entero'}.get(m[1],'texto')
# Las firmas de los demás crates: qué falla (lleva ?), qué enumeración o referencia espera cada argumento y de dónde se importa.
FIRMA={}; USO={}; CTES=set()
for crate,sub,ruta in (('ventanas','src/sys/*.rs',''),('editores','src/**/*.rs',''),('numeros','src/num.rs',''),('ordenes','src/fon/*.rs','praat_ordenes::fon'),('ordenes','src/comun.rs','praat_ordenes::comun'),('graficos','src/*.rs','praat_graficos::fon'),('graficos','src/*/*.rs','praat_graficos::fon')):
    for h in sorted((aqui.parent/crate).glob(sub)):
        if ruta.endswith('ordenes::fon'):
            for m in re.finditer(r'(?m)^pub const (\w+)',h.read_text(encoding='utf8')): CTES.add(m[1])
        for m in re.finditer(r'(?m)^(?:#\[inline\] )?pub fn (\w+)(<[^>]*>)?\((.*?)\) *(?:-> *(.*?))? *(?:where.*)?\{',h.read_text(encoding='utf8')):
            if m[1] in FIRMA: continue
            ps=[a.split(':',1)[1].strip() for a in re.split(r',\s*(?=(?:mut )?\w+ *:)',m[3]) if ':' in a]
            FIRMA[m[1]]=(ps,m[4] or ''); USO[m[1]]=ruta if ruta!='praat_graficos::fon' else ruta if h.stem=='fon' or 'fon' in h.parts else f'praat_graficos::{h.stem}'
def ajusta(t,x):
    'el argumento x para un parámetro de tipo t'
    if re.fullmatch(r'k[A-Z]\w+',t): return f'ek::{t}({x})'
    if t=='f64' and re.fullmatch(r'-?\d+',x): return x+'.0'
    if t=='i64' and x.endswith(' as i32)'): return x[:-4]+'i64)'
    if t=='bool' and x in '01': return ('false','true')[int(x)]
    if t=='&mut Graphics': return x
    if t.startswith('&mut dyn') or t.startswith('&mut ') and t[5].isupper() and 'Graphics' not in t: return '&mut *'+x.lstrip('&') if not x.startswith('&mut') else x
    if t.startswith('&dyn Mues') and re.search(r'(\.get\(\)|sound\(\)|function\(\))$',x): return '&*'+x.lstrip('&')
    if t.startswith('&') and not x.startswith(('&','"')) and x!='None': return '&'+x
    if t.startswith('Option<') and x!='None': return f'Some({x})'
    return x
tok=re.compile(r'''\s+|(?P<com>/\*.*?\*/|//[^\n]*)|(?P<str>(?:u8|U)?"(?:\\.|[^"\\])*")|(?P<chr>U?'(?:\\.|[^'\\])*')|(?P<num>0x[0-9a-fA-F]+|(?:\d[\d']*\.?\d*|\.\d+)(?:[eE][+-]?\d+)?f?(?:_integer)?)|(?P<id>[A-Za-z_]\w*)|(?P<op>->|\+\+|--|<=|>=|==|!=|&&|\|\||::|\+=|-=|\*=|/=|\|=|<<=|<<|>>|.)''',re.S)
def tokens(s):
    r=[]
    for m in tok.finditer(s):
        k=m.lastgroup
        if k and k!='com': r.append((k,m[k]))
    return r
POS={'my':'me','our':'me','thy':'thee','his':'him','her':'she','your':'you'}
USADAS=set()
class P:
    def __init__(s,t,R): s.t=t;s.i=0;s.R=R;s.campos=[];s.usa=USADAS;s.throws=False;s.enTry=0;s.menuDo=False
    def v(s,k=0): return s.t[s.i+k] if s.i+k<len(s.t) else ('fin','')
    def n(s): x=s.v(); s.i+=1; return x
    def es(s,x): return s.v()[1]==x and s.v()[0]!='str'
    def pide(s,x):
        if not s.es(x): raise SyntaxError(f'esperaba {x!r}: '+' '.join(y[1] for y in s.t[max(0,s.i-12):s.i+10]))
        s.i+=1
    BIN={'*':10,'/':10,'%':10,'+':9,'-':9,'<<':8,'>>':8,'<':7,'>':7,'<=':7,'>=':7,'==':6,'!=':6,'&':5,'^':4,'|':3,'&&':2,'||':1}
    def expr(s,b=False):   # asignación o ternario
        a=s.bin(1); 
        if s.es('?'):
            s.i+=1; x=s.expr(); s.pide(':'); y=s.expr()
            a=s.bool(a); return x if a==('at','true') else y if a==('at','false') else ('tern',a,x,y)
        return a
    def bool(s,a):
        if a[0]=='at' and (a[1].endswith('longSound()') or 'classLongSoundArea' in a[1]): return ('at','false')
        if a[0]=='at' and a[1].endswith('soundOrLongSound()'): return ('at',a[1]+'.si()')
        if a[0]=='at' and re.search(r'theGroupMembers\[.*\]$',a[1]): return ('at',a[1]+'.si()')
        if a[0]=='at' and re.search(r'(?:^|\.)(\w+)(?:\(\))?$',a[1]) and (n:=re.search(r'(\w+)(?:\(\))?$',a[1])[1]) in PTR|{'optionalInterpreter'} or a[0]=='at' and re.search(r'(Button|Toggle)$',a[1]): return ('at',a[1]+'.si()')
        return a
    def tx(s,a):
        if a[0]=='at': return a[1]
        if a[0]=='tern':
            x,y=(q if q[0]=='tern' else ('at',s.tx(q)) for q in a[2:]); es=lambda q:q[0]=='at' and q[1].startswith('"'); st=lambda q:q[0]=='at' and q[1].startswith('cat!')
            if es(x) and st(y): x=('at',x[1]+'.to_string()')
            if es(y) and st(x): y=('at',y[1]+'.to_string()')
            a=(a[0],a[1],x,y)
        if a[0]=='tern': return f'if {s.tx(a[1])} {{ {s.tx(a[2])} }} else {{ {s.tx(a[3])} }}' if a[3][0]!='tern' else f'if {s.tx(a[1])} {{ {s.tx(a[2])} }} else {s.tx(a[3])}'
        if a[0]=='bin': return f'{s.tp(a[2])} {a[1]} {s.tp(a[3])}'
    def tp(s,a): return f'({s.tx(a)})' if a[0]=='tern' else s.tx(a)
    def bin(s,m):
        a=s.un()
        while s.v()[0]=='op' and (p:=s.BIN.get(s.v()[1],0))>=m:
            o=s.n()[1]; b=s.bin(p+1)
            if o in('&&','||'): a=s.bool(a);b=s.bool(b)
            cte=lambda q:q[0]=='at' and q[1] in('true','false')
            if o in('&&','||') and (cte(a) or cte(b)): c,d=(a,b) if cte(a) else (b,a); a=d if (c[1]=='true')==(o=='&&') else c; continue
            a=('bin',o,a,b)
        return a
    def un(s):
        k,x=s.v()
        if x=='!' and k=='op':
            s.i+=1; a=s.un(); b=s.bool(a)
            if b!=a: return ('at',{'false':'true'}.get(b[1],b[1][:-5]+'.nulo()'))
            if a[1] in('true','false'): return ('at','true' if a[1]=='false' else 'false')
            return ('at','!'+(s.tx(a) if a[0]=='at' else f'({s.tx(a)})'))
        if x in('-','+') and k=='op': s.i+=1; a=s.un(); return ('at',('-' if x=='-' else '')+(s.tx(a) if a[0]=='at' else f'({s.tx(a)})'))
        if x=='&' and k=='op': s.i+=1; return ('at','&mut '+s.tx(s.un()))
        if x=='*' and k=='op': s.i+=1; return ('at','*'+s.tx(s.un()))
        if x in('++','--'): s.i+=1; a=s.tx(s.un()); return ('at',f'/*{x}*/{a}')
        if x=='(' and s.v(1)[1] in('int','integer','double','char32','uint32','bool','Sound','LongSound') and s.v(2)[1]==')':
            t=s.v(1)[1]; s.i+=3; a=s.un(); return ('at',f'({s.tx(a)} as {TIPOS[t]})' if a[0]=='at' and t in TIPOS else f'(({s.tx(a)}) as {TIPOS.get(t,t)})')
        if x=='(' and s.v(1)[0]=='id' and s.v(2)[1]==')' and s.v(3)[0]=='id' and s.v(1)[1][0].isupper(): s.i+=3; a=s.un(); return ('at',f'{s.tx(a)}.como()')
        return s.post()
    def args(s,cierra=')'):
        r=[]
        while not s.es(cierra):
            r.append(s.expr())
            if s.es(','): s.i+=1
        s.i+=1; return r
    def cat(s,a):
        if len(a)==1 and a[0][0]=='at' and a[0][1].startswith('"'): return a[0][1]
        return '&cat!('+', '.join(s.tx(x) for x in a)+')'
    def arg(s,x):
        t=s.tx(x)
        if x[0]=='at' and re.search(r'(^|\.)('+'|'.join(AUTO)+r')(\.get\(\)|\(\))$',t) : return '&'+t
        return t
    def post(s):
        k,x=s.n()
        if k=='str':
            r=x[x.index('"'):]
            while s.v()[0]=='str': y=s.n()[1]; r=r[:-1]+y[y.index('"')+1:]
            r=re.sub(r'\\u([0-9A-Fa-f]{4})',r'\\u{\1}',r); a=r
        elif k=='chr': a=x[1:] if x[0]=='U' else x+' as u32'
        elif k=='num': a=x.replace('_integer','').replace("'",'_'); a=a+'0' if a.endswith('.') else a
        elif x=='(':
            e=s.expr()
            if s.es('='): s.i+=1; e=('at',s.tx(e)+' = '+s.tx(s.expr()))
            s.pide(')'); a=s.tx(e) if e[0]=='at' or e[0]=='tern' else f'({s.tx(e)})'
            if e[0]=='tern': 
                if s.v()[1] in('.','->'): a=f'({a})'
                else: return e
        elif x=='{': a='['+', '.join(s.tx(y) for y in s.args('}'))+']'
        elif k=='id':
            if x in POS: 
                a=POS[x]+'.'+s.n()[1]
                return ('at',s.cola(a))
            if x in FORMULARIO: a=f'v.{FORMULARIO[x]}("{x}")'
            elif x in('nullptr',): a='None'
            elif x=='this': a='me'
            elif x=='WHITESPACE_SEPARATED_': a='kUi_integerVectorFormat::WHITESPACE_SEPARATED_'
            elif x=='undefined': a='undefined'
            elif x in('static_cast','reinterpret_cast'):
                while not s.es('>'): s.i+=1
                s.i+=1; s.pide('('); e=s.expr(); s.pide(')'); a=s.tx(e)
            elif x in('double','integer','int') and s.es('('): s.i+=1; e=s.expr(); s.pide(')'); a=f'(({s.tx(e)}) as {TIPOS[x]})'
            else:
                a=x
                while s.es('::'): s.i+=1; a+='::'+s.n()[1]
                a=re.sub(r'^(k\w+)::DEFAULT$',r'\1::E.omision',a); a=re.sub(r'^std::','',a)
        else: raise SyntaxError(f'{x!r} en '+' '.join(y[1] for y in s.t[max(0,s.i-12):s.i+10]))
        return ('at',s.cola(a))
    def cola(s,a):
        while True:
            if s.es('('):
                s.i+=1; r=s.args(); f=a.split('.')[-1]; s.throw_=False
                m=re.match(r'(.*?)(set)?(instance|class|Instance|Class)Pref_(\w+)$',a); d=re.match(r'(.*?)default_(\w+)$',a)
                if m and m[4] in prefs:
                    p=m[1] or 'me.'
                    if m[2]: a=f'{p}set{m[3]}Pref("{m[4]}", {s.tx(r[0])})'
                    else: a=f'{p}{m[3][0]}{LETRA(prefs[m[4]])}("{m[4]}")'
                elif d and d[2] in prefs: a=f'{d[1]}d{LETRA(prefs[d[2]]) if LETRA(prefs[d[2]]) in "BE" else "S"}("{d[2]}")'
                elif a.endswith('_getText') and a[0]=='k': a=f'{a[:-8]}::E.texto({s.tx(r[0])})'
                elif a in CADENA:
                    if a=='Melder_cat': a=s.cat(r)[1:] if s.cat(r)[0]=='&' else s.cat(r)
                    elif a=='Melder_throw': s.throws=True; a=f'return throw({s.cat(r).lstrip("&")})'
                    else: a=f'{a}({s.cat(r)})'
                elif a=='Melder_crash': a=f'panic!("{{}}", {s.cat(r)})'
                elif a=='Graphics_text': a=f'Graphics_text({s.tx(r[0])}, {s.tx(r[1])}, {s.tx(r[2])}, {s.cat(r[3:])})'
                elif a=='Melder_require': s.throws=True; a=f'if !({s.tx(r[0])}) {{ return throw({s.cat(r[1:]).lstrip("&")}) }}'
                elif a in('Melder_clip','Melder_clipLeft','Melder_clipRight','Melder_sort','std::swap','swap','Melder_clip_a'): a=f.split('::')[-1]+'!('+', '.join(s.tx(x).removeprefix('&mut ') for x in r)+')'
                elif a in('Graphics_DCtoWC','Graphics_WCtoDC'): q=[s.tx(x) for x in r]; a=f'({q[3][5:]}, {q[4][5:]}) = {a}({", ".join(q[:3])})'
                elif a in('Graphics_fillArea','Graphics_polyline','Graphics_polyline_closed'): q=[s.tx(x) for x in r]; a=f'{a}({q[0]}, &{q[2]}, &{q[3]})'
                elif a.endswith('Menu_addCommand') or a=='Editor_addCommand': q=[s.tx(x) for x in r]; k=4 if a[0]=='E' and a[6]=='_' else 3; q[k]=q[k] if q[k]=='None' else 'None' if q[k]=='0' else f'cb!({q[k]})'; a=f'{a}({", ".join(q)})'
                elif a in('isdefined','isundef') : a=f'{a}({s.tx(r[0])})'
                elif '::' in a and '_Parent' in a: a=f'c{MADRES.get(a.split("_Parent")[0],"MADRE")}.{f.split("::")[-1]}(me.into(){"".join(", "+s.arg(x) for x in r)})'
                else: a=f'{a}({", ".join(s.arg(x) for x in r)})'
                g=f.split('::')[-1]
                if g=='sound' : pass
                if a.startswith(g+'(') and g in FIRMA and g not in s.R and len(FIRMA[g][0])>=len(r) and not g.endswith('addCommand') and a!='Graphics_text':
                    ps,ret=FIRMA[g]; q=[ajusta(ps[k],s.arg(x)) for k,x in enumerate(r)]
                    if g not in('Graphics_text','Melder_clipped') and g not in CADENA and '&cat!' not in a: a=f'{g}({", ".join(q)})'
                    s.usa.add(g)
                    d=next((k for k,t in enumerate(ps) if t=='&mut Graphics'),None) if '&cat!' not in a else None
                    if d is not None and 'pictureGraphics' not in q[d]: gr=q[d].removeprefix('&mut *').removeprefix('&'); q[d]='g'; a=f'con_graficos({gr}, |g| {g}({", ".join(q)}))'
                    if ret.startswith(('R<','Res')): a+='?'; s.throws=s.throws or not s.enTry
                if (g=='v_prefs_getValues' or g.startswith('v_do_picture')) and a.endswith(')'): a=a[:-1]+', @v)'
                if g in virt and a.startswith(g): a='me.'+a
                if g in virt and (virt[g][1] or '').startswith('R<') or g in s.R: a+='?'; s.throws=s.throws or not s.enTry
                continue
            if s.es('[') :
                s.i+=1; e=s.expr(); s.pide(']'); b=re.search(r'(\w+)$',a); t=s.tx(e)
                a+=f'[{t}]' if t.isdigit() and b and b[1] in BASE0 else f'[{t if e[0]=="at" else "("+t+")"} as usize]' if b and b[1] in BASE0 else f'[({t}) as usize - 1]' if e[0]!='at' else f'[{int(t)-1}]' if t.isdigit() else f'[{t} as usize - 1]'; continue
            if s.es('.') or s.es('->'):
                s.i+=1; x=s.n()[1]; 
                if x=='get' and s.es('(') and re.search(r'(\w+)$',a) and re.search(r'(\w+)$',a)[1] not in AUTO: s.i+=2; continue
                a+='.'+x; continue
            if s.es('++') or s.es('--'):
                o=s.n()[1]; a+=f' {o[0]}= 1'; continue
            return a
    # ---- sentencias ----
    def bloque(s,ind):
        if s.es('{'):
            s.i+=1; r=[]
            while not s.es('}'): r+=s.sent(ind)
            s.i+=1; return r
        return s.sent(ind)
    def sent(s,ind):
        k,x=s.v(); I='    '*ind
        if k=='com':
            s.i+=1; return []
        if x==';' : s.i+=1; return []
        if x=='{': b=s.bloque(ind+1); return [I+'{']+b+[I+'}']
        if x in SOLAS: s.i+=1; return s.macro(x,[],ind)
        if x in SUELTAS and s.v(1)[1]=='(':
            s.i+=2; r=s.args(); 
            if s.es(';'): s.i+=1
            return s.macro(x,r,ind)
        if x=='if':
            j=s.i; s.i+=1; s.pide('('); c=s.bool(s.expr())
            if s.es('='): raise SyntaxError('asignación en if')
            s.pide(')'); 
            while s.v()[0]=='com': s.i+=1
            b=s.bloque(ind+1); r=[I+f'if {s.tx(c)} {{']+b
            if 'Melder_debug' in s.tx(c) and not s.es('else'): return []
            fijo=s.tx(c) if s.tx(c) in('true','false') else None
            if fijo=='false': r=[]
            while s.v()[0]=='com': s.i+=1
            if s.es('else'):
                s.i+=1; 
                while s.v()[0]=='com': s.i+=1
                if s.es('if'):
                    q=s.sent(ind); 
                    if fijo: return q if fijo=='false' else [y[4:] for y in b]
                    return r+[I+'} else '+q[0].strip()]+q[1:]
                q=s.bloque(ind+1); r+=[I+'} else {']+q
                if fijo=='false': return [y[4:] for y in q]
            if fijo: return [y[4:] for y in b] if fijo=='true' else []
            r.append(I+'}')
            if len(r)==3 and len(r[1].strip())<90 and '\n' not in r[1]: return [I+r[0].strip()+' '+r[1].strip()+' }']
            return r
        if x=='while': s.i+=1; s.pide('('); c=s.bool(s.expr()); s.pide(')'); return [I+f'while {s.tx(c)} {{']+s.bloque(ind+1)+[I+'}']
        if x=='for':
            j=s.i; s.i+=1; s.pide('(')
            try:
                t=s.v()[1]
                if t in TIPOS: s.i+=1
                elif s.v(1)[1]!='=': raise SyntaxError
                v=s.n()[1]; s.pide('='); a=s.tp(s.expr()); s.pide(';'); 
                if s.n()[1]!=v: raise SyntaxError
                o=s.n()[1]; b=s.tp(s.expr()); s.pide(';'); q=''.join(s.n()[1] for _ in range(2)); s.pide(')')
                rg=f'({a})' if ' ' in a else a
                h={'<=':f'{a}..={b}','<':f'{a}..{b}'}.get(o) if '++' in q else f'({b}..={a}).rev()'
                if not h: raise SyntaxError
                return [I+f'for {v} in {h} {{']+s.bloque(ind+1)+[I+'}']
            except SyntaxError:
                s.i=j; n=0; r=''
                while True:
                    y=s.n()[1]; r+=y+' '; n+=(y=='(')-(y==')')
                    if y==')' and n==0: break
                return [I+'/*REVISAR '+r+'*/ loop {']+s.bloque(ind+1)+[I+'}']
        if x=='switch':
            s.i+=1; s.pide('('); c=s.tx(s.expr()); s.pide(')'); s.pide('{'); r=[I+f'match {c} {{']; ab=False
            while not s.es('}'):
                if s.v()[0]=='com': s.i+=1; continue
                if s.es('case') or s.es('default'):
                    q=[]
                    while s.es('case') or s.es('default'):
                        if s.n()[1]=='default': q.append('_')
                        else: q.append(s.tx(s.expr()))
                        s.pide(':')
                    if ab: r.append(I+'    }')
                    r.append(I+f'    {" | ".join(q)} => {{'); ab=True; continue
                if s.es('break'): s.i+=2; continue
                r+=s.bloque(ind+2) if s.es('{') else s.sent(ind+2)
            s.i+=1; return r+([I+'    }'] if ab else [])+([] if any('_ =>' in y for y in r) else [I+'    _ => {}'])+[I+'}']
        if x=='try':
            s.i+=1; s.enTry+=1; b=s.bloque(ind+1); s.enTry-=1; s.pide('catch')
            while not s.es('{'): s.i+=1
            c=s.bloque(ind+1); c=[y for y in c if 'Melder_clearError' not in y]
            return [I+'let r = (|| -> R<()> {']+b+[I+'    Ok(())',I+'})();',I+'if let Err(e) = r {']+c+[I+'}']
        if x=='return':
            s.i+=1
            if s.es(';'): s.i+=1; return [I+'return@;']
            e=s.tx(s.expr()); s.pide(';'); return [I+f'return@⟦{e}⟧']
        if x=='break': s.i+=2; return [I+'break;']
        if x=='continue': s.i+=2; return [I+'continue;']
        m=re.match(r'UiForm_add(Real|Positive|Integer|Boolean|Sentence|Word|Text)$',x)
        if m and s.v(1)[1]=='(':
            s.i+=2; r=s.args(); s.pide(';'); s.throws=True
            return s.macro({'Text':'TEXTFIELD'}.get(m[1],m[1].upper())+'_FIELD',[('at',s.tx(r[1]).removeprefix('&mut '))]+r[3:],ind)
        if x in('trace','Melder_casual') and s.v(1)[1]=='(': s.expr(); s.pide(';'); return []
        # declaraciones
        j=s.i; mut=True; r=[]
        while s.v()[1] in('const','static','constexpr','volatile'):
            if s.n()[1] in('const','constexpr'): mut=False
        t=s.v()[1]
        if s.v()[0]=='id' and t not in POS and (s.v(1)[0]=='id' or s.v(1)[1]=='*' and s.v(2)[0]=='id' and s.v(3)[1] in('=',';',',')) and s.v(1)[1]!='':
            s.i+=1
            while s.es('*'): s.i+=1
            m='mut ' if mut else ''
            while True:
                while s.es('*'): s.i+=1
                n=s.n()[1]; T=TIPOS.get(t) ; an=f': {T}' if T in('f64','i64','i32','bool','u32','char') else ''
                if s.es('('):
                    s.i+=1; a=s.args(); r.append(I+f'let mut {n} = {t}::nuevo({", ".join(s.arg(y) for y in a)});')
                elif s.es('['):
                    while not s.es(']'): s.i+=1
                    s.i+=1
                    if s.es('=') or s.es('{'): s.i+=s.es('='); r.append(I+f'let {m}{n} = {s.tx(s.expr())};')
                    else: r.append(I+f'let mut {n} = String::new();')
                elif s.es('='): 
                    s.i+=1; e=s.expr(); 
                    if s.es('='): 
                        s.i+=1; e2=s.tx(s.expr()); r.append(I+f'{s.tx(e)} = {e2};')
                    r.append(I+f'let {m}{n}{an} = {s.tx(e)};')
                else:
                    if s.es('{'): s.args('}') if not s.pide('{') else 0
                    r.append(I+f'let mut {n}{an} = {CERO.get(t,f"Auto::<{t[4:]}>::default()" if t.startswith("auto") else "Default::default()")};')
                if s.es(','): s.i+=1; continue
                break
            s.pide(';'); return r
        s.i=j
        e=s.expr(); a=s.tx(e)
        if s.v()[1] in('=','+=','-=','*=','/=','|=','<<='):
            o=s.n()[1]; cad=[a]
            while True:
                b=s.expr()
                if s.es('='): s.i+=1; cad.append(s.tx(b)); continue
                break
            r=[]; v=s.tx(b)
            for y in reversed(cad): r.append(I+f'{y} {o} {v};'); v=y
            s.pide(';'); return r
        s.pide(';') if s.es(';') else None
        a=re.sub(r'^/\*(\+\+|--)\*/(.*)$',lambda m:f'{m[2]} {m[1][0]}= 1',a)
        return [I+a+('' if a.startswith('if !') else ';')]
    def macro(s,x,r,ind):
        I='    '*ind; J='    '*(ind+1); a=[s.tx(y) for y in r]
        a=[re.sub(r'^v\.\w+\("(v_form\w+)"\)$',r'\1',y) if x.startswith('SET_') or x in SUELTAS else y for y in a]
        if x.endswith('_FIELD'): x=x[:-6]; J=I
        if x=='EDITOR_FORM': s.fase='campos'; return [I+f'if cmd.EDITOR_FORM({a[0] if a[0][0]==chr(34) else "&"+a[0]}, {"None" if a[1]=="None" else f"Some({a[1]})"})? {{']
        if x in FORMA:
            v=a[0]
            if x in('CHOICE_ENUM','OPTIONMENU_ENUM'): s.campos.append((a[1],x)); return [J+f'cmd.{x}(&{a[0]}::E, "{a[1]}", {a[2]}, {a[3]})?;']
            if x in('HEADING','COMMENT','CAPTION','OPTION'): return [J+f'cmd.{x}({a[0]}){"" if x=="OPTION" else "?"};']
            if x in('MUTABLE_COMMENT','MUTABLE_CAPTION'): return [J+f'cmd.{x}("{a[0]}", {a[1]})?;']
            s.campos.append((v,x)); q=[y if y[0]==chr(34) or not y.startswith('cat!') else '&'+y for y in a[1:]]
            return [J+f'cmd.{x}("{v}", {", ".join(q)})?;']
        if x=='EDITOR_OK': s.fase='ok'; return [J+'cmd.EDITOR_OK();',I+'}',I+'if e.menu() {']
        if x.startswith('SET_'): 
            if x=='SET_ENUM': return [J+f'cmd.SET_ENUM("{a[0]}", &{a[1]}::E, {a[2]});']
            b=a[1] if a[1][0]==chr(34) or x!='SET_STRING' else '&'+a[1].lstrip('&'); return [J+f'cmd.{x}("{a[0]}", {b});']
        if x in('EDITOR_DO','EDITOR_DO_ALTERNATIVE'):
            alt=f'cb!({a[0]})' if a else 'None'
            c=[(n,t) for n,t in s.campos]
            r=[J+'return cmd.EDITOR_DO();',I+'}',I+f'let v = cmd.EDITOR_LEE(e)?;' if not a else I+f'let Some(v) = cmd.EDITOR_LEE_O(e, {alt})? else {{ return Ok(()) }};']
            return r+[I+f'let mut {n} = v.{TIPOCAMPO.get(t,"texto")}("{n}");' for n,t in c]
        if x=='CONVERT_DATA_TO_ONE_END' or x=='CREATE_ONE_END': return [I+f'cmd.CONVERT_DATA_TO_ONE_END(result, {s.cat(r)})?;']
        if x.endswith('_REAL_END') or x.endswith('_INTEGER_END'): return [I+f'cmd.{"FOR_REAL" if "REAL" in x else "FOR_INTEGER"}(result, {s.cat(r)});']
        if x.endswith('FOR_STRING_END'): return [I+'cmd.FOR_STRING(&result);']
        if x in('INFO_DATA_END','INFO_EDITOR_END'): return [I+'cmd.INFO_END();']
        if x=='MODIFY_DATA': return [I+f'Editor_save(me.boss(), {a[0]});']
        if x=='MODIFY_DATA_END': return [I+'Editor_broadcastDataChanged(me.boss());']
        if x=='HELP': return [I+f'Melder_help({a[0]});']
        if x.startswith('EDITOR_FORM_SAVE') or x.startswith('EDITOR_FORM_READ') or x.startswith('EDITOR_DO_'): return [I+f'/*REVISAR {x} {a}*/']
        return []
MADRES={}
for c in 'sys fon foned dwtools gram EEG artsynth stat LPC'.split():
    for h in (F/c).glob('*.h'):
        for m in re.finditer(r'(?m)^Thing_define \((\w+), (\w+)\)',h.read_text(encoding='utf8')): MADRES[m[1]]=m[2]
def limpia(s):
    s=s.replace("const enum ","const ")
    s=re.sub(r'\[\[maybe_unused\]\]','',s)
    r=[];pila=[]   # las ramas que no son de Windows
    for l in s.split('\n'):
        m=re.match(r'\s*#\s*(ifdef|ifndef|if|elif|else|endif)\b(.*)',l)
        if m:
            d,c=m[1],m[2]; no=any(x in c for x in('cocoa','gtk','macintosh','UNIX','linux')) and '!' not in c or c.strip()=='0'; no=no or 'NOTDEF' in c
            if d in('if','ifdef'): pila.append([not no,not no])
            elif d=='ifndef': pila.append([True,True])
            elif d=='elif': pila[-1]=[not pila[-1][1] and not no,pila[-1][1] or not no]
            elif d=='else': pila[-1][0]=not pila[-1][1]
            else: pila.pop()
            r.append('')
        else: r.append(l if all(x[0] for x in pila) or l.startswith('#') else '')
    s='\n'.join(r)
    return s
def main():
    f=sys.argv[1]; s=limpia((F/f).read_text(encoding='utf8'))
    s=re.sub(r'(?ms)^#define .*?[^\\]$\n','',s); s=re.sub(r'(?m)^\s*#.*$','',s); s=re.sub(r'(?s)/\*.*?\*/','',s)   # también los trozos obsoletos
    cab=re.compile(r'(?m)^(?:static )?(?:inline )?([\w:]+(?: ?[*&])?) ?\*?\s*(?:struct(\w+) :: )?(\w+) \(((?:[^()]|\([^()]*\))*)\)(?: const)?(?: noexcept)?(?: override)?\s*\{')
    fs=[]
    for m in cab.finditer(s):
        n=1;j=m.end()
        for t in tok.finditer(s,j):
            if t.lastgroup=='op': n+=(t['op']=='{')-(t['op']=='}')
            if n==0: break
        fs.append((m[1],m[2],m[3],m[4],s[j:t.start()]))
    R=set(l.strip() for l in (aqui/'generar/fallan.txt').read_text().split()) if (aqui/'generar/fallan.txt').exists() else set()
    for _ in range(4):
        antes=len(R); sal=[]
        for ret,cl,n,ps,cu in fs:
            p=P(tokens(cu),R); 
            try:
                b=[]
                while p.i<len(p.t): b+=p.sent(1)
            except (SyntaxError,IndexError) as e: b=[f'    /*REVISAR {n}: {e}*/']; print('!!',n,e,file=sys.stderr)
            ed='EDITOR_ARGS' in ps
            if not cl and (p.throws and not ed): R.add(n)
            falla=ed or n in R and not cl or cl and n in virt and (virt[n][1] or '').startswith('R<')
            t='\n'.join(b).replace(', @v)',', v)' if cl and n in virt else ', &v)')
            t=re.sub(r'return@⟦(.*?)⟧',lambda m:f'return Ok({m[1]});' if falla else f'return {m[1]};',t).replace('return@;','return Ok(());' if falla else 'return;')
            quien=ps.split(',')[0].split()
            if ed: c=f'fn {n}(mut me: {quien[0]}, cmd: EditorCommand, e: Envio) -> R<()> {{'
            elif cl and n in virt:
                a=''.join(', '+y for y in virt[n][0]); c=f'fn {n}(&self, dg: DataGui{a})'+(f' -> {virt[n][1]}' if virt[n][1] else '')+f' {{ let mut me: {cl} = dg.como();'
            else:
                q=[]
                for y in re.split(r',',ps):
                    y=re.sub(r'/\*.*?\*/','',y).replace('const ','').strip()
                    if not y: continue
                    m=re.match(r'(\w+)\s*([*&]?)\s*(\w+)',y)
                    if not m: q.append('_: '+y); continue
                    T='i32' if re.match(r'k[A-Z]',m[1]) else '&GuiDrawingArea_MouseEvent' if m[1]=='GuiDrawingArea_MouseEvent' else TIPOS.get(m[1],f'Auto<{m[1][4:]}>' if m[1].startswith('auto') else m[1]); q.append((f'{m[3]}: &mut {T}' if m[2] else f'{"" if T[0]=="&" else "mut "}{m[3]}: {T}'))
                T='i32' if re.match(r'k[A-Z]',ret) else TIPOS.get(ret,f'Auto<{ret[4:]}>' if ret.startswith('auto') else ret); T='String' if T=='&str' else T
                if falla: T=f'R<{T}>'
                c=f'{"pub " if not cl and "static "+ret+" "+n not in s else ""}fn {n}({", ".join(q)})'+('' if T=='()' else f' -> {T}')+' {'
                if cl: c=f'/*{cl}*/ '+c
            fin='    Ok(())\n' if falla and not (t.rstrip().rsplit('\n',1)[-1].strip().startswith('return ')) else ''
            t=re.sub(r'(?m)^    return (.*);$(?![\s\S])',r'    \1',t.rstrip())
            sal.append((cl if cl and n in virt else None,c+'\n'+t+'\n'+fin+'}'))
        if len(R)==antes: break
    out=[]
    for cl,x in sal:
        if not cl: out.append(x)
    for cl in dict.fromkeys(c for c,_ in sal if c):
        out.append(f'pub struct clase{cl}; pub const c{cl}: clase{cl} = clase{cl};\nimpl Clase for clase{cl} {{\n    fn nombre(&self) -> &\'static str {{ "{cl}" }}\n    fn madre(&self) -> &\'static dyn Clase {{ &c{MADRES.get(cl)} }}\n'+'\n'.join('    '+x.replace('\n','\n    ') for c,x in sal if c==cl)+'\n}')
    t='\n'.join(out)
    t=re.sub(r'soundOrLongSound\(\)','sound()',t); t=re.sub(r'kGraphics_font::',r'kGraphics_font_',t); t=re.sub(r'(?<![\w:])MelderColour\(','colour(',t); t=re.sub(r'(/|\*) me\.(iI\("\w+"\))',r'\1 me.\2 as f64',t)
    t=re.sub(r'mut optionalInterpreter: Interpreter','cmd: EditorCommand',t).replace('optionalInterpreter)','cmd)')
    t=re.sub(r'(?ms)^( *)DataGui_openPraatPicture\((\w+)\);\n(.*?)^ *DataGui_closePraatPicture\(\w+\);',lambda m:f'{m[1]}DataGui_pinta({m[2]}, |g| {{\n'+re.sub(r'(?m)^(?=.)','    ',re.sub(r'&?\w+\.pictureGraphics\(\)','g',m[3])).replace('FunctionArea_garnishPicture(me)','FunctionArea_garnishPicture(me, g)')+f'{m[1]}    Ok(())\n{m[1]}}})?;',t)
    t=re.sub(r'''(?m)^ *(?:me\.\w+\n)?/\*REVISAR EDITOR_FORM_SAVE \['(.*?)', '(.*?)'\]\*/\n((?:.*\n)*?) *Melder_sprint\(defaultName, 300, (.*)\);\n *(?:/\*REVISAR EDITOR_DO_SAVE \[\]\*/)''',lambda m:f'{m[3]}    let Some(file) = cmd.EDITOR_SAVE(e, {m[1]}, {m[2] if m[2]=="None" else f"Some({m[2]})"}, || cat!({m[4]}))? else {{ return Ok(()) }};',t)
    por={}
    for n in sorted(USADAS):
        if USO.get(n) and re.search(r'\b'+n+r'\(',t): por.setdefault(USO[n],[]).append(n)
    c=[n for n in sorted(CTES) if re.search(r'\b'+n+r'\b',t) and n[0]!='k' and n not in USADAS]
    por.setdefault('praat_ordenes::fon',[]).extend(c)
    print(''.join(f'use {k}::{{{", ".join(v)}}};\n' for k,v in por.items())+t)
main()
