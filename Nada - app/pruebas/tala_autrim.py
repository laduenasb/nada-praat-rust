"""Comprueba que las rayas leídas de los vídeos cumplen el tala de la ficha: divisiones entre sam y regularidad del ciclo."""
import json, sys
from collections import Counter
from pathlib import Path
import numpy as np
sys.stdout.reconfigure(encoding='utf-8')
R=Path(__file__).resolve().parents[2]; A=json.loads((R/'Nada - app/ui/autrim.json').read_text(encoding='utf-8-sig'))
DIV={'Tintal':3,'Tilvada':3,'Ektal':5,'Jhaptal':3,'Rupak':2,'Jhumra':3,'Chautal':5,'Dhamar':3,'Sultal':4,'Keherva':1,'Dadra':1,'Ada Chautal':6}; G={}; raros=[]
for f in sorted((R/'Laboratorio/Nada-ragas/traza-autrim').glob('*.json')):
    t=json.loads(f.read_text(encoding='utf8')); s=t['sam']; tal=A[t['archivo']]['tal'] or 'sin tala'; k=next((x for x in sorted(DIV,key=len,reverse=True) if x.lower() in tal.lower()),tal)
    if len(s)<3: raros.append((f.stem,tal,len(s))); continue
    d=np.diff(s); m=np.median(d); o=t['khali']+t['vibhag']; c=[sum(a+.02<x<b-.02 for x in o) for a,b in zip(s,s[1:]) if b-a<1.3*m]; G.setdefault((k,'rápido' if 'fast' in tal or 'medium' in tal else 'lento'),[]).append((f.stem,Counter(c),float(np.mean(np.abs(d-m)<.12*m)),float(m)))
for (k,v),l in sorted(G.items()):
    c=sum((x[1] for x in l),Counter()); print(f'{k:14s} {v:7s} vídeos {len(l):3d} ciclos {sum(c.values()):5d} divisiones {dict(c.most_common(4))} esperadas {DIV.get(k,"?")} · ciclo regular {100*np.mean([x[2] for x in l]):.0f} %')
print('sin ciclo suficiente:',raros)
