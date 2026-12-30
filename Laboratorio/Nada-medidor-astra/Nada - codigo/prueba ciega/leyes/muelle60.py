# prueba de Astra: ajustar con el primer 60 % (en recorrido temporal) y predecir el resto
import sys,numpy as np
from muelle import *
def pred(q):
    n=len(q);k=max(6,int(n*.6));t=np.arange(n)/100;r={}
    for m,f in M.items():
        Y=f((t[None,None]-S0[None,:,None])/Ts[:,None,None]);a=Y[:,:,:k];ym=a.mean(2,keepdims=True);qm=q[:k].mean();cv=((a-ym)*(q[:k]-qm)).sum(2);vv=((a-ym)**2).sum(2)+1e-6;A=np.clip(cv/vv,.5,2);res=((ym+0*a-ym)**2).sum(2);e=((A[...,None]*(a-ym)+qm-q[:k])**2).sum(2);i=np.unravel_index(e.argmin(),e.shape);y=A[i]*(Y[i]-ym[i])+qm;r[m]=np.sqrt(((y[k:]-q[k:])**2).mean())*100
    return r
for g in sys.argv[1:]:
    G=sum([glis(x)for x in g.split('=')[-1].split('+')],[]);R=np.random.default_rng(2);G=[G[i]for i in R.permutation(len(G))[:200]];X=[pred(q)for _,q,_ in G];K=list(M);X=np.array([[a[k]for k in K]for a in X]);w=X.argmin(1);print(g.split('=')[0][:9].ljust(9),' '.join(f'{k}:{np.median(X[:,i]):.0f}/{100*(w==i).mean():.0f}%'for i,k in enumerate(K)))
