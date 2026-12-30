"""¿Qué reloj usan los tiempos de las fichas de AUTRIM: el del vídeo o el dibujado bajo la gráfica?
Cuenta cuántas marcas caen junto a un comienzo de frase de la curva dibujada, para cada desplazamiento."""
import base64, json, sys
from pathlib import Path
import numpy as np
sys.stdout.reconfigure(encoding='utf-8'); R=Path(__file__).resolve().parents[2]; A=json.loads((R/'Nada - app/ui/autrim.json').read_text(encoding='utf-8-sig')); O=[]; F=[]; SA=[]; por={}
for f in sorted((R/'Laboratorio/Nada-ragas/traza-autrim').glob('*.json')):
    t=json.loads(f.read_text(encoding='utf8')); a=A[t['archivo']]
    if a['duplicate']: continue
    v=np.frombuffer(base64.b64decode(t['c']),'<i2')>-32000; w=np.diff(np.r_[0,v.astype(int),0]); i,j=np.flatnonzero(w>0),np.flatnonzero(w<0)
    k=[0]+[q for q in range(1,len(i)) if i[q]-j[q-1]>60]; ini=i[k]/100; fin=np.r_[j[np.array(k[1:],int)-1],j[-1]]/100
    for c in [[x[0]-a.get('cabecera',0),x[1]-a.get('cabecera',0),x[2]] for x in a['cues']]:   # al reloj de la ficha
        if c[1]>c[0] and c[0]>5: O.append([(ini-c[0])[np.argmin(np.abs(ini-c[0]-s))] for s in np.arange(-2,7,.25)]); F.append([(fin-c[1])[np.argmin(np.abs(fin-c[1]-s))] for s in np.arange(-2,7,.25)]); por.setdefault(f.stem,[]).append(O[-1])
        if 'sam' in c[2] and t['sam']: s=np.array(t['sam']); SA.append([(s-c[0])[np.argmin(np.abs(s-c[0]-q))] for q in np.arange(-2,7,.25)])
S=np.arange(-2,7,.25)
for n,M in (('comienzos',O),('finales',F),('sam',SA)):
    M=np.array(M); p=[100*np.mean(np.abs(M[:,q]-s)<=.5) for q,s in enumerate(S)]; print(n,len(M),'% de marcas a ≤0,5 s según desplazamiento:',' '.join(f'{s:.2f}:{x:.0f}' for s,x in zip(S,p)),'→ mejor',S[int(np.argmax(p))])
b=[S[int(np.argmax([np.mean(np.abs(np.array(M)[:,q]-s)<=.6) for q,s in enumerate(S)]))] for M in por.values() if len(M)>=8]; print('por vídeo (≥8 marcas):',dict(zip(*[x.tolist() for x in np.unique(b,return_counts=True)])))
