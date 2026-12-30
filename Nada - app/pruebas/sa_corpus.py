"""Sa automático (busca_sa) en los vídeos frente al Sa que casa con la curva de AUTRIM. NADA_EXE=nada.exe python sa_corpus.py [--raga]"""
import csv, json, math, os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
sys.stdout.reconfigure(encoding='utf-8'); R=Path(__file__).resolve().parents[2]; P=R/'Laboratorio/Nada-ragas'; con='--raga' in sys.argv
A=json.loads((R/'Nada - app/ui/autrim.json').read_text(encoding='utf-8-sig')); L=[r for r in csv.DictReader((P/'contra-autrim-medidas.csv').open(encoding='utf-8-sig'))]
def f(r):
    with tempfile.TemporaryDirectory() as d:
        s=Path(d)/'s.json'; subprocess.run([os.environ['NADA_EXE'],'--sa',R/'Videos de ragas'/r['archivo'],s]+([A[r['archivo']]['scale']] if con else []),check=True); return json.loads(s.read_text())
with ThreadPoolExecutor(3) as t: C=list(t.map(f,L))
(P/('sa-auto-raga.json' if con else 'sa-auto.json')).write_text(json.dumps({r['archivo']:c for r,c in zip(L,C)}),encoding='utf8')
c=lambda r,s:1200*math.log2(s/float(r['sa_dibujo'])); U=[(r,q) for r,q in zip(L,C) if r['copia']=='False']; m=lambda x:abs((x+600)%1200-600)
print('con raga' if con else 'sin raga','· absoluto ≤50:',sum(abs(c(r,q[0][0]))<=50 for r,q in U),'· por clase:',sum(m(c(r,q[0][0]))<=50 for r,q in U),'· entre los dos primeros:',sum(min(m(c(r,z[0])) for z in q[:2])<=50 for r,q in U),'de',len(U))
print('fallos:',[(r['archivo'].split('/')[0],round(c(r,q[0][0])),'ventaja %.1f'%(q[0][1]-q[1][1])) for r,q in U if abs(c(r,q[0][0]))>50],'· avisos (ventaja<2):',sum(q[0][1]-q[1][1]<2 for r,q in U))
