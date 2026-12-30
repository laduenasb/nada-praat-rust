"""Praat 7.0.04 fon/Sound.cpp, Paul Boersma. GPL-3.0-or-later."""
from comparar import praat,rust,consulta
from itertools import zip_longest
import struct,subprocess,sys
hz=int(sys.argv[1])
total=errores=geometria=0
casos=[('en','Female1','s'),('es','Male1','ps'),('en','Female2','st'),('es','Male2','x')]
parte=sys.argv[2] if len(sys.argv)>2 else ''
if parte=='vocales':
    casos=[(lang,'Female1',c) for lang in ('en','es') for c in ('a','e','i','o','u',"'a","'e","'i","'o","'u")]
elif parte=='sonoras':
    casos=[(lang,'Female1',c) for lang in ('en','es') for c in ('b','d','v','z')]
    casos+=[(lang,'Female1','st') for lang in ('lb','hyw','ml')]
elif parte=='nasales':
    casos=[(lang,voz,c) for lang in ('en','es') for voz in ('Female1','Male1') for c in ('m','n')]
elif parte.startswith('lang'):
    idiomas=consulta('idiomas\n')
    assert len(idiomas)==137
    casos=[(x.split('\t')[0],'Female1','st') for x in idiomas[int(parte[4:])::5]]
elif parte:
    voces=consulta('voces\n')
    assert len(voces)==104
    casos=[('en',v.split('\t')[0],'st') for v in voces[int(parte)::4]]
for idioma,voz,codigo in casos:
    for tg in ['0','1']:
        texto='[['+codigo+']]'
        script=f'''Create SpeechSynthesizer: "{idioma}", "{voz}"
Speech output settings: {hz}, 0.01, 1, 1, 175, "Kirshenbaum_espeak"
To Sound: "{texto}", {tg}
s = selected ("Sound")
selectObject: s
dx = Get sampling period
x1 = Get time from sample number: 1
xmax = Get end time
appendInfoLine: dx, tab$, x1, tab$, xmax
n = Get number of samples
for j to n
    appendInfoLine: object[s, 1, j]
endfor
'''
        original=[struct.pack('>d',float(x)).hex() for x in praat('res'+str(hz)+parte,script).split()]
        proc=subprocess.run([rust.with_name('remuestrear.exe'),idioma,voz,str(hz),texto,tg],capture_output=True,timeout=60)
        if proc.returncode:
            print(idioma,voz,tg,proc.returncode,proc.stderr.decode('utf8','replace'))
            errores+=len(original)-3
            geometria+=3
            total+=len(original)-3
            continue
        nuevo=proc.stdout.decode().split()
        dif=[(i,x,y) for i,(x,y) in enumerate(zip_longest(original,nuevo)) if x!=y]
        if dif: print(idioma,voz,tg,len(dif),dif[:2])
        total+=len(original)-3
        geometria+=sum(i<3 for i,x,y in dif)
        errores+=sum(i>=3 for i,x,y in dif)
print(hz,parte,total,errores,geometria)
sys.exit(bool(errores+geometria))
