"""Praat 7.0.04 SpeechSynthesizer.cpp, David Weenink, Paul Boersma. GPL-3.0-or-later."""
from comparar import rust,praat
from itertools import zip_longest
import struct,subprocess,sys,time
idioma=sys.argv[1]
voz=sys.argv[2]
casos=['m','n','m','m','n']
guion=entrada=''
pruebas=[]
for tono,rango,ppm in [(1,1,175),(0.5,0,80),(2,2,450),(1.25,0.6,350)]:
    for codigo in casos:
        tg=len(pruebas)%2
        texto='[['+codigo+']]'
        pruebas.append((tono,rango,ppm,texto,tg))
        entrada+='\t'.join(map(str,(idioma,voz,tono,rango,ppm,texto,tg)))+'\n'
        guion+=f'''Create SpeechSynthesizer: "{idioma}", "{voz}"
Speech output settings: 22050, 0.01, {tono}, {rango}, {ppm}, "Kirshenbaum_espeak"
To Sound: "{texto}", {tg}
s = selected ("Sound")
selectObject: s
n = Get number of samples
appendInfoLine: "#", n
for j to n
    appendInfoLine: object[s, 1, j]
endfor
'''
if '--reloj' in sys.argv:
    time.sleep(1.01-time.time()%1)
inicio=int(time.time())
original=praat('serie'+idioma+voz,guion).split('#')[1:]
fin=int(time.time())
args=[rust.with_name('serie.exe')]
if '--reloj' in sys.argv:
    print('Segundos de Praat',inicio,fin)
    args.append(str(inicio))
nuevo=subprocess.check_output(args,input=entrada.encode(),timeout=60).decode().split('#')[1:]
errores=total=0
for caso,a,b in zip(pruebas,original,nuevo,strict=True):
    n,*x=a.split()
    m,*y=b.split()
    assert int(n)==len(x) and int(m)==len(y)
    x=[struct.pack('>d',float(v)).hex() for v in x]
    dif=[(i,p,q) for i,(p,q) in enumerate(zip_longest(x,y)) if p!=q]
    total+=len(x)
    if dif:
        print(caso,n,m,len(dif),dif[:1])
        errores+=1
print(idioma,voz,len(pruebas),total,errores)
sys.exit(bool(errores))
