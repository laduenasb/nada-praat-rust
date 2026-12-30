# python bloques.py reales=... nada=... [otra=...] : cada ley por bloques de 5 min. AUC = probabilidad de que un bloque de Nada supere a uno real (50 = iguales); dejando fuera cada grabacion
import sys,numpy as np,warnings;warnings.filterwarnings('ignore')
from leyes import *
def extra(c,e,v):
    o={};db=20*np.log10(np.maximum(e,1e-3));T=[(a,b)for a,b in trozos(v)if b-a>=40]
    for n,l in((3,'30ms'),(10,'100ms'),(40,'400ms')):
        d=np.concatenate([c[a+n:b]-c[a:b-n]for a,b in T if b-a>n+5]);o['flecha_'+l]=(d**3).mean()/((d**2).mean()**1.5)
    d=np.concatenate([db[a+10:b]-db[a:b-10]for a,b in T]);o['flecha_dB']=(d**3).mean()/((d**2).mean()**1.5)
    N=[];
    for a,b in T:
        for i,j in mesetas(c[a:b]):
            if j-i>=20:N.append((a+i,np.median(c[a+i:a+j]),j-i))
    s=[t/100 for t,p,_ in N if abs((p+600)%1200-600)<60];o['vuelta_Sa_med']=np.median(np.diff(s)) if len(s)>5 else np.nan;o['vuelta_Sa_cv']=np.std(np.diff(s))/np.mean(np.diff(s)) if len(s)>5 else np.nan
    # territorio: ámbito por minuto y centro que viaja
    q=[np.percentile(c[i:i+3000][v[i:i+3000]],[10,50,90])for i in range(0,len(c)-2999,3000)if v[i:i+3000].sum()>600];q=np.array(q);o['ambito_30s']=np.median(q[:,2]-q[:,0]);o['centro_viaja']=np.abs(np.diff(q[:,1])).mean();o['centro_sd']=q[:,1].std()
    fin=[c[a:b][-15:].mean()-np.median(c[a:b])for a,b in T if b-a>80];o['caida_final']=np.median(fin);o['frase_pico_pos']=np.median([(np.argmax(c[a:b]))/(b-a)for a,b in T if b-a>80])
    G=[]
    for a,b in T:
        x=c[a:b];E=extremos(x,40)
        for i,j in zip(E,E[1:]):
            y=x[i:j+1];d=y[-1]-y[0]
            if 150<=abs(d)<1100 and 14<=j-i<=200:q=np.maximum.accumulate((y-y[0])/d);lo,hi=np.searchsorted(q,[.1,.9]);G.append((abs(d),(hi-lo)/100))
    G=np.array(G);a=G[(G[:,0]<300)&(G[:,1]>=.1),1];b=G[(G[:,0]>=400)&(G[:,1]>=.1),1];o['T_grande/chico']=np.median(b)/np.median(a) if len(b)>4 else np.nan;return o
def bl(n):
    z=np.load(f'{D}/c/{n}.npz');c,e,v=z['c'],z['e'],z['v'];r=[]
    for i in range(0,len(c)-24000,30000):
        s=slice(i,i+30000)
        if v[s].mean()<.3:continue
        r.append({**mide(c[s],e[s],v[s]),**extra(c[s],e[s],v[s])})
    return r
auc=lambda x,y:np.nan if len(x)<3 or len(y)<3 else 100*np.mean([(a<b)+.5*(a==b)for a in x for b in y])
g=[a.split('=')for a in sys.argv[1:]];B=[(n,[ [bl(x) for x in w.split('+')] for w in s.split(',')])for n,s in g] # coma separa grabaciones
B=[(n,[sum(w,[])for w in W])for n,W in B];K=list(B[0][1][0][0])
print(' '*18+'por grabacion (mediana)'.ljust(12*len(B[0][1]))+''.join(f'{n+" med":>12}{"AUC":>5}{"peor":>5}'for n,_ in B[1:]))
val=lambda L,k:[q[k]for q in L if np.isfinite(q.get(k,np.nan))]
keys=sorted({k for w in B[0][1]for q in w for k in q},key=lambda k:-max(abs((auc(sum([val(w,k)for w in B[0][1]],[]),sum([val(w,k)for w in b[1]],[]))or 50)-50)for b in B[1:2]))
for k in keys:
    R=[val(w,k)for w in B[0][1]];s=f'{k:18}'+''.join(f'{np.median(r) if r else np.nan:9.2f}'for r in R)
    for n,W in B[1:]:
        N=sum([val(w,k)for w in W],[]);a=auc(sum(R,[]),N);l=[auc(r,N)for r in R if len(r)>2];p=min(l,key=lambda x:abs(x-50))if l and(min(l)>50 or max(l)<50) else 50;s+=f'{np.median(N):12.2f}{a:5.0f}{p:5.0f}'
    print(s)
