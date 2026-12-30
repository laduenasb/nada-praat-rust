# python leyes.py etiqueta [etiqueta...] : diez leyes candidatas en curvas de altura y fuerza (10 ms). Grupo = A+B
import sys,os,numpy as np
D=os.path.dirname(os.path.abspath(__file__))
def dfa(x,ns,orden=1):
    y=np.cumsum(x-x.mean());F=[]
    for n in ns:
        m=len(y)//n
        if m<4:F.append(np.nan);continue
        Y=y[:m*n].reshape(m,n);t=np.vander(np.linspace(-1,1,n),orden+1);c,*_=np.linalg.lstsq(t,Y.T,rcond=None);F.append(np.sqrt(((Y.T-t@c)**2).mean()))
    return np.array(F)
def pend(x,a,b,fs=100):
    ns=np.unique(np.round(np.geomspace(a*fs,b*fs,8)).astype(int));F=dfa(x,ns);k=np.isfinite(F)&(F>0)
    return np.polyfit(np.log(ns[k]),np.log(F[k]),1)[0] if k.sum()>3 else np.nan
def trozos(v):
    d=np.diff(np.r_[0,v.astype(int),0]);return list(zip(np.where(d==1)[0],np.where(d==-1)[0]))
def extremos(c,h=60):
    o=[0];d=0;r=0
    for i in range(1,len(c)):
        if d>=0 and c[i]>=c[r] or d<=0 and c[i]<=c[r]:
            r=i
            if not d and abs(c[i]-c[0])>h:d=1 if c[i]>c[0] else -1
        elif abs(c[i]-c[r])>h:
            o.append(r);d=1 if c[i]>c[r] else -1;r=i
    o.append(len(c)-1);return o
def mesetas(c):
    """tramos con velocidad < 100 cents/s suavizada durante >= 120 ms"""
    vel=np.abs(np.gradient(np.convolve(np.pad(c,3,'edge'),np.ones(7)/7,'valid')))*100;q=vel<130;return[(a,b)for a,b in trozos(q) if b-a>=12]
