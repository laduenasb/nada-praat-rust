# formas.py etiqueta archivo:ini:fin ... : forma media de cada golpe. Por golpe: fuerza (dB desde el pico) en 4 bandas y brillo, en 0..600 ms
import sys,subprocess,numpy as np
SR=16000;H=80;N=512;BD=[(150,400),(400,1000),(1000,2500),(2500,6000)];TT=[-20,0,15,30,60,100,150,200,300,450,600]
def carga(f,a,b):return np.frombuffer(subprocess.run(['ffmpeg','-v','error','-ss',str(a),'-t',str(b-a),'-i',f,'-ac','1','-ar',str(SR),'-f','f32le','-'],capture_output=True).stdout,np.float32)
def golpes(x):
    M=np.abs(np.fft.rfft(np.lib.stride_tricks.sliding_window_view(x,N)[::H]*np.hanning(N),axis=1)).astype(np.float32);fr=np.arange(M.shape[1])*SR/N
    L=np.log(M[:,(fr>300)&(fr<5000)]+np.percentile(M,60));fl=np.r_[np.zeros(3),np.maximum(0,L[3:]-L[:-3]).mean(1)];m=np.convolve(fl,np.ones(81)/81,'same');s=fl-m;u=max(.05,np.percentile(s,95)*.8)
    on=[i for i in range(12,len(s)-12) if s[i]>u and s[i]==s[i-9:i+10].max()]
    E=[20*np.log10(np.sqrt((M[:,(fr>=a)&(fr<b)]**2).sum(1))+1e-7) for a,b in BD];T=20*np.log10(np.sqrt((M[:,(fr>=150)&(fr<6000)]**2).sum(1))+1e-7);C=1200*np.log2(np.maximum(1,(M*fr)[:,(fr>150)&(fr<6000)].sum(1)/(M[:,(fr>150)&(fr<6000)].sum(1)+1e-9))/500)
    return on,T,E,C
if __name__=='__main__':
    R=[];io=[];g=0;dur=0;sub=[];crest=[]
    for a in sys.argv[2:]:
        f,p,q=a.rsplit(':',2);x=carga(f,float(p),float(q));on,T,E,C=golpes(x);dt=H/SR;dur+=len(x)/SR;g+=len(on);io+=list(np.diff(on)*dt)
        for w in range(0,len(T)-400,400):crest.append(np.percentile(T[w:w+400],[98,50,10]))
        for i,z in zip(on,on[1:]+[len(T)]):
            k=i+int(np.argmax(T[i:i+8]));r=[]
            for t in TT:
                j=k+int(round(t/1000/dt));ok=0<=j<len(T) and (j<z-3 or t<=0);r.append([T[j]-T[k]]+[e[j]-e[k] for e in E]+[C[j]] if ok else [np.nan]*6)
            R.append(r);sub.append(T[k]-T[max(0,i-6):i].min())
    R=np.array(R);cr=np.array(crest);print('== %s: %d golpes, %.1f/s, entre golpes %.2f/%.2f/%.2f s'%(sys.argv[1],g,g/dur,*np.percentile(io,[25,50,75])),'| subida %.0f dB'%np.median(sub),'| pico-mediana %.1f, mediana-suelo %.1f dB (2 s)'%(np.median(cr[:,0]-cr[:,1]),np.median(cr[:,1]-cr[:,2])))
    print('ms      ',*['%6d'%t for t in TT]);
    for n,c in zip(['total','grave','medio','agudo','m.agudo','brillo'],range(6)):print('%-8s'%n,*['%6.1f'%np.nanmedian(R[:,j,c]) if np.isfinite(R[:,j,c]).sum()>8 else '     -' for j in range(len(TT))])
