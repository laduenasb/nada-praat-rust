"""¿Se distingue un tramo de 12 golpes? Clasificador entrenado sin la grabacion ni el raga que examina. 50 % = no se distingue. python distingue.py real[,real2] nada[,nada_b] [otra...]"""
import sys,glob,os,numpy as np
from audio import carga,prepara,notas,NOM
def lee(ds):
    o={}
    for d in ds.split(','):
        for f in sorted(glob.glob(d+'/*.wav')):
            k=os.path.basename(f)[:-4]; k={'d0b':'d0'}.get(k,k); X=np.array([np.r_[a,b,c] for _,a,b,c in notas(prepara(carga(f),7))],float); o.setdefault(k,[]).append(X)
    r={}
    for k,L in o.items(): r[k]=np.concatenate([np.array([np.r_[np.median(x[i:i+12],0),x[i:i+12].std(0)] for i in range(0,len(x)-11,6)]) for x in L if len(x)>=12])
    return r
def lda(P,N):  # medias y covarianza comun con freno; cada grabacion pesa lo mismo
    mu=lambda D:np.mean([x.mean(0) for x in D],0); X=np.concatenate([x for x in P+N]); s=X.std(0)+1e-9; W=np.mean([np.cov((x/s).T) for x in P+N if len(x)>2],0); return np.linalg.solve(W+1.*np.eye(len(s)),(mu(P)-mu(N))/s)/s
auc=lambda p,n:np.mean((p[:,None]>n[None])+.5*(p[:,None]==n[None]))
def prueba(R,N):  # R clase 1; se deja fuera una grabacion real y un raga cada vez
    o=[]
    for a in R:
        for b in N:
            P=[x for k,x in R.items() if k!=a]; Q=[x for k,x in N.items() if k!=b]
            if P and Q: w=lda(P,Q); o.append(auc(R[a]@w,N[b]@w))
    return o
R=lee(sys.argv[1]); print({k:len(v) for k,v in R.items()})
for d in sys.argv[2:]:
    o=prueba(R,lee(d)); print(f"{os.path.basename(d.split(',')[0]):8} real frente a Nada: {100*np.mean(o):.0f} % (de {100*min(o):.0f} a {100*max(o):.0f})")
ks=list(R); print('suelo: dos grabaciones reales frente a otras dos',[f"{100*np.mean(prueba({k:R[k] for k in p},{k:R[k] for k in ks if k not in p})):.0f} %" for p in ([ks[0],ks[1]],[ks[0],ks[2]],[ks[0],ks[3]])])
# suelo sin exigir generalizar: una real frente a otra, mitad y mitad
v=[]
for i in range(len(ks)):
    for j in range(i+1,len(ks)):
        a,b=R[ks[i]],R[ks[j]]; h=lambda x:(x[:len(x)//2-1],x[len(x)//2+1:]); w=lda([h(a)[0]],[h(b)[0]]); v.append(auc(h(a)[1]@w,h(b)[1]@w))
print('dos reales entre si, entrenando con ellas mismas: %.0f %%'%(100*np.mean(v)),[f'{100*x:.0f}' for x in v])