def mide(c,e,v):
    o={};db=20*np.log10(np.maximum(e,1e-3));T=[(a,b)for a,b in trozos(v) if b-a>=25]
    cc=np.concatenate([c[a:b]for a,b in T]);
    for n,(a,b)in dict(corta=(.1,.7),media=(1,8),larga=(10,100)).items():o['dfa_tono_'+n]=pend(cc,a,b)
    ev=np.interp(np.arange(len(c)),np.where(v)[0],db[v]);o['dfa_fuerza_media']=pend(ev,.5,8);o['dfa_fuerza_larga']=pend(ev,10,100)
    # 2 cinemática de los deslizamientos entre reposos
    G=[];NO=[];PS=[]
    for a,b in T:
        x=c[a:b];M=mesetas(x)
        for m in M:NO.append((a+m[0],a+m[1],np.median(x[m[0]:m[1]]),a))
        for p,q in zip(M,M[1:]):
            i,j=p[1]-1,q[0];d=np.median(x[q[0]:q[1]])-np.median(x[p[0]:p[1]])
            if 5<=j-i<150 and 80<abs(d)<1000:
                sg=np.sign(d);t0,t1=np.median(x[p[0]:p[1]]),np.median(x[q[0]:q[1]]);y=x[i:j+1];PS.append((max(0,((y-t1)*sg).max()),max(0,((t0-y)*sg).max()),abs(d),len(extremos(y,35))-2))
        E=extremos(x,40)
        for i,j in zip(E,E[1:]):
            y=x[i:j+1];d=y[-1]-y[0]
            if abs(d)<150 or abs(d)>1100 or j-i<8 or j-i>200:continue
            w=np.gradient(np.convolve(np.pad(y,2,'edge'),np.ones(5)/5,'valid'))*np.sign(d);lo,hi=np.searchsorted(np.maximum.accumulate((y-y[0])*np.sign(d)),[.1*abs(d),.9*abs(d)]);tt=(hi-lo)/100
            if tt>=.15:G.append((d,tt,w.max()*100,(np.argmax(w)-lo)/max(1,hi-lo),abs(d)*.8/tt))
    PS=np.array(PS)
    if len(PS)>10:o['paso_encima']=np.median(PS[:,0]);o['paso_atras']=np.median(PS[:,1]);o['paso_encima_%']=100*(PS[:,0]>40).mean();o['paso_atras_%']=100*(PS[:,1]>40).mean();o['paso_vueltas']=PS[:,3].mean()
    G=np.array(G)
    if len(G)>15:
        d=np.abs(G[:,0]);up=G[:,0]>0;o['glis_n']=len(G);o['glis_T100']=np.median(G[:,1]);P=np.polyfit(np.log(d),np.log(G[:,1]),1);o['glis_expT']=P[0]
        o['glis_pico']=np.median(G[:,2]/G[:,4]);o['glis_sesgo_sube']=np.median(G[up,3]);o['glis_sesgo_baja']=np.median(G[~up,3]);o['glis_T_sube/baja']=np.median(G[up,1])/np.median(G[~up,1]);o['glis_disp']=np.std(np.log(G[:,1])-np.polyval(P,np.log(d)))
    # 3 giros rápidos: velocidad frente a salto
    Q=[]
    for a,b in T:
        x=c[a:b];E=extremos(x);
        for i,j in zip(E,E[1:]):
            if 4<=j-i<=40 and 60<abs(x[j]-x[i])<900:Q.append((abs(x[j]-x[i])/100,(j-i)/100,x[j]>x[i]))
    Q=np.array(Q)
    if len(Q)>30:P=np.polyfit(Q[:,0],Q[:,0]/Q[:,1],1);o['giro_v0']=P[1];o['giro_vk']=P[0];o['giro_T_sube/baja']=np.median(Q[Q[:,2]>0,1])/np.median(Q[Q[:,2]<1,1])
    # 4 inclinación hacia la vecina
    L=[];R=[]
    N=[(a,b,m,f)for a,b,m,f in NO];pc=np.array([n[2]for n in N])
    for i in range(1,len(N)-1):
        g=round(pc[i]/100);z=pc[i]-100*g;
        if N[i][3]==N[i-1][3] and 80<abs(pc[i]-pc[i-1])<600:L.append((g%12,np.sign(pc[i-1]-pc[i]),z))
        if N[i][3]==N[i+1][3] and 80<abs(pc[i]-pc[i+1])<600:R.append((g%12,np.sign(pc[i+1]-pc[i]),z))
    def lean(A):
        if len(A)<12:return np.nan
        A=np.array(A);r=[]
        for g in set(A[:,0]):
            u=A[(A[:,0]==g)&(A[:,1]>0),2];w=A[(A[:,0]==g)&(A[:,1]<0),2]
            if len(u)>5 and len(w)>5:r.append((np.median(u)-np.median(w),min(len(u),len(w))))
        r=np.array(r);return (r[:,0]*r[:,1]).sum()/r[:,1].sum() if len(r) else np.nan
    o['inclina_previa']=lean(L);o['inclina_siguiente']=lean(R)
    # 5 duraciones
    du=np.log([(b-a)/100 for a,b,_,_ in N]);o['nota_sigma']=du.std();o['nota_asim']=((du-du.mean())**3).mean()/du.std()**3;o['nota_ac1']=np.corrcoef(du[1:],du[:-1])[0,1]
    fr=np.log([(b-a)/100 for a,b in T]);o['frase_sigma']=fr.std();o['frase_ac1']=np.corrcoef(fr[1:],fr[:-1])[0,1]
    # 6 saltos entre reposos
    s=np.abs(np.diff(pc))/100;s=s[(s>.7)&(s<13)];o['salto_lambda']=s.mean()-.7
    # 7 fuerza y altura dentro de la frase; arco
    rs=[];ar=[];af=[]
    for a,b in T:
        if b-a<80:continue
        x,y=c[a:b],db[a:b]
        if x.std()>60:rs.append(np.polyfit(x/1200,y,1)[0])
        k=np.interp(np.linspace(0,1,10),np.linspace(0,1,b-a),y);ar.append(k-k.mean());k=np.interp(np.linspace(0,1,10),np.linspace(0,1,b-a),x);af.append(k-k.mean())
    o['dB/octava']=np.median(rs) if rs else np.nan;ar=np.array(ar).mean(0);o['arco_dB_ini']=ar[4:6].mean()-ar[1];o['arco_dB_fin']=ar[4:6].mean()-ar[8];af=np.array(af).mean(0);o['arco_tono_fin']=af[8]-af[4:6].mean()
    # 8 vida dentro de la nota larga: espectro del temblor y dirección de la deriva
    J=[];U=[];K=[]
    for a,b,m,_ in N:
        if b-a>=60:
            x=c[a+8:b-8];t=np.arange(len(x));x2=x-np.polyval(np.polyfit(t,x,1),t);n=min(len(x2),256);X=np.abs(np.fft.rfft(x2[:n]*np.hanning(n),1024))**2/n;J.append(X/X.sum());U.append(x2.std());y=db[a+8:b-8];K.append((y-np.polyval(np.polyfit(t,y,1),t)).std())
    if len(J)>5:
        X=np.mean(J,0);f=np.arange(len(X))*100/1024;k=(f>1)&(f<12);o['nota_espectro']=np.polyfit(np.log(f[k]),np.log(X[k]),1)[0];o['nota_temblor']=np.median(U);o['nota_temblor_dB']=np.median(K);k2=(f>4)&(f<8);k3=(f>1)&(f<12);o['nota_4_8Hz']=X[k2].sum()/X[k3].sum()
    # 9 novedad por minuto: distancia entre histogramas sucesivos
    H=[]
    for i in range(0,len(c)-5999,6000):
        x=c[i:i+6000][v[i:i+6000]];h=np.histogram(x,np.arange(-950,2451,100))[0]+.5;H.append(h/h.sum())
    kl=lambda p,q:.5*((p*np.log(p/((p+q)/2))).sum()+(q*np.log(q/((p+q)/2))).sum());o['novedad_1min']=np.mean([kl(p,q)for p,q in zip(H,H[1:])]);o['novedad_5min']=np.mean([kl(p,q)for p,q in zip(H,H[5:])])
    # 10 ancho multifractal de la envolvente en tramos de 5 s
    W=[]
    for a in range(0,len(ev)-2000,1500):
        y=np.cumsum(ev[a:a+2000]-ev[a:a+2000].mean());hq=[];ns=[16,24,36,54,80,120,180,270];qs=[-4,-2,2,4];Fq=[]
        for n in ns:
            m=len(y)//n;Y=y[:m*n].reshape(m,n);t=np.vander(np.arange(n)/n,2);cf,*_=np.linalg.lstsq(t,Y.T,rcond=None);f2=((Y.T-t@cf)**2).mean(0)+1e-6;Fq.append([np.log((f2**(q/2)).mean())/q for q in qs])
        hq=np.polyfit(np.log(ns),np.array(Fq),1)[0];W.append(hq[0]-hq[-1])
    o['multifractal']=np.median(W);return o
if __name__=='__main__':
    O=[];
    for g in sys.argv[1:]:
        r=[mide(*(lambda z:(z['c'],z['e'],z['v']))(np.load(f'{D}/c/{x}.npz')))for x in g.split('=')[-1].split('+')];O.append((g.split('=')[0],{k:np.nanmean([q.get(k,np.nan)for q in r])for k in r[0]}))
    print(' '*18+''.join(f'{n[:9]:>10}'for n,_ in O))
    for k in O[0][1]:print(f'{k:18}'+''.join(f'{o.get(k,np.nan):10.2f}'for _,o in O))
