import sys,os,json,subprocess,glob; sys.path.insert(0,os.path.abspath('pruebas'));sys.argv=[sys.argv[0]]+sys.argv[1:]
nom=sys.argv[1];os.environ['NADA_SALIDA']='D:/Nada-pruebas/'+nom;os.environ.setdefault('NADA_EXE',os.environ['S']+'/exe/vol.exe')
import numpy as np, segunda as G, contra_autrim as CA, banco_rs as B
from concurrent.futures import ThreadPoolExecutor as T, ProcessPoolExecutor as PP
D=G.S
def corre(q):
    k,a,sa=q
    if not (D/(k+'.f32')).exists(): subprocess.run([G.X,'--medir',a,D/k,'x',str(sa)],check=True,env={**os.environ,'NADA_VOLCADO':str(D/(k+'.f32'))})
def verdad(k,sa,n):
    if k.startswith('b_'):
        v=np.array([np.nan if q is None else q for q in json.load(open(B.B+k[2:]))['v']]);v=np.pad(v,(0,max(0,n-len(v))),constant_values=np.nan)[:n];return v,np.ones(n,bool)
    a,alto,z=CA.traza(k[:-5]);m0,c0,e0,p0=CA.nuestra(CA.P/'medidas-eje'/k);va0=np.zeros(n,bool);w=min(n,len(z['valido']));va0[:w]=z['valido'][:w]
    d=c0-CA.mueve(a,0,n);d=d[(e0==1)&va0];d=d[~np.isnan(d)];H,_=np.histogram(d,np.arange(-1500,1501,5));H=np.convolve(H,np.ones(7),'same');a=a+float(-1500+5*H.argmax()+2.5);s=CA.desfase(a,c0,e0,0,n)
    i=np.arange(n)-int(round(s*100));g=(i>=0)&(i<len(z['valido']));va=np.zeros(n,bool);va[g]=z['valido'][i[g]];return CA.mueve(a,s,n),va
def datos(q):
    k,sa=q;m,c,e,p=CA.nuestra(D/k);n=len(c);v,va=verdad(k,sa,n);w=np.fromfile(D/(k+'.f32'),'<f4').reshape(n,-1,2);fz=np.frombuffer(__import__('base64').b64decode(m['f']),np.uint8).astype(float)
    pr=None
    if not k.startswith('b_'): _,c0,e0,pr=CA.nuestra(CA.P/'medidas-eje'/k)
    else:
        m0=json.load(open('D:/Nada-pruebas/praat-banco/rs/'+k)); x=np.frombuffer(__import__('base64').b64decode(m0['praat_cents10']),'<i2')/10 if 'praat_cents10' in m0 else np.full(n,np.nan); pr=np.where(x<-3000,np.nan,x)
    return k,c,e,p,v,va,w,pr,fz
def carga():
    D.mkdir(parents=True,exist_ok=True);L=[(k,CA.RAIZ/'Videos de ragas'/a,sa) for k,a,sa in G.lista(sys.argv[2] if len(sys.argv)>2 else 9)]
    L+=[('b_'+os.path.basename(b),b[:-5]+'_todo.wav',json.load(open(b))['sa']) for b in sorted(glob.glob(B.B+'*.json'))];list(T(2).map(corre,L))
    with PP(6) as ex: return list(ex.map(datos,[(k,sa) for k,_,sa in L]))
def nota(X,f):   # firme: cobertura, acuerdo, y cuadros firmes donde la verdad calla
    o=[]
    for g in(0,1):
        q=np.zeros(5)
        for k,c,e,p,v,va,w,pr,fz in X:
            if k.startswith('b_')!=bool(g): continue
            s=(e>0)&~((e==2)&(np.abs(c-p)<=35)); r=f(w,p,pr); ok=va&~np.isnan(v); fi=s&(np.abs(c-r)<=35); q+=[ok.sum(),(fi&ok).sum(),(fi&ok&(np.abs(c-v)<50)).sum(),(fi&va&np.isnan(v)).sum(),(s&ok).sum()]
        o.append('cubre %.1f acierta %.2f en silencio %.1f'%(100*q[1]/q[0],100*q[2]/q[1],100*q[3]/(q[1]+q[3])))
    return ' | banco '.join(o)
def filtro(R,U,F=0):
    def f(w,p,pr):
        a=w[:,:,0];r=np.median(a,1).copy();r[(a.max(1)-a.min(1)>R)|(np.median(w[:,:,1],1)<U)]=np.nan;return r
    return f
if __name__=='__main__':
    X=carga();print('Praat          ',nota(X,lambda w,p,pr:pr));print('sin filtro     ',nota(X,lambda w,p,pr:p))
    u=np.concatenate([np.median(x[6][:,:,1],1)[(x[2]>0)] for x in X]);qs=np.percentile(u,[0,5,10,20]);print('fuerza',qs)
    for R in(1e9,100,50,30,20):
        for U in qs: print('R %5.0f U %.3f'%(min(R,99999),U),nota(X,filtro(R,U)),flush=True)
