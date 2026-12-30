"""python mide.py nada8.json ... : distancia de cada fase a lo humano, y ¿cada nota de cada raga tiene forma propia en cada fase?"""
import json,sys,numpy as np,collections
rng=np.random.default_rng(3)
NO=dict(na=['llega desde (c)','distancia de llegada','tarda en asentarse (s)','se pasa (c)','velocidad de llegada'],so=['duracion','deriva (c/s)','movimiento','amplitud','cruces/s','agitacion crece','centro'],di=['cae hacia (c)','distancia de caida','100 ms antes','velocidad de salida','acaba frase','pausa'])
R=[u for u in json.load(open('real.json')) if not u['dhr'] and len(u['F'])>=20]
f=lambda L:np.array(L,float)
def vec(u,k):
    X=f([[np.nan if x is None else x for x in n[k]] for n in u['F']]); return np.r_[np.nanmedian(X,0),np.nanpercentile(X,75,0)-np.nanpercentile(X,25,0)]
def dist(V,ref): m,s=np.nanmedian(ref,0),np.nanstd(ref,0)+1e-9; z=np.clip((V-m)/s,-5,5); return z,np.sqrt(np.nanmean(z**2,1))
FA=dict(na='NACER',so='SOSTENER',di='DISOLVER')
for k in FA:
    r=np.array([vec(u,k) for u in R]); G=np.array([u['gr'] for u in R]); su=np.concatenate([dist(r[G==g],r[G!=g])[1] for g in set(G)])
    print(f"\n{FA[k]}: humanos entre si {su.mean():.2f}",end='')
    for a in sys.argv[1:]:
        n=np.array([vec(u,k) for u in json.load(open(a)) if len(u['F'])>=8]); z,d=dist(n,r); print(f" | {a} {d.mean():.2f}",end='')
        o=np.argsort(-np.abs(np.nanmean(z,0)))[:5]; det=[f"   {(['','variedad de: '][i//len(NO[k])]+NO[k][i%len(NO[k])]):42} Nada {np.nanmean(n[:,i]):7.2f}  real {np.nanmean(r[:,i]):7.2f}  z {np.nanmean(z[:,i]):+.1f}" for i in o]
    print(); print('\n'.join(det))
# firma: predecir la forma de la nota (raga, grado) con OTRO video del mismo raga, frente a usar el mismo grado en otros ragas
print('\n¿Forma propia del raga? correlacion entre dos videos del mismo raga (otro interprete) y entre ragas distintos, misma nota')
V={}
for i,u in enumerate(R):
    c=collections.defaultdict(list)
    for n in u['F']: c[n['s']%12].append(n)
    for g,L in c.items():
        if len(L)>=5: V[(i,g)]={k:np.nanmedian(f([[np.nan if x is None else x for x in n[k]] for n in L]),0) for k in FA}
for k in FA:
    ks=list(V); A=np.array([V[q][k] for q in ks]); g=np.array([q[1] for q in ks]); A=(A-np.nanmean(A,0))/np.nanstd(A,0); A=np.nan_to_num(A); B=A.copy()
    for x in set(g): B[g==x]-=B[g==x].mean(0)      # quita lo que es propio del grado
    I=np.array([q[0] for q in ks]); rg=np.array([R[i]['raga'] for i in I]); ga=np.array([R[i]['gr'] for i in I])
    for x in set(ga): B[ga==x]-=B[ga==x].mean(0)   # y lo propio del interprete
    P=[(a,b) for a in range(len(ks)) for b in range(a+1,len(ks)) if g[a]==g[b] and ga[a]!=ga[b] and I[a]!=I[b]]; P=np.array(P); mis=rg[P[:,0]]==rg[P[:,1]]
    s=(B[P[:,0]]*B[P[:,1]]).mean(1); ob=s[mis].mean()-s[~mis].mean(); U=sorted(set(I)); pr=[]
    for _ in range(1000):
        pe=dict(zip(U,rng.permutation([R[i]['raga'] for i in U]))); q=np.array([pe[i] for i in I]); m=q[P[:,0]]==q[P[:,1]]; pr.append(s[m].mean()-s[~m].mean())
    print(f"  {FA[k]:9} mismo raga {s[mis].mean():+.3f}  otro raga {s[~mis].mean():+.3f}  dif {ob:+.3f}  p={np.mean(np.array(pr)>=ob):.3f}  (pares {mis.sum()})")
