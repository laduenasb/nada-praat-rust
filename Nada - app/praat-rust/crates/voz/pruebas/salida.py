"""Praat dwtools/SpeechSynthesizer.cpp, David Weenink, Paul Boersma. GPL-3.0-or-later.
Contrasta por separado la conversión de PCM y la unión de etiquetas.
Los datos de entrada de ambas funciones proceden del original.
"""
from comparar import praat,rust
import struct,subprocess,sys
casos=[
 ('en','Female1','Hello world.',175,1,1,0.01,'IPA'),
 ('es','Male1','Hola mundo.',175,1,1,0.01,'IPA'),
 ('en','Male2',"[[h@l'oU]]",450,2,2,0,'Kirshenbaum_espeak'),
 ('es','Female3',"[['ola]]",80,0.5,0,0.2,'Kirshenbaum_espeak'),
 ('fr','Female2','Bonjour !',300,0.8,0.7,0.1,'IPA'),
 ('de','Male3','Guten Tag.',130,1.2,1,0,'IPA'),
 ('es','Female4','Hola <break time=""100ms""/> tú.',210,1,1,0.01,'IPA'),
 ('en','Female5','<emphasis>One</emphasis> two.',165,1,1,0.05,'IPA'),
]
def caso(i,tg):
    idioma,voz,texto,ppm,tono,rango,pausa,codigo=casos[i]
    s=f'''Create SpeechSynthesizer: "{idioma}", "{voz}"
Speech output settings: 22050, {pausa}, {tono}, {rango}, {ppm}, "{codigo}"
p$ = Get phonemes from text: "{texto}"
q$ = Get phonemes from text (space-separated): "{texto}"
appendInfoLine: p$, tab$, q$
To Sound: "{texto}", {int(tg)}
sonido = selected ("Sound")
'''
    if tg:
        s+='''selectObject: selected ("TextGrid")
n = Get number of intervals: 4
for j to n
    t$ = Get label of interval: 4, j
    appendInfo: tab$, t$
endfor
appendInfoLine: ""
'''
    s+='''selectObject: sonido
dx = Get sampling period
x1 = Get time from sample number: 1
xmax = Get end time
appendInfoLine: dx, tab$, x1, tab$, xmax
n = Get number of samples
for j to n
    appendInfoLine: object[sonido, 1, j]
endfor
'''
    filas=praat(f'salida{i}_{int(tg)}',s).splitlines()
    esperado=filas.pop(0)
    etiquetas=filas.pop(0) if tg else ''
    numeros=list(map(float,filas.pop(0).split()+filas))
    pcm=[x*32768 for x in numeros[3:]]
    assert all(x.is_integer() and -32768<=x<32768 for x in pcm)
    entrada='pcm\t'+'\t'.join(str(int(x)) for x in pcm)+'\n'
    if tg:
        entrada+='tg'+etiquetas+'\n'
    resultado=subprocess.check_output([rust.with_name('salida.exe')],input=entrada.encode()).decode().splitlines()
    bits=[struct.pack('>d',x).hex() for x in numeros]
    observado=resultado[0].split()
    assert len(bits)==len(observado)
    diferentes=sum(x!=y for x,y in zip(bits[3:],observado[3:]))
    errores=sum(x!=y for x,y in zip(bits[:3],observado[:3]))
    cadenas=0
    if tg:
        cadenas=sum(x!=y for x,y in zip(esperado.split('\t'),resultado[1].split('\t'),strict=True))
        if cadenas: print(repr(esperado),repr(resultado[1]))
    print(i,idioma,tg,len(pcm),diferentes,errores,cadenas)
    return diferentes+errores+cadenas

if __name__=='__main__':
    indices=list(map(int,sys.argv[1:])) or range(len(casos))
    sys.exit(bool(sum(caso(i,tg) for i in indices for tg in [False,True])))
