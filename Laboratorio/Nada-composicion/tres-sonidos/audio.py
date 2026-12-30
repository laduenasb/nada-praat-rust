"""Juez del SONIDO de la rudra veena, por fases. python audio.py real_dir nada_dir [otra...]
Iguala antes de medir: mono 16 kHz, 150-3300 Hz, mismo nivel y el mismo ruido de fondo (38 dB bajo lo fuerte). Suelo: cada grabacion real frente a las demas."""
import sys,glob,os,subprocess,numpy as np
SR=16000;H=80;N=512;BD=[(150,400),(400,1000),(1000,3300)]
def carga(f): return np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',f,'-ac','1','-ar',str(SR),'-af','highpass=f=120,lowpass=f=3300,lowpass=f=3300','-f','f32le','-'],capture_output=True).stdout,np.float32).copy()
def prepara(x,sem):
    e=np.sqrt(np.convolve(x**2,np.ones(800)/800,'same')); x=x/np.percentile(e,95); n=np.random.default_rng(sem).standard_normal(len(x)); F=np.fft.rfft(n); f=np.fft.rfftfreq(len(n),1/SR); n=np.fft.irfft(F/np.sqrt(np.maximum(f,60))*(f<3300),len(x)); return x+n/n.std()*10**(-38/20)
NOM=dict(NACER=['subida dB','tiempo de subida','caida 30 ms','caida 100 ms','brillo cae 100 ms','brillo del golpe'],SOSTENER=['pendiente dB/s','temblor fuerza','temblor grave','temblor medio','temblor agudo','temblor brillo','fuerza-brillo','medio-agudo','memoria 50 ms','memoria 150 ms','rizo 3-7 Hz','brillo dB/s'],DISOLVER=['corte antes del golpe','nivel final','agudo final','dura'])
def golpe(x):
    M=np.abs(np.fft.rfft(np.lib.stride_tricks.sliding_window_view(x,N)[::H]*np.hanning(N),axis=1)).astype(np.float32); fr=np.arange(M.shape[1])*SR/N
    L=np.log(M[:,(fr>300)&(fr<3300)]+np.percentile(M,60)); fl=np.r_[np.zeros(3),np.maximum(0,L[3:]-L[:-3]).mean(1)]; s=fl-np.convolve(fl,np.ones(81)/81,'same'); u=max(.05,np.percentile(s,95)*.8)
    E=[20*np.log10(np.sqrt((M[:,(fr>=a)&(fr<b)]**2).sum(1))+1e-7) for a,b in BD]; m=(fr>150)&(fr<3300); T=20*np.log10(np.sqrt((M[:,m]**2).sum(1))+1e-7); C=1200*np.log2((M*fr)[:,m].sum(1)/M[:,m].sum(1)/500)/100
    # golpe: sube la novedad y ademas la fuerza sube 4 dB o mas, para no contar el batido de la cuerda
    on=[]
    for i in np.where(s>u)[0]:
        if 20<=i<len(s)-20 and s[i]==s[i-15:i+16].max() and T[i:i+8].max()-T[i-8:i+1].min()>4: on.append(int(i))
    return on,T,E,C
def notas(x):
    on,T,E,C=golpe(x); O=[]; dt=H/SR
    for i,z in zip(on,on[1:]+[len(T)-1]):
        k=i+int(np.argmax(T[i:i+8]))
        if (z-k)*dt<.7 or k<20: continue
        b=T[max(0,k-20):k]; mi=b.min(); lo=mi+.1*(T[k]-mi); r=np.where(b<=lo)[0]; su=(len(b)-r[-1])*dt if len(r) else .1
        na=[T[k]-mi,su,T[k+6]-T[k],T[k+20]-T[k],C[k+20]-C[k],C[k]-np.median(C[k+20:z-8])]
        a,q=k+24,min(z-10,k+24+400); t=np.arange(q-a)*dt
        def res(v):  # quita la caida lenta con un polinomio de segundo grado
            p=np.polyfit(t,v,2 if len(t)>120 else 1); return v-np.polyval(p,t)
        rT,rE,rC=res(T[a:q]),[res(e[a:q]) for e in E],res(C[a:q]); ac=lambda v,l: float((v[l:]*v[:-l]).mean()/(v.var()+1e-9)); cc=lambda u,v: float((u*v).mean()/(u.std()*v.std()+1e-9))
        P=np.abs(np.fft.rfft(rT*np.hanning(len(rT)),1024))**2; f=np.fft.rfftfreq(1024,dt); s=P[(f>.8)&(f<20)].sum()+1e-9
        so=[np.polyfit(t,T[a:q],1)[0],rT.std(),*[r.std() for r in rE],rC.std(),cc(rT,rC),cc(rE[1],rE[2]),ac(rT,10),ac(rT,30),P[(f>=3)&(f<7)].sum()/s,np.polyfit(t,C[a:q],1)[0]]
        me=np.median(T[a:q]); di=[T[max(a,z-14):z-3].min()-np.median(T[max(a,z-50):z-20]),np.median(T[z-12:z-4])-T[k],np.median(E[2][z-12:z-4])-E[2][k],np.log2((z-k)*dt)]
        O.append((k*dt,na,so,di))
    return O
def unidades(d):
    U=[]
    for f in sorted(glob.glob(os.path.join(d,'*.wav'))):
        O=notas(prepara(carga(f),7)); W=max(1,int(O[-1][0]//100)+1)
        for w in range(W):
            L=[o for o in O if w*100<=o[0]<(w+1)*100]
            if len(L)<8: continue
            v={}
            for j,k in enumerate(NOM): X=np.array([o[1+j] for o in L],float); v[k]=np.r_[np.median(X,0),np.percentile(X,75,0)-np.percentile(X,25,0)]
            U.append((os.path.basename(f)[:-4],v,len(L)))
    return U
if __name__=='__main__':
    R=unidades(sys.argv[1]); G=np.array([{'d0b':'d0'}.get(u[0],u[0]) for u in R]); print('reales',len(R),'tramos,',sum(u[2] for u in R),'golpes'); X=[unidades(d) for d in sys.argv[2:]]
    for k in NOM:
        r=np.array([u[1][k] for u in R]); ds=lambda V,q:(np.clip((V-q.mean(0))/(q.std(0)+1e-9),-6,6))
        su=[np.sqrt((ds(r[G==g],r[G!=g])**2).mean(1)).mean() for g in sorted(set(G))]; print(f"\n{k}: suelo real {np.mean(su):.2f} ("+' '.join(f'{x:.2f}' for x in su)+')',*[f"| {os.path.basename(d.rstrip('/'))} {np.sqrt((ds(np.array([u[1][k] for u in x]),r)**2).mean(1)).mean():.2f}" for d,x in zip(sys.argv[2:],X)])
        z=ds(np.array([u[1][k] for u in X[0]]),r).mean(0)
        for i in np.argsort(-abs(z))[:7]: print(f"   {('','variedad: ')[i//len(NOM[k])]+NOM[k][i%len(NOM[k])]:34} real {r[:,i].mean():7.2f} [{r[:,i].min():.2f} a {r[:,i].max():.2f}]  Nada",*[f"{np.mean([u[1][k][i] for u in x]):7.2f}" for x in X],f" z {z[i]:+.1f}")
