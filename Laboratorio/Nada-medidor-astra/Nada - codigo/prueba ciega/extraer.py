# python extraer.py salida.json  archivo inicio dur sa [archivo inicio dur sa ...]
# Saca de cada fragmento la curva de altura (cents sobre Sa) y de fuerza. El mismo método para la voz real y para Nāda:
# suma armónica, camino de Viterbi para evitar saltos de octava, y un umbral de fuerza que separa la melodía del bordón.
import sys,os,json,subprocess,numpy as np
GRAVE=int(os.environ.get('GRAVE',0)) # GRAVE=1: grabaciones antiguas sin fundamental; no se cuenta el primer armónico
SR=16000;H=160;W=1024 if not GRAVE else 2048;NF=8192
def carga(f,i,d):return np.frombuffer(subprocess.run(['ffmpeg','-v','error','-ss',str(i),'-t',str(d),'-i',f,'-ac','1','-ar',str(SR),'-f','f32le','-'],capture_output=True).stdout,np.float32)
def curva(x,sa):
    x=np.pad(x,W//2);w=np.hanning(W);fr=np.arange(0,len(x)-W,H);M=np.abs(np.fft.rfft(np.stack([x[i:i+W]*w for i in fr]),NF));g=sa*.7*2**(np.arange(305)/120);C=M**.6
    b=lambda h:np.minimum(np.round(g*h*NF/SR).astype(int),C.shape[1]-1)
    s=sum(.84**k*C[:,b(k+1)] for k in range(GRAVE,8+GRAVE))-(.8 if GRAVE else .5)*sum(.84**k*C[:,b(k+.5)] for k in range(8));s=s/(s.max(1,keepdims=True)+1e-9)
    n,m=s.shape;J=35;co=.012*np.abs(np.arange(-J,J+1));A=s[0].copy();B=np.zeros((n,m),int)
    for t in range(1,n):
        P=np.lib.stride_tricks.sliding_window_view(np.pad(A,J,constant_values=-1e9),2*J+1)-co;j=P.argmax(1);B[t]=np.arange(m)+j-J;A=P[np.arange(m),j]+s[t]
    k=np.zeros(n,int);k[-1]=A.argmax()
    for t in range(n-1,0,-1):k[t-1]=B[t,k[t]]
    q=np.clip(k,1,m-2);r=np.arange(n);a,c,d=s[r,q-1],s[r,q],s[r,q+1];of=np.clip((a-d)/(2*(a-2*c+d)-1e-9),-.5,.5)
    ce=1200*np.log2(sa*.7*2**((q+of)/120)/sa);f=sa*2**(ce/1200)
    e=np.sqrt(sum(np.max([M[r,np.minimum(np.round(f*h*NF/SR).astype(int)+u,M.shape[1]-1)] for u in(-2,0,2)],0)**2 for h in range(1,9)))
    ce=np.median(np.lib.stride_tricks.sliding_window_view(np.pad(ce,2,'edge'),5),1);ce=np.convolve(np.pad(ce,1,'edge'),[.25,.5,.25],'valid');e=np.convolve(np.pad(e,2,'edge'),np.ones(5)/5,'valid')
    e=e/np.percentile(e,95);v=e>10**(-13/20);v[1:]&=~(np.abs(np.diff(ce))>65);me=np.median(ce[v]);bajo=v&((ce<me-900)|(ce<-590));v&=~bajo;L=bajo.mean() # fuera el bordón y el bayan que asoman al callar la voz
    # entre salto y salto, un trozo clavado en una altura y flojo es la tanpura que asoma, no la melodía: ninguna voz se queda tan quieta
    j=np.r_[0,np.where(np.abs(np.diff(ce))>45)[0]+1,n];fuera=np.zeros(n,bool)
    for a1,b1 in zip(j,j[1:]):
        for a2 in range(a1,b1,25):
            b2=min(b1,a2+25)
            if b1-a1<4:fuera[a1:b1]=True;continue
            if b2-a2<8:a2=max(a1,b2-25)
            r=ce[a2:b2];q=r.mean()%1200;bord=min(abs(q-z) for z in(0,1200,702,498))<14
            if np.median(e[a2:b2])<(.42 if bord else .3) and np.std(r-np.linspace(r[0],r[-1],len(r)))<(1.6 if bord else .9):fuera[a2:b2]=True
        k=np.where(~fuera[a1:b1])[0] # solo al principio o al final del trozo: dentro de una nota larga es la voz
        if len(k):fuera[a1+k[0]:a1+k[-1]+1]=False
        if fuera[a1:b1].mean()>.6 or (b1-a1>=8 and np.ptp(ce[a1+2:b1-2])<8 and np.median(e[a1:b1])<.6):fuera[a1:b1]=True
    v&=~fuera
    # une huecos de menos de 60 ms y quita trozos de menos de 120 ms
    def lim(v,val,n):
        i=0
        while i<len(v):
            j=i
            while j<len(v) and v[j]==v[i]:j+=1
            if v[i]==val and j-i<n and i>0 and j<len(v):v[i:j]=not val
            i=j
    lim(v,False,6);lim(v,True,12)
    i=0 # restos del acompañamiento: trozos flojos y sin vida (bordón) o muy cortos y aislados
    while i<len(v):
        if not v[i]:i+=1;continue
        j=i
        while j<len(v) and v[j]:j+=1
        if (np.std(ce[i:j])<2 and np.median(e[i:j])<.5) or (j-i<25 and np.median(e[i:j])<.4):v[i:j]=False
        i=j
    return ce,e,v,L
def candidatos(f,ini,fin,sa,D=13):
    """ventanas de D segundos que cumplen el mismo criterio para todos: la melodía suena entre el 50 y el 95 % y casi no hay intrusos"""
    x=carga(f,ini,fin-ini);ce,e,v,_=curva(x,sa);o=[];n=D*100
    for i in range(0,len(ce)-n,100):
        k=slice(i,i+n);c2,e2,v2,L2=curva(x[i*H:i*H+D*SR],sa)
        if .5<v2.mean()<.95 and L2<.05:o.append((ini+i/100,c2,e2,v2))
    return o
if __name__=='__main__':
    # python extraer.py salida.json cuantos semilla sa archivo ini fin [archivo ini fin ...]
    import random;sal,q,sem,sa=sys.argv[1],int(sys.argv[2]),sys.argv[3],float(sys.argv[4]);R=random.Random(sem);T=[]
    for i in range(5,len(sys.argv),3):
        c=[(sys.argv[i],)+k for k in candidatos(sys.argv[i],float(sys.argv[i+1]),float(sys.argv[i+2]),sa)];print(sys.argv[i].split('/')[-1],'candidatos',len(c));T+=c
    R.shuffle(T);o=[]
    for f,t,c,e,v in T:
        if len(o)<q and all(k['f']!=f or abs(k['t']-t)>=(15 if '.ogg' in f else 99) for k in o):
            m=np.median(c[v]);d=1200*np.floor((m+300)/1200);d-=1200*(np.percentile(c[v],4)-d<-800);o.append({'f':f,'t':t,'c':(c-d).round(1).tolist(),'e':e.round(3).tolist(),'v':v.astype(int).tolist()}) # todos a la misma octava
    json.dump(o,open(sal,'w'));print('elegidos',len(o))
