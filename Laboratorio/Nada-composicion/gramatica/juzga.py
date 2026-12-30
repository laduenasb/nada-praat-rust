"""python juzga.py tr.json piezas.json · ¿a qué raga real se parecen las piezas de Nāda, según el modelo medido (peso + enlaces de 3 y solo el orden)?"""
import sys;from comun import *;from identifica import rasgos,suma,modelo,puntua
V=carga(sys.argv[1]);W=carga(sys.argv[2]);R=sorted({v['raga'] for v in V});X=[rasgos(frases(v,'N')) for v in V];fo=suma(X)
M={r:suma([x for x,v in zip(X,V) if v['raga']==r]) for r in R};Q={r:modelo(M[r],fo) for r in R};esc={v['raga']:v['escala'] for v in V}
D=collections.defaultdict(list)
for w in W:
    x=rasgos(frases(w,'N'));P={r:puntua(x,M[r],Q[r]) for r in R}
    for m in('peso + enlaces de 3','solo el orden (enlaces menos peso)'):
        o=sorted(R,key=lambda r:-P[r][m]);D[w['nada'],m].append((o.index(w['raga'])+1 if w['raga'] in o else None,o[0]))
for m in('peso + enlaces de 3','solo el orden (enlaces menos peso)'):
    print('\n'+m);t=[]
    for (r,q),L in D.items():
        if q!=m:continue
        t+=[a==1 for a,_ in L];print(f"  {r}: primero {sum(a==1 for a,_ in L)}/{len(L)}; puesto mediano {np.median([a for a,_ in L]):.0f}; el modelo dice "+', '.join(f'{k} {n}' for k,n in collections.Counter(b for _,b in L).most_common(3)))
    print(f'  total {sum(t)}/{len(t)} = {100*np.mean(t):.0f} %')
