"""Matched remeasurement on selected recordings. Do not modify original analysis."""
import json, subprocess, base64, csv, collections, os, struct
from pathlib import Path
root=Path(__file__).resolve().parents[2]
p=root/'Laboratorio/Nada-ragas'
items=json.loads((p/'catalogo.json').read_text(encoding='utf-8-sig'))['videos']
ejes=list(map(int,(p/'sa-eje.txt').read_text(encoding='utf-8-sig').split()))
out=p/'piloto'
out.mkdir(exist_ok=True)
rows=[]
for i in (1,67, next(j for j,x in enumerate(items,1) if x['archivo'].startswith('Bibhas/'))):
    v=items[i-1]
    for mode in ('auto','eje'):
        file=out/(mode+v['resultado'])
        subprocess.run([os.environ['NADA_EXE'],'--medir',root/'Videos de ragas'/v['archivo'],file,str(ejes[i-1]) if mode=='eje' else '-'],check=True)
        m=json.loads(file.read_bytes())
        assert not m.get('praat')
        old=json.loads((p/'medidas'/v['resultado']).read_bytes())
        states=base64.b64decode(m['e'])
        if mode=='auto':
            print('Mismos estados',i,old['e']==m['e'],flush=True)
        q=collections.Counter(states)
        def decode(k):
            return struct.unpack('<%dh'%len(states),base64.b64decode(m[k]))
        diff=[abs(a-b) for a,b,e in zip(decode('c'),decode('contraste_cents10' if 'contraste_cents10' in m else 'praat_cents10'),states) if e and min(a,b)>-32000]
        row=dict(archivo=v['archivo'],modo=mode,sa=m['sa'],cuadros=len(states),cobertura=round(m['suena'],2),
            firmes_pct=m['coinciden'],pares=len(diff),pares_hasta_35c_pct=round(100*sum(x<=350 for x in diff)/len(diff),2),
            rescatados=m['rescatadas'],sin_par=len(states)-q[0]-len(diff))
        print(row,flush=True)
        rows.append(row)
with (out/'comparacion.csv').open('w',encoding='utf-8-sig',newline='') as f:
    w=csv.DictWriter(f,fieldnames=rows[0]);w.writeheader();w.writerows(rows)
