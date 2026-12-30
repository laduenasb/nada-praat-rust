import sys,numpy as np
from leyes import *
for g in sys.argv[1:]:
    Q=[];W=[];Du=[];Db=[];St=[]
    for n in g.split('=')[-1].split('+'):
        z=np.load(f'c/{n}.npz');c,e,v=z['c'],z['e'],z['v'];d=20*np.log10(np.maximum(e,1e-3))
        for a,b in trozos(v):
            if b-a<80:continue
            x=c[a:b];M=mesetas(x)
            if not M:continue
            m=np.median(x[M[-1][0]:M[-1][1]]);t=x[M[-1][1]-1:]
            if len(t)<4 or len(t)>70:Q.append(0);continue
            q=t[-1]-m;Q.append(q);
            if q<-40:W.append(q);Du.append(len(t)/100);Db.append(d[b-3]-d[a+M[-1][1]-1]);St.append(t.min()-t[-1])
    Q=np.array(Q);W=np.array(W);print(g.split('=')[0][:9].ljust(9),'n',len(Q),'cae>40: %.0f%% sube>40: %.0f%%'%(100*(Q<-40).mean(),100*(Q>40).mean()),'| caída p25/50/75',np.percentile(W,[75,50,25]).round(0) if len(W) else '','dura %.2f s, pierde %.1f dB'%(np.median(Du),np.median(Db)) if len(W) else '','| histograma 40-100-200-300-500-900:',np.histogram(-W,[40,100,200,300,500,900])[0])
