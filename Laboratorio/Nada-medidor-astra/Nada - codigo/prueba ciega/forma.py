# python forma.py etiqueta sa archivo ini fin : forma grande de una interpretación, en tramos de 30 s.
# foco = nota con más tiempo; ambito = percentiles 3-97; suena = parte cantada; frases por minuto; vuelve = parecido de cada frase con alguna de las 12 anteriores
import sys,os,json,numpy as np
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from extraer import carga,curva
def tr(a):
    f,t,sa=a;x=carga(f,t,30);c,e,v,L=curva(x,sa);F=[];i=0
    while i<len(v):
        j=i
        while j<len(v) and v[j]==v[i]:j+=1
        if v[i] and j-i>60:F.append(c[i:j:4])
        i=j
    return t,c[v],float(v.mean()),F
def dtw(a,b):
    # distancia media en cents, con tiempo elástico hasta un factor 2
    n=40;A=np.interp(np.linspace(0,1,n),np.linspace(0,1,len(a)),a);B=np.interp(np.linspace(0,1,n),np.linspace(0,1,len(b)),b)
    D=np.minimum(np.abs(A[:,None]-B[None]),300);M=np.full((n+1,n+1),1e9);M[0,0]=0
    for i in range(1,n+1):
        for j in range(max(1,i-9),min(n,i+9)+1):M[i,j]=D[i-1,j-1]+min(M[i-1,j-1],M[i-1,j],M[i,j-1])
    return M[n,n]/n
def analiza(sa,f,ini,fin):
    with ProcessPoolExecutor(8) as ex:R=list(ex.map(tr,[(f,t,sa) for t in np.arange(ini,fin-29,30)]))
    o=[];prev=[]
    for t,c,s,F in R:
        if len(c)<200:o.append(dict(t=t,foco=None,suena=s));continue
        h=np.bincount(np.clip(np.round(c/100).astype(int)+12,0,40),minlength=41);ve=[]
        for q in F:
            if len(q)<20 or np.ptp(q)<150:continue
            if len(prev)>=6:ve.append(min(dtw(q,p) for p in prev[-12:]))
            prev.append(q)
        o.append(dict(t=float(t),foco=int(h.argmax())-12,med=float(np.median(c)),bajo=float(np.percentile(c,3)),alto=float(np.percentile(c,97)),suena=s,frases=2*len(F),vuelve=[float(x) for x in ve]))
    return o
if __name__=='__main__':
    et,sa=sys.argv[1],float(sys.argv[2]);R=analiza(sa,sys.argv[3],float(sys.argv[4]),float(sys.argv[5]));json.dump(R,open(et+'.fo.json','w'))
    ok=[r for r in R if r['foco'] is not None];n=len(ok);D=[ok[i*n//10:(i+1)*n//10] or ok[-1:] for i in range(10)];m=lambda k:' '.join('%5.0f'%np.median([r[k] for r in d]) for d in D);W=[x for r in ok for x in r['vuelve']]
    print(f"{et}: {n} tramos\n  foco  {m('foco')}\n  bajo  {m('bajo')}\n  alto  {m('alto')}\n  suena {' '.join('%5.2f'%np.median([r['suena'] for r in d]) for d in D)}\n  frases/min {m('frases')}\n  vuelve (cents, mediana y p25) {np.median(W):.0f} {np.percentile(W,25):.0f}  iguales(<45) {np.mean(np.array(W)<45):.2f}")
