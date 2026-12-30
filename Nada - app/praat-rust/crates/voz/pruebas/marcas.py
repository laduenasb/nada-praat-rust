"""Praat 7.0.04, SpeechSynthesizer.cpp, David Weenink y Paul Boersma. GPL-3.0-or-later."""
from eventos import extraer,rust
from itertools import zip_longest
import subprocess,sys

def normalizar(lineas):
    j=next(i for i,x in enumerate(lineas) if x.startswith('#'))
    for i in range(j+1,len(lineas)):
        k,a,b,t=lineas[i].split('\t')
        lineas[i]=(k,float(a).hex(),float(b).hex(),t)
    return j-2,len(lineas)-j-1

ppm=int(sys.argv[1])
voz,pausa={175:('Female1',0.01),80:('Male1',0),350:('Male2',0.05),450:('Female2',0.2)}[ppm]
ev=intervalos=fallos=total=0
for idioma,lista in [('en','s f p t k S T st'),('es','s f x p t k T ps')]:
    varias=['st]] [[p','s]] [[f','k]] [[t','p]] [[s]] [[k'] if '--varias' in sys.argv else []
    largas='p: s: k: f: ps: t_st s_:k s_p sts:'.split() if '--largas' in sys.argv else []
    nasales=['m','n'] if '--nasales' in sys.argv else []
    for f in lista.split()+varias+largas+nasales:
        for modo in ['IPA','Kirshenbaum_espeak']:
            texto='[['+f+']]'
            datos=(idioma,voz,texto,ppm,1,1,pausa,modo)
            original=extraer('m'+str(ppm),datos,True).splitlines()
            original[:1]=original[0].split('\t')
            salida=subprocess.check_output([rust.with_name('marcas.exe'),idioma,voz,texto,str(pausa),str(ppm),modo],timeout=60).decode().splitlines()
            n,m=normalizar(original)
            normalizar(salida)
            ev+=n
            intervalos+=m
            dif=[(x,y) for x,y in zip_longest(original,salida) if x!=y]
            if dif:
                print(idioma,f,modo,len(dif),dif[:2])
                fallos+=1
            total+=1
print(ppm,total,ev,intervalos,fallos)
sys.exit(bool(fallos))
