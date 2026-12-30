# ¿Los sam de AUTRIM caen sobre el golpe de la percusión? Envolventes de ataque por bandas (grave <250 Hz, agudo >2,5 kHz) alineadas con el sam.
# python audio_sam.py <carpeta para envolventes>
import json,subprocess,sys,os,numpy as np
R=os.path.abspath(os.path.join(os.path.dirname(__file__),'../../..'));cat=json.load(open(R+'/Laboratorio/Nada-ragas/catalogo.json',encoding='utf8'));L=cat if isinstance(cat,list) else cat.get('videos',list(cat.values()))
A=json.load(open(R+'/Nada - app/ui/autrim.json',encoding='utf8'));D=sys.argv[1];sr=11025;H=110.25;W=256;fin=[]
def env(v):
    g=f"{D}/{v['resultado'][:3]}.npy"
    if os.path.exists(g):return np.load(g)
    p=subprocess.run(['ffmpeg','-v','error','-i',R+'/Videos de ragas/'+v['archivo'],'-vn','-ac','1','-ar',str(sr),'-f','s16le','-'],capture_output=True).stdout;x=np.frombuffer(p,'<i2').astype(np.float32)/32768
    n=int((len(x)-W-200)/H);w=np.hanning(W).astype(np.float32);fr=np.fft.rfftfreq(W,1/sr);E=np.empty((n,len(fr)),np.float32)
    for i in range(0,n,4000):
        k=np.arange(i,min(n,i+4000));E[k]=np.abs(np.fft.rfft(x[(k*H).astype(int)[:,None]+np.arange(W)]*w,axis=1))
    E=np.log1p(200*E);fl=np.maximum(0,E[2:]-E[:-2]);o=np.stack([fl[:,b].mean(1)/fl[:,b].mean(1).std() for b in (fr<250,fr>2500)]);np.save(g,o);return o # cuadro i: ventana centrada en i+1+1,16
for v in L:
    a=A[v['archivo']]
    if a['duplicate'] or any(k in a['artist'] for k in('Jayateerth','Mashkoor','Veena S')):continue
    t=json.load(open(R+'/Laboratorio/Nada-ragas/traza-autrim/'+v['resultado'],encoding='utf8'));S=np.array(t.get('sam',[]));o=env(v)
    if len(S)<12:continue
    d=np.diff(S);m=np.median(d);d=d-np.array([np.median(d[max(0,i-3):i+4]) for i in range(len(d))]);d=d[np.abs(d)<.25*m]
    jit=np.sqrt(max(0,-np.mean(d[1:]*d[:-1])));sd=d.std()
    lag=np.arange(-60,61)
    def perfil(S,b):ix=np.round(S*100-2.2).astype(int);return np.array([o[b][np.clip(ix+l,0,o.shape[1]-1)].mean() for l in lag])
    # sam alisado: recta local de 7 marcas
    Z=S.copy()
    for i in range(len(S)):
        k=np.arange(max(0,i-3),min(len(S),i+4));
        if np.ptp(np.diff(S[k]))<.3*m:Z[i]=np.polyval(np.polyfit(k-i,S[k],1),0)
    r=[]
    for q in(S,Z):
        for b in(0,1):
            p=perfil(q,b);r.append((lag[p.argmax()]*10,(p.max()-p.mean())/p.std(),p.max()/p.mean()))
    fin.append((jit*1000,sd*1000,r));print(v['resultado'][:3],a['tal'][:24],len(S),f'ciclo {m:.1f}s sd {sd*1000:.0f} ms, temblor de marca {jit*1000:.0f} ms |',' '.join(f'{x[0]:+d}ms×{x[2]:.2f}' for x in r),flush=True)
g0=[f[2][k][0] for f in fin for k in(0,) if f[2][k][2]>2.5];print('golpe grave respecto de la marca, vídeos con pico claro: n',len(g0),'mediana',np.median(g0),'p10-90',np.percentile(g0,[10,90]))
print('temblor mediano',np.median([f[0] for f in fin]),'sd mediana',np.median([f[1] for f in fin]))
