"""Auditoría sobre medidas ya exportadas. Desde Nada-medidor-astra, sin leer vídeo."""
import base64,csv,json,sys
from pathlib import Path
import numpy as np
P=Path('../Nada-ragas')
def read(f):return json.loads(f.read_bytes())
def dec(m,k):
    if k=='e':return np.frombuffer(base64.b64decode(m[k]),'u1').copy()
    y=np.frombuffer(base64.b64decode(m[k]),'<i2')/10
    y[y<-3000]=np.nan
    return y
def data(group):
    if group in ['ajuste','valida']:
        for r in csv.DictReader((P/'contra-autrim-medidas-eje.csv').open(encoding='utf-8-sig')):
            if r['copia']=='True' or any(x in r['archivo'] for x in ('uday_bhawalkar','padma_talwalkar'))!=(group=='ajuste'):continue
            k=r['k'];m=read(P/'medidas-eje'/(k+'.json'));t=read(P/'traza-autrim'/(k+'.json'))
            v=dec(t,'c')+1200*np.log2(t['sa']/m['sa'])
            ok=np.zeros(len(v),bool)
            for a,b in t['valido']:ok[round(a*100):round(b*100)]=1
            yield k,m,v,ok
    else:
        for f in sorted((P/'banco-sintetico').glob('*.json')):
            j=read(f); m=read(Path(group)/'rs'/('b_'+f.name))
            yield f.stem,m,np.array(j['v'],float)[:m['n']]+1200*np.log2(j['sa']/m['sa']),np.ones(m['n'],bool)
def runs(z):return np.flatnonzero(np.diff(np.r_[False,z,False])).reshape(-1,2)
def ensayo(c,e,p):
    for a,b in runs(e==0):
        if a>=3 and b+3<=len(c) and b-a<8 and np.ptp(c[a-1:b+1])>=9 and np.all(e[a-3:a]==1) and np.all(e[b:b+3]==1) and np.all(abs(c[a:b]-p[a:b])<=35) and np.all(abs(np.diff(c[a-1:b+1]))<=65):
            e[a:b]=2
    yield
    jumps=runs(abs(np.diff(c))>65)
    for (l,a),(b,r) in zip(jumps,jumps[1:]):
        if not (2<=b-a<=80 and abs(c[l]-c[r])<250):continue
        shift=1200 if c[l]>c[a] else -1200
        y=c[a:b+1]+shift
        if abs(c[l]-y[0])>200 or abs(c[r]-y[-1])>200 or np.ptp(y)>300:continue
        if not (e[l] in (1,2) and e[r] in (1,2)):continue
        z=e[a:b+1]>0
        if (z&(abs(p[a:b+1]-y)<=50)).sum()<max(3,z.sum()/4):continue
        c[a:b+1][z]=y[z]
        e[a:b+1][z]=np.where(abs(p[a:b+1][z]-y[z])>100,3,2)
    yield
def calc(c,e,v,ok,real):
    h=np.isfinite(v)&ok;q=(e>0)&ok;g=q&h;d=abs(c-v)
    good=d<=50 if real else d<50
    octa=(d>1000)&(abs((d+600)%1200-600)<(100 if real else 50))
    return np.array([x.sum() for x in (h,g,g&good,g&octa,q&~h,h&(e==1),h&(e==1)&good,g&(d<20))])
def fmt(x):
    h,g,y,o,s,f,t,u=x
    return ' '.join('%.4f'%(100*a/b) for a,b in [(g,h),(y,g),(o,g),(s,g+s),(f,h),(t,f),(u,g)])
if __name__=='__main__':
    for group in sys.argv[1:]:
        R=[]
        for k,m,v,ok in data(group):
            c,e,p=[dec(m,x) for x in ('c','e','praat_cents10')]
            score=lambda:calc(c,e,v,ok,group in ('ajuste','valida'))
            r=[score()]
            for _ in ensayo(c,e,p):r.append(score())
            R.append(r)
            if k in ['079','015','001','048','095'] or not k.isdigit():print(k,r[0],np.diff(r,axis=0).tolist())
        print(group,len(R))
        for x in np.sum(R,axis=0):print(x,fmt(x))
        z=np.diff(R,axis=1)
        for d in z.transpose(1,0,2):print('menos/mas aciertos',sum(d[:,2]<0),sum(d[:,2]>0),'menos/mas octavas',sum(d[:,3]<0),sum(d[:,3]>0))
