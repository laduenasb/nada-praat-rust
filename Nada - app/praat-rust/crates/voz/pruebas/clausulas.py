"""Praat 7.0.04 SpeechSynthesizer.cpp y ssml.cpp. David Weenink, Paul Boersma,
Jonathan Duddington, Reece H. Dunn y Juho Hiltunen. GPL-3.0-or-later."""
from eventos import extraer,rust,praat
from itertools import zip_longest
import struct, subprocess, sys

ppm=int(sys.argv[1])
idioma=sys.argv[2]
voz={80:'Male1',175:'Female1',350:'Male2',450:'Female2'}[ppm]
casos=['[[s]], [[p]]','[[s]]. [[p]]','[[s]]; [[f]]! [[k]]','[[s]]!',
       '[[s]] <break/> [[p]]', "[[s]] <break time='250ms'/> [[p]]",
       '[[s]] <br> [[p]]', "[[t]] <break strength='strong'/> [[f]]"]
nombre='clausulas'+idioma+str(ppm)
errores=eventos=intervalos=muestras=0
def normalizar(lineas):
    j=next(i for i,x in enumerate(lineas) if x.startswith('#'))
    for i in range(j+1,len(lineas)):
        k,a,b,t=lineas[i].split('\t')
        lineas[i]=(k,float(a).hex(),float(b).hex(),t)
    return j-2,len(lineas)-j-1

for texto in casos:
    for modo in ('IPA','Kirshenbaum_espeak'):
        original=extraer(nombre,(idioma,voz,texto,ppm,1,1,0.01,modo),True).splitlines()
        original[:1]=original[0].split('\t')
        salida=subprocess.check_output([rust.with_name('marcas.exe'),idioma,voz,texto,'0.01',str(ppm),modo],timeout=60).decode().splitlines()
        n,m=normalizar(original)
        normalizar(salida)
        eventos+=n
        intervalos+=m
        dif=[(x,y) for x,y in zip_longest(original,salida) if x!=y]
        if dif:
            print(texto,modo,len(dif),dif[:3])
            errores+=1
    for tg in ('0','1'):
        script=f'''Create SpeechSynthesizer: "{idioma}", "{voz}"
Speech output settings: 22050, 0.01, 1, 1, {ppm}, "Kirshenbaum_espeak"
To Sound: "{texto}", {tg}
s = selected ("Sound")
selectObject: s
n = Get number of samples
for j to n
    appendInfoLine: object[s, 1, j]
endfor
'''
        original=[struct.pack('>d',float(x)).hex() for x in praat(nombre,script).split()]
        nuevo=subprocess.check_output([rust.with_name('remuestrear.exe'),idioma,voz,'22050',texto,tg,str(ppm)],timeout=60).decode().split()[3:]
        dif=[(i,x,y) for i,(x,y) in enumerate(zip_longest(original,nuevo)) if x!=y]
        muestras+=len(original)
        if dif:
            errores+=1
            print(texto,tg,len(original),len(nuevo),len(dif),dif[:1])
print(idioma,ppm,len(casos)*2,eventos,intervalos,muestras,errores)
sys.exit(bool(errores))
