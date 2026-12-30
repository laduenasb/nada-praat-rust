"""Praat 7.0.04 dwtools/praat_David_init.cpp (David Weenink, Paul Boersma).
GPL-3.0-or-later. Sólo Info. Ejecutar tras cargo build --release --offline --example consulta.
"""
import os, subprocess, sys
from pathlib import Path
base = Path(__file__).resolve().parents[1]
exe = base.parents[3]/'Praat.exe'
rust = Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/consulta.exe'
tmp = Path('D:/Nada-pruebas/astra-voz')

def praat(nombre, texto):
    guion = tmp/(nombre+'.praat')
    guion.write_text(texto, encoding='utf8', newline='\n')
    p = subprocess.run([exe,'--run','--utf8','--no-pref-files',guion],
                       capture_output=True,timeout=60)
    if p.returncode:
        raise RuntimeError(p.returncode,p.stderr.decode('utf8','replace'))
    return p.stdout.decode('utf-8-sig').replace('\r\n','\n')

def consulta(entrada):
    return subprocess.check_output([rust],input=entrada.encode(),timeout=60).decode().splitlines()

def comparar(nombre,a,b):
    from itertools import zip_longest
    errores = [(i,x,y) for i,(x,y) in enumerate(zip_longest(a,b),1) if x!=y]
    print(nombre,len(a),len(b),'diferencias',len(errores),errores[:6])
    return len(errores)

def tabla(tipo,orden,columnas):
    script=f'''Tabulate SpeechSynthesizer {orden} properties
n = Get number of rows
for i to n
'''
    for j,c in enumerate(columnas):
        script+=f'    x{j}$ = Get value: i, "{c}"\n'
    script+='    appendInfoLine: '+', tab$, '.join(f'x{j}$' for j in range(len(columnas)))+'\nendfor\n'
    filas=praat(tipo,script).splitlines()
    return filas,comparar(tipo,filas,consulta(tipo+'\n'))

def crear(casos):
    script=''
    entrada=''
    for idioma,voz,params in casos:
        script+=f'Create SpeechSynthesizer: "{idioma}", "{voz}"\n'
        entrada+=f'crear\t{idioma}\t{voz}'
        if params:
            formato,hz,pausa,tono,rango,ppm,cod,est=params
            entrada+='\t'+'\t'.join(map(str,params))
            script+=f'''Set text input settings: "{["text only","phoneme codes only","mixed with tags"][formato-1]}", "Kirshenbaum_espeak"
Speech output settings: {hz}, {pausa}, {tono}, {rango}, {ppm}, "{["Kirshenbaum_espeak","IPA"][cod-1]}"
Estimate speech rate from speech: {est}
'''
        entrada+='\n'
        script+='''s$ = Info
appendInfoLine: mid$ (s$, index (s$, "Language: "), length (s$))
Remove
'''
    lineas=praat('crear',script).replace('\n\n','\n').splitlines()
    return comparar('crear',lineas,consulta(entrada))

if __name__=='__main__':
    idiomas,a=tabla('idiomas','language',['language name','ISO 639 family/language code','(internal index)'])
    voces,b=tabla('voces','voice',['voice name','gender','age','variant','(internal name)','(internal index)'])
    casos=[(i.split('\t')[0], 'Female1',None) for i in idiomas]
    casos+=[('Spanish (Spain)',v.split('\t')[0],None) for v in voces]
    casos+=[(i,v,None) for i,v in [('Default','default'),('English','f5'),('en','female1'),('roa/es','f2'),('es','f3'),('english (Great Britain)','f4')]]
    casos+=[('es','f1',p) for p in [(1,8000,-1,0.5,0,1,1,0),(2,96000,5,2,2,900,2,1),(3,22050,0.03,1.25,0.25,202.5,2,0)]]
    print(len(casos),'creaciones')
    sys.exit(bool(a+b+crear(casos)))
