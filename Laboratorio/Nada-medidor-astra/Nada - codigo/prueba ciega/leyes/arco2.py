# arco de la frase uniendo huecos de articulacion (<hueco s). tono por decimas, pico, y fuerza
import sys,numpy as np
from leyes import *
H=int(sys.argv[1])
def frases(n):
    z=np.load(f'c/{n}.npz');c,v,e=z['c'].copy(),z['v'].copy(),z['e']
    for a,b in trozos(~v):
        if 0<b-a<H and a>0 and b<len(v):v[a:b]=True;c[a:b]=np.linspace(c[a-1],c[b],b-a)
    return [(c[a:b],20*np.log10(np.maximum(e[a:b],.02)))for a,b in trozos(v)if 150<=b-a<=1500]
if __name__=='__main__':
    for g in sys.argv[2:]:
        A=[];B=[];P=[]
        for n in g.split('=')[-1].split('+'):
            for x,y in frases(n):
                k=lambda q:np.array([np.median(w)for w in np.array_split(q,10)]);t=k(x);A.append(t-x.mean());B.append(k(y)-y.mean())
                if np.ptp(t)>250:P.append(np.argmax(t)/9)
        A=np.array(A);rng=np.random.default_rng(0);m=lambda I:(np.mean(A[I],0)[8:].mean()-np.mean(A[I],0)[3:6].mean());bs=[m(rng.integers(0,len(A),len(A)))for _ in range(300)]
        print(g.split('=')[0][:9].ljust(9),str(len(A)).rjust(4),'tono',np.mean(A,0).round(0).astype(int),'cae %.0f [%.0f,%.0f]'%(m(slice(None)),*np.percentile(bs,[5,95])),'pico %.2f'%np.mean(P),'fuerza',np.mean(B,0).round(1))
