# territorio separado: clase de nota (sin octava) y registro (altura mediana por minuto); 5 minutos frente a 1
import sys,numpy as np
from terr import H
for g in sys.argv[1:]:
    A={1:[],5:[]};B={1:[],5:[]};C={1:[],5:[]};M=[]
    for w in g.split('=')[-1].split(','):
        h=[];o=[];m=[]
        for n in w.split('+'):
            z=np.load(f'c/{n}.npz');c,v=z['c'],z['v']
            for i in range(0,len(c)-5999,6000):
                x=c[i:i+6000][v[i:i+6000]];ok=len(x)>600
                s=np.round(x/100).astype(int);h.append(np.bincount(s%12,minlength=12)/len(x) if ok else None);o.append(np.bincount(np.clip((s+18)//12,0,5),minlength=6)/len(x) if ok else None);m.append(np.median(x) if ok else np.nan)
        for k in(1,5):
            for Q,R in((h,A),(o,B)):
                R[k]+=[H((a+b)/2)-(H(a)+H(b))/2 for a,b in zip(Q,Q[k:]) if a is not None and b is not None]
            C[k]+=[abs(a-b)for a,b in zip(m,m[k:])if a==a and b==b]
        M+=[np.nanstd(m)]
    f=lambda D:'%.3f -> %.3f'%(np.mean(D[1]),np.mean(D[5]));print(g.split('=')[0][:9].ljust(9),'clase',f(A),'| octava',f(B),'| mediana(c) %.0f -> %.0f'%(np.mean(C[1]),np.mean(C[5])),'| sd registro %.0f'%np.mean(M))
