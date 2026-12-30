import sys,numpy as np
from formas import carga,golpes,SR,H
rg=np.random.default_rng(1)
def pul(x,fuerte):
    o=[]
    for a in range(0,len(x)-25*SR,26*SR):
        y=x[a:a+26*SR];on,T,E,C=golpes(y)
        if fuerte:
            s=np.array([T[i:i+8].max()-T[max(0,i-6):i].min() for i in on]);on=[i for i,q in zip(on,s) if q>np.percentile(s,40)]
        t=np.zeros(len(T));t[on]=1;g=np.convolve(t,np.exp(-.5*(np.arange(-8,9)/2.5)**2),'same');g-=g.mean();r=np.correlate(g,g,'full')[len(g)-1:];r/=r[0];o.append(r[25:200].max())
    return np.mean(o)
def rui(x,db):
    n=rg.standard_normal(len(x));F=np.fft.rfft(n);f=np.arange(len(F))*SR/len(n);F/=np.sqrt(np.maximum(f,60));n=np.fft.irfft(F,len(x));c=np.zeros(len(x));k=rg.integers(0,len(x),int(len(x)/SR*3));c[k]=rg.exponential(1,len(k))*8;n=n/n.std()+np.convolve(c,np.exp(-np.arange(80)/12),'same');return x+n/n.std()*x.std()*10**(db/20)
N=lambda v,k:np.concatenate([carga(f'h/{v}_{k}{i}.wav',0,52) for i in range(6)])
for v in sys.argv[1:]:
    n,k=v.rsplit('_',1);x=N(n,k);print(v,'limpia %.2f | solo golpes claros %.2f'%(pul(x,0),pul(x,1)))
