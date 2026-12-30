"""Segundo medidor propio frente a Praat, con el mismo medidor principal, el mismo Sa y la referencia congelada.
Praat ya no va en la app: su contraste sale de las medidas guardadas (medidas-eje y, para el banco, NADA_PRAAT_BANCO).
Uso: NADA_EXE=nada.exe NADA_SALIDA=carpeta NADA_PRAAT_BANCO=carpeta python segunda.py [cuántos vídeos | todos]"""
import sys,os,json,subprocess,csv,glob,base64
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor as T, ProcessPoolExecutor as PP
import numpy as np
import contra_autrim as CA, banco_rs as B
D=Path(os.environ['NADA_SALIDA']); X=os.environ['NADA_EXE']; PB=Path(os.getenv('NADA_PRAAT_BANCO','.'))
AJUSTE=9   # paso con el que se eligieron los vídeos del ajuste: no cuentan en la comprobación
def lista(n):
    ej={r['archivo']:float(r['sa_dibujo']) for r in csv.DictReader((CA.P/'contra-autrim-medidas.csv').open(encoding='utf-8-sig'))}
    V=[(v['resultado'],v['archivo'],ej[v['archivo']]) for v in json.loads((CA.P/'catalogo.json').read_text(encoding='utf-8-sig'))['videos'] if v['archivo'] in ej]
    return V if n=='todos' else V[::max(1,len(V)//int(n))]
def mide(q):
    k,a,sa=q; f=D/k
    if not f.exists(): subprocess.run([X,'--medir',a,D/('_'+k),str(sa)],check=True); (D/('_'+k)).replace(f)
def verdad(k,n):
    if k[:2]=='b_':
        v=np.array([np.nan if q is None else q for q in json.load(open(B.B+k[2:]))['v']]); return np.pad(v,(0,max(0,n-len(v))),constant_values=np.nan)[:n],np.ones(n,bool)
    a,alto,z=CA.traza(k[:-5]); m0,c0,e0,p0=CA.nuestra(CA.P/'medidas-eje'/k); va=np.zeros(n,bool); w=min(n,len(z['valido'])); va[:w]=z['valido'][:w]
    d=(c0-CA.mueve(a,0,n))[(e0==1)&va]; d=d[~np.isnan(d)]; H,_=np.histogram(d,np.arange(-1500,1501,5)); H=np.convolve(H,np.ones(7),'same'); a=a+float(-1500+5*H.argmax()+2.5); s=CA.desfase(a,c0,e0,0,n)
    i=np.arange(n)-int(round(s*100)); g=(i>=0)&(i<len(z['valido'])); va=np.zeros(n,bool); va[g]=z['valido'][i[g]]; return CA.mueve(a,s,n),va
def cuenta(k):   # por medidor: [melodía, firme, firme y bien, firme en silencio, errores del principal, errores confirmados]
    m,c,e,p=CA.nuestra(D/k); n=len(c); v,va=verdad(k,n); ref=CA.nuestra(PB/k if k[:2]=='b_' else CA.P/'medidas-eje'/k); pr=ref[3]; ok=va&~np.isnan(v); o=[]
    if k[:2]!='b_': c,e=ref[1],ref[2]   # mismo medidor principal para los dos
    for q in(p,pr):
        s=(e>0)&~((e==2)&(np.abs(c-(pr if k[:2]!='b_' else p))<=35)); f=s&(np.abs(c-q)<=35); mal=s&ok&(np.abs(c-v)>=50); o.append([ok.sum(),(f&ok).sum(),(f&ok&(np.abs(c-v)<50)).sum(),(f&va&np.isnan(v)).sum(),mal.sum(),(mal&f).sum()])
    return k,np.array(o,float)
if __name__=='__main__':
    D.mkdir(parents=True,exist_ok=True); L=[(k,CA.RAIZ/'Videos de ragas'/a,sa) for k,a,sa in lista(sys.argv[1] if len(sys.argv)>1 else 9)]+[('b_'+os.path.basename(b),b[:-5]+'_todo.wav',json.load(open(b))['sa']) for b in sorted(glob.glob(B.B+'*.json'))]
    list(T(2).map(mide,L)); aj={k for k,_,_ in lista(9)}
    with PP(6) as ex: R=list(ex.map(cuenta,[k for k,_,_ in L]))
    for t,G in(('vídeos del ajuste',[r for k,r in R if k in aj]),('vídeos no usados',[r for k,r in R if k[:2]!='b_' and k not in aj]),('banco sintético',[r for k,r in R if k[:2]=='b_'])):
        if not G: continue
        A=np.array(G); print(f'{t} ({len(G)})')
        for i,n in enumerate(('propio','Praat')):
            q=A[:,i].sum(0); print(f'  {n:7} confirma {100*q[1]/q[0]:.1f} % de la melodía, acuerdo {100*q[2]/q[1]:.2f} %, en silencio {100*q[3]/(q[1]+q[3]):.1f} %, confirma {100*q[5]/q[4]:.1f} % de los errores del principal')
        cu=A[:,:,1]/A[:,:,0]; ac=A[:,:,2]/A[:,:,1]; print(f'  por pieza gana el propio: cobertura {(cu[:,0]>cu[:,1]).sum()}, acuerdo {(ac[:,0]>ac[:,1]).sum()}, de {len(G)}')
        g=np.random.default_rng(1).integers(0,len(G),(4000,len(G))); Q=A[g].sum(1); print('  diferencia propio − Praat, intervalo del 95 %% remuestreando piezas: cobertura %+.1f a %+.1f, acuerdo %+.2f a %+.2f'%(*np.percentile(100*(Q[:,0,1]/Q[:,0,0]-Q[:,1,1]/Q[:,1,0]),[2.5,97.5]),*np.percentile(100*(Q[:,0,2]/Q[:,0,1]-Q[:,1,2]/Q[:,1,1]),[2.5,97.5])))
