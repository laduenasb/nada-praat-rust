import sys,numpy as np
from formas import carga,golpes,SR,H,N
for a in sys.argv[1:]:
    n,s=a.split('=');R=[];Q=[];S=[]
    for q in s.split(','):
        f,p,z=q.rsplit(':',2);X=carga(f,float(p),float(z))
        for o in range(0,len(X)-25*SR,26*SR):
            x=X[o:o+26*SR];M=np.abs(np.fft.rfft(np.lib.stride_tricks.sliding_window_view(x,1024)[::H]*np.hanning(1024),axis=1));fr=np.arange(513)*SR/1024;B=300*2**(np.arange(13)/3)
            E=np.stack([20*np.log10(np.sqrt((M[:,(fr>=u)&(fr<v)]**2).sum(1))+1e-6) for u,v in zip(B,B[1:])],1);k=np.ones(200)/200
            U=E-np.stack([np.convolve(e,k,'same') for e in E.T],1);c=np.corrcoef(U.T);iu=np.triu_indices(12,1);ve=np.abs(iu[0]-iu[1])
            D=U[4:]-U[:-4];d=np.corrcoef(D.T) # subidas y bajadas en 20 ms: ¿van juntas?
            R.append([c[iu][ve==1].mean(),c[iu][(ve>2)&(ve<6)].mean(),c[iu][ve>=6].mean(),d[iu][ve==1].mean(),d[iu][(ve>2)&(ve<6)].mean(),d[iu][ve>=6].mean(),U.std()])
            on,T,EE,C=golpes(x);t=np.zeros(len(T));t[on]=1;g=np.convolve(t,np.exp(-.5*(np.arange(-8,9)/2.5)**2),'same');g-=g.mean();r=np.correlate(g,g,'full')[len(g)-1:];r/=r[0];Q.append(r[25:200].max());io=np.diff(on)*H/SR;io=io[(io>.08)&(io<1.2)];S.append(np.median(np.abs(np.diff(np.log2(io)))))
    print('%-5s n%2d  correlacion entre bandas vecinas/medias/lejanas %.2f %.2f %.2f | en 20 ms %.2f %.2f %.2f | sd %.1f | pulso %.2f | cambio entre intervalos %.2f oct'%(n,len(R),*np.mean(R,0),np.mean(Q),np.mean(S)))
