"""Mide el corpus con el Sa que hace encajar la curva dibujada con el sonido (contra_autrim.py, columna sa_dibujo), sin tocar las medidas automáticas. Se puede cortar y seguir.
Uso: NADA_EXE=nada.exe python remedir.py [carpeta de salida] [--auto]"""
import csv, json, math, os, subprocess, sys, base64
from pathlib import Path
R=Path(__file__).resolve().parents[2]; P=R/'Laboratorio/Nada-ragas'; a=[x for x in sys.argv[1:] if x[0]!='-']; S=P/(a[0] if a else 'medidas-eje'); S.mkdir(exist_ok=True)
ej={r['archivo']:r['sa_dibujo'] for r in csv.DictReader((P/'contra-autrim-medidas.csv').open(encoding='utf-8-sig'))}
for v in json.loads((P/'catalogo.json').read_text(encoding='utf-8-sig'))['videos']:
    sa=ej.get(v['archivo'])
    if not sa and '--auto' not in sys.argv: print('sin Sa todavía',v['archivo'],flush=True); continue
    f=S/v['resultado']
    if f.exists(): continue
    t=S/('_'+v['resultado']); subprocess.run([os.environ['NADA_EXE'],'--medir',R/'Videos de ragas'/v['archivo'],t,R/'Praat.exe','-' if '--auto' in sys.argv else sa],check=True)
    m=json.loads(t.read_bytes())
    if m.get('error') or m.get('praat') or len(base64.b64decode(m['e']))!=m['n']: print('FALLO',v['archivo'],m.get('error') or m.get('praat'),flush=True); continue
    t.replace(f); print(v['resultado'],m['sa'],m['suena'],m['coinciden'],flush=True)
if '--auto' not in sys.argv:   # deja escrito de dónde sale el Sa y qué proponía la app sola
    au=json.loads((P/'sa-auto.json').read_text()) if (P/'sa-auto.json').exists() else {}   # sa_corpus.py
    nom={v['resultado']:v['archivo'] for v in json.loads((P/'catalogo.json').read_text(encoding='utf-8-sig'))['videos']}
    for f in S.glob('[0-9]*.json'):
        m=json.loads(f.read_bytes())
        m['sa_origen']='curva del vídeo de AUTRIM encajada con el sonido'; m['sa_auto']=round(au[nom[f.name]][0][0],2) if au else json.loads((P/'medidas'/f.name).read_bytes())['sa']
        if au:   # el Sa usado y, detrás, los otros que propone la app, para poder probarlos en «Raga y Sa»
            c=au[nom[f.name]]; d=lambda z:abs((1200*math.log2(z/m['sa'])+600)%1200-600); m['cand']=[[m['sa'],max([p for s,p in c if d(s)<=50],default=0.0)]]+[[s,p] for s,p in c if d(s)>50]
        f.write_text(json.dumps(m,separators=(',',':')),encoding='utf8')
