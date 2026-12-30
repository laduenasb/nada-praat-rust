# memoria de la fuerza y de la altura entre golpes, quitando la deriva (media movil de W s)
import sys,numpy as np
from formas import carga,golpes,SR,H
def serie(s):
    R=[]
    for q in s.split(','):
        f,p,z=q.rsplit(':',2);x=carga(f,float(p),float(z))
        for a in range(0,len(x)-50*SR,52*SR if 'h/' in f else 52*SR):
            y=x[a:a+52*SR];on,T,E,C=golpes(y);P=np.array([T[i:i+8].max() for i in on]);R.append((np.array(on)*H/SR,P))
    return R
def ac(R,W,mez=False,lag=np.array([.2,.4,.6,.8,1.,1.5,2,2.5,3,4,5,6])):
    rg=np.random.default_rng(3);S=[[] for _ in lag];tot=[]
    for t,P in R:
        if mez:P=rg.permutation(P)
        if W:P=P-np.array([P[np.abs(t-u)<W/2].mean() for u in t])
        else:P=P-P.mean()
        tot.append(np.mean(P**2))
        for j,l in enumerate(lag):
            d=np.abs(t[None]-t[:,None]-l)<.1;S[j].append((P[:,None]*P[None])[d].mean()/np.mean(P**2) if d.sum()>10 else np.nan)
    return np.nanmean(np.array(S),1),np.sqrt(np.mean(tot))
print('retardo s        .2   .4   .6   .8    1  1.5    2  2.5    3    4    5    6   | sd dB')
for a in sys.argv[1:]:
    n,s=a.split('=');R=serie(s)
    for W in(0,8):
        r,sd=ac(R,W);print('%-6s W=%d '%(n,W),*['%4.2f'%q for q in r],'| %.1f'%sd)
