"""Color de la voz a lo largo del tiempo, con acompañamiento. Mide cada armónico siguiendo la altura (también en los deslizamientos) y resta el fondo, medido entre armónico y armónico.
python color.py reales <salida> [segundos por tramo]      -> vídeos de la biblioteca, tres tramos cada uno
python color.py wav <salida> <audio.wav> <medida.json>...  -> piezas de Nāda"""
import sys,os,glob,json,base64,subprocess,numpy as np
from multiprocessing import Pool
SR=16000;W=800;HOP=320;R=os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..'))
BA=np.array([350,500,700,950,1250,1600,2050,2600,3200,3900.]);bark=lambda f:26.81*f/(1960+f)-.53
def audio(f,a,d): return np.frombuffer(subprocess.run(['ffmpeg','-v','error','-ss',str(a),'-t',str(d),'-i',f,'-ac','1','-ar',str(SR),'-f','f32le','-'],capture_output=True).stdout,np.float32)
def medida(f):
    D=json.load(open(f,encoding='utf8'));de=lambda k,t:np.frombuffer(base64.b64decode(D[k]),t);return de('c','<i2')/10.,de('e',np.uint8),D['sa']
def mide(x,c,e,sa,t0=0):
    """t0: segundo de la medida en que empieza x"""
    n=len(x);win=np.hanning(W);O=[];i0=int(round(t0*100));m=len(x)*100//SR;c=c[i0:i0+m];e=e[i0:i0+m];ok=e==1;tm=np.arange(len(c))/100
    if ok.sum()<50: return np.zeros((0,16))
    cc=np.interp(tm,tm[ok],c[ok]);f=sa*2**(cc/1200);ts=np.arange(n)/SR;fi=np.interp(ts,tm,f);ph=np.cumsum(fi)/SR*2*np.pi;run=0;ant=-9
    for q in range(W//2,n-W//2,HOP):
        j=int(round(q*100/SR))
        if j<3 or j+4>len(ok) or not ok[j-2:j+3].all(): continue
        f0=f[j];K=int(min(45,4300//f0));p=ph[q-W//2:q+W//2];y=x[q-W//2:q+W//2]*win;k=np.arange(1,2*K+2)*.5
        E=np.exp(-1j*np.outer(k,p));P=np.abs(E@y)**2*(2/win.sum())**2;H=P[1::2];B=(P[0:-1:2]+P[2::2])/2;S=np.maximum(H-B,H*.05);fr=np.arange(1,K+1)*f0;rel=np.clip((H-B)/H,0,1)
        w=np.exp(-.5*((bark(BA)[:,None]-bark(fr)[None])/.8)**2)*(rel>.5)+1e-9;env=(w*10*np.log10(S+1e-12)).sum(1)/w.sum(1);fia=w.sum(1)
        env[fia<.25]=np.nan;L=10*np.log10(S.sum()+1e-12);tot=10*np.log10(H.sum()/B.sum()+1e-9)
        if tot<6: continue
        if j-ant>4: run+=1
        ant=j;O.append(np.r_[j/100+t0,run,f0,L,tot,slope(cc,j),env-L])
    return np.array(O) if O else np.zeros((0,16))
def slope(c,j): return abs(c[j+3]-c[j-3])/.06
def un(a):
    out,f,mj,tr=a
    if os.path.exists(out): return
    c,e,sa=medida(mj);X=[]
    for z,(t,d) in enumerate(tr):
        o=mide(audio(f,t,d),c,e,sa,t);o=o.copy();o[:,1]+=z*10000;X.append(o)
    np.save(out,np.concatenate(X))
if __name__=='__main__':
    sal=sys.argv[2];os.makedirs(sal,exist_ok=True);J=[]
    if sys.argv[1]=='reales':
        for g in glob.glob(R+'/Nada - Estudio/Datos/biblioteca/*.ficha.json'):
            F=json.load(open(g,encoding='utf8'));mj=g.replace('.ficha','.medida');n=json.load(open(mj,encoding='utf8'))['n']/100;d=float(sys.argv[3]) if len(sys.argv)>3 else 40
            v=F['musico'].replace('Chakravarty','Chakrabarty').replace('Mashkoor Khan','Mashkoor Ali Khan').replace('Saharabuddhe','Sahasrabuddhe');J.append((f"{sal}/{v.replace(' ','_')}__{F['raga'].replace(' ','_')}__{F['id'][:6]}.npy",F['ruta'],mj,[(n*z,d) for z in (.15,.45,.72)]))
    else:
        for w,mj in zip(sys.argv[3::2],sys.argv[4::2]): J.append((f"{sal}/{os.path.basename(w)[:-4]}.npy",w,mj,[(0,600)]))
    with Pool(5) as p: p.map(un,J,chunksize=1)
    print(len(J),'medidos')
