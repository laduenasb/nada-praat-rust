# real.py R : mismas medidas con mi medidor, PRAAT (ac, shs) y 2 de 3, en veenas reales y en el jor de Nāda. Trozos de 20 s
import sys,os
src=open('sesgo.py',encoding='utf8').read().split("if __name__")[0];exec(src)
G=sys.argv[2]=='grave'
CONJ={'r5 sin tambor':[('../ref3/r5.wav',t,146.8) for t in range(120,640,40)]} if not G else {'r6 con tambor':[('../ref3/r6.wav',t,136) for t in range(560,980,40)]}
if not G:
    CONJ['r0 lenta']=[('../ref3/r0.wav',t,104.5) for t in range(2900,3400,40)]
    sa=dict(zip('012345',[110.9,110.9,110.9,104.6,110.9,110.9]))
    CONJ['Nada jor']=[(f'../forma/h/Zj_{k}{i}.wav',t,sa[str(i)]) for k in(1,2) for i in range(6) for t in(0,26)]
if not G:CONJ['Nada jor + ruido']=CONJ['Nada jor']
os.makedirs('t',exist_ok=True)
def giros(y): # vaivenes de mas de 60 cents a cada lado, sin cruzar huecos ni saltos
    ex=[];n=len(y);i=0
    while i<n:
        if np.isnan(y[i]):i+=1;continue
        j=i+1
        while j<n and not np.isnan(y[j]) and abs(y[j]-y[j-1])<150:j+=1
        s=y[i:j];lo=hi=s[0];d=0;P=[]
        for c in s:
            if d==0:
                lo=min(lo,c);hi=max(hi,c)
                if c-lo>60:d=1;ref=c
                elif hi-c>60:d=-1;ref=c
            elif (c-ref)*d>=0:ref=c
            elif abs(c-ref)>60:P.append(ref);d=-d;ref=c
        ex+=[abs(b-a) for a,b in zip(P,P[1:])];i=j
        ex+=[np.nan]*(1 if P else 0)
    return len(ex),ex
_t=np.arange(200)/100;assert giros(200*np.sin(2*np.pi*5*_t))[0] in(18,19,20) and giros(20*np.sin(2*np.pi*5*_t))[0]==0,giros(200*np.sin(2*np.pi*5*_t))[0]
def uno(a):
    nom,f,t,sa=a;x=E.carga(f,t,20).copy();
    if 'ruido' in nom:r=np.random.default_rng(t).normal(size=len(x));r=np.convolve(r,np.ones(4)/4,'same');x+=r/r.std()*x.std()*10**(-12/20)
    w=f't/{os.path.basename(f)[:-4]}_{t}{"r" if "ruido" in nom else ""}.wav'
    import wave;q=wave.open(w,'wb');q.setnchannels(1);q.setsampwidth(2);q.setframerate(16000);q.writeframes((np.clip(x/max(1e-6,np.abs(x).max())*.9,-1,1)*32767).astype('<i2').tobytes());q.close()
    ce,e,v,_=E.curva(x,sa);A={'mio':np.where(v,ce,np.nan)[:2000]};A['mio']=np.pad(A['mio'],(0,2000-len(A['mio'])),constant_values=np.nan)
    for m in('ac2','shs'):A[m]=praat(w,m,sa)
    c=lambda p,q:np.abs(A[p]-A[q])<50
    A['2de3']=np.where(c('mio','ac2')|c('mio','shs'),A['mio'],np.where(c('ac2','shs'),A['ac2'],np.nan))
    A['mio+ac2']=np.where(c('mio','ac2'),A['mio'],np.nan)
    o={}
    for m,y in A.items():
        g=~np.isnan(y);k=par(y);dur=[];i=0
        z=g&~k
        while i<2000:
            if not z[i]:i+=1;continue
            j=i
            while j<2000 and z[j]:j+=1
            dur.append((j-i)*10);i=j
        n,ex=giros(y);o[m]=[100*g.mean(),100*k.sum()/max(1,g.sum()),np.median(dur) if dur else np.nan,n/max(.1,g.sum()/100),np.nanmedian(ex) if len(ex)>1 and not np.isnan(ex).all() else np.nan]
    o['acuerdo']=100*np.mean(c('mio','ac2')[~np.isnan(A['mio'])]);return nom,o
L=[(n,)+q for n,v in CONJ.items() for q in v];R=list(T(6).map(uno,L))
for n in CONJ:
    q=[o for a,o in R if a==n];print(n,len(q),'trozos; PRAAT coincide con el mio en %.0f %% de lo que este mide'%np.median([o['acuerdo'] for o in q]))
    for m in('mio','ac2','shs','mio+ac2'):
        a=np.array([o[m] for o in q]);print('   %-7s con altura %3.0f %% | nota quieta %3.0f %% [%2.0f-%2.0f] | transicion %3.0f ms | vaivenes/s %.2f [%.2f-%.2f] | tamano %3.0f c'%((m,)+(np.nanmedian(a[:,0]),np.nanmedian(a[:,1]),*np.nanpercentile(a[:,1],[25,75]),np.nanmedian(a[:,2]),np.nanmedian(a[:,3]),*np.nanpercentile(a[:,3],[25,75]),np.nanmedian(a[:,4]))))
