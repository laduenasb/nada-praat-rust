"""dwtools/SpeechSynthesizer.cpp, David Weenink y Paul Boersma. GPL-3.0-or-later."""
from salida import casos
from comparar import praat,rust
import subprocess,sys

def extraer(i,datos=None,completo=False):
    idioma,voz,texto,ppm,tono,rango,pausa,codigo=datos or casos[i]
    script=f'''Debug: 0, -2
Create SpeechSynthesizer: "{idioma}", "{voz}"
Speech output settings: 22050, {pausa}, {tono}, {rango}, {ppm}, "{codigo}"
p$ = Get phonemes from text: "{texto}"
q$ = Get phonemes from text (space-separated): "{texto}"
appendInfoLine: p$, tab$, q$
To Sound: "{texto}", 1
sonido = selected ("Sound")
tg = selected ("TextGrid")
selectObject: selected ("Table")
n = Get number of rows
for j to n
    tipo = Get value: j, "type"
    pos = Get value: j, "t-pos"
    ms = Get value: j, "a-pos"
    id$ = Get value: j, "id"
    appendInfoLine: tipo, tab$, pos, tab$, ms, tab$, id$
endfor
selectObject: sonido
m = Get number of samples
appendInfoLine: "#", m
selectObject: tg
for k to 4
    n = Get number of intervals: k
    for j to n
        a = Get start time of interval: k, j
        b = Get end time of interval: k, j
        t$ = Get label of interval: k, j
        appendInfoLine: k, tab$, a, tab$, b, tab$, t$
    endfor
endfor
'''
    if completo:
        script=script.replace('    appendInfoLine: tipo, tab$, pos, tab$, ms, tab$, id$','''    l = Get value: j, "length"
    m = Get value: j, "sample"
    u = Get value: j, "uniq"
    appendInfoLine: tipo, tab$, pos, tab$, l, tab$, ms, tab$, m, tab$, u, tab$, id$''')
    return praat(f'eventos{i}',script)
if __name__=='__main__':
    from itertools import zip_longest
    errores=0
    for i,datos in enumerate(casos):
        todas=extraer(i).splitlines()
        j=next(k for k,x in enumerate(todas) if x.startswith('#'))
        entrada='\n'.join([datos[2].replace('""','"')]+todas[1:j+1])+'\n'
        obtenido=subprocess.check_output([rust.with_name('eventos.exe')],input=entrada.encode()).decode().splitlines()
        def intervalo(s):
            if s is None:
                return None
            k,a,b,t=s.split('\t')
            return k,float(a).hex(),float(b).hex(),t
        dif=sum(a!=b for a,b in zip(todas[0].split('\t'),obtenido[0].split('\t'),strict=True))
        distintos=[(x,y) for x,y in zip_longest(todas[j+1:],obtenido[1:]) if intervalo(x)!=intervalo(y)]
        print(i,'eventos',j-1,'intervalos',len(todas)-j-1,'diferencias',dif,len(distintos),distintos[:2])
        errores+=dif+len(distintos)
    sys.exit(bool(errores))
