"""Compara la curva de Nāda con la que AUTRIM dibuja en el vídeo (traza_autrim.py), en hercios absolutos.
AUTRIM es otra lectura de la misma grabación, no la verdad: el acuerdo es entre dos lecturas independientes.
El desfase temporal se busca SOLO con la primera mitad de cada vídeo y se comprueba en la segunda.
Uso: python contra_autrim.py [carpeta de medidas] [--json]   (--json escribe además las trazas que lee la app)"""
import base64, csv, json, sys
from pathlib import Path
import numpy as np
from concurrent.futures import ProcessPoolExecutor
sys.stdout.reconfigure(encoding='utf-8')
RAIZ=Path(__file__).resolve().parents[2]; P=RAIZ/'Laboratorio/Nada-ragas'
def traza(k):
    z=np.load(P/'traza-autrim'/(k+'.npz')); return z['c'].astype(float),z['alto'].astype(float),z
def nuestra(f):
    m=json.loads(Path(f).read_bytes()); d=lambda k,t:np.frombuffer(base64.b64decode(m[k]),t).astype(float)
    c=d('c','<i2')/10; c[c<-3000]=np.nan; e=d('e',np.uint8).astype(int); p=None
    q=next((q for q in('contraste_cents10','praat_cents10') if q in m),None)   # segundo medidor propio, o PRAAT en medidas antiguas
    if q: p=d(q,'<i2')/10; p[p<-3000]=np.nan
    return m,c,e,p
def mueve(a,s,n):
    """a retrasada s segundos, sobre la rejilla de n centésimas; no interpola a través de huecos"""
    s=np.asarray(s); x=np.arange(n)-s*100; j=np.floor(x).astype(int); f=x-j; ok=(j>=0)&(j+1<len(a)); o=np.full(n,np.nan); o[ok]=a[j[ok]]*(1-f[ok])+a[j[ok]+1]*f[ok]; return o
def desfase(a,c,e,i0,i1):
    x=i0+np.flatnonzero(e[i0:i1]==1)[::4]; y=c[x]
    def coste(s):
        u=x-s*100; j=np.floor(u).astype(int); f=u-j; ok=(j>=0)&(j+1<len(a)); d=np.abs(a[j[ok]]*(1-f[ok])+a[j[ok]+1]*f[ok]-y[ok]); d=d[~np.isnan(d)]; return np.mean(np.minimum(d,100)) if len(d)>300 else 999
    g=np.arange(-2,2.001,.05); s=g[np.argmin([coste(x) for x in g])]; g=np.arange(s-.06,s+.061,.005); return float(g[np.argmin([coste(x) for x in g])])
def reloj(a,c,e,va,s0):
    """desfase que cambia despacio (algunos dibujos se adelantan o atrasan hasta 0,1 s): un valor cada 30 s, suavizado"""
    n=len(c); T=[];S=[]
    for i in range(0,n,3000):
        k=min(n,i+3000); x=i+np.flatnonzero((e[i:k]==1)&va[i:k])[::3]
        if len(x)<250: continue
        g=np.arange(s0-.25,s0+.251,.01); y=c[x]; b=[]
        for s in g:
            u=x-s*100; j=np.clip(np.floor(u).astype(int),0,len(a)-2); f=u-j; d=np.abs(a[j]*(1-f)+a[j+1]*f-y); d=d[~np.isnan(d)]; b.append(np.mean(np.minimum(d,100)) if len(d)>200 else 999)
        if min(b)<50: T.append((i+k)/2); S.append(g[int(np.argmin(b))])
    if len(T)<3: return np.full(n,s0)
    S=np.array([np.median(S[max(0,i-1):i+2]) for i in range(len(S))]); return np.interp(np.arange(n),T,S)
def compara(k,med,sa_eje):
    m,c,e,p=nuestra(med); a,alto,z=traza(k); n=len(c); sa=m['sa']; a=a+1200*np.log2(sa_eje/sa)
    # El rótulo en Hz no siempre casa con el sonido (Basant mukhari dice 139 y suena en 131): se busca qué Sa hace
    # coincidir la curva dibujada con el audio, por el pico del histograma de diferencias, sin suponer el rótulo.
    va0=np.zeros(n,bool); w=min(n,len(z['valido'])); va0[:w]=z['valido'][:w]; d0=(c-mueve(a,0,n))[(e==1)&va0]; d0=d0[~np.isnan(d0)]
    H,_=np.histogram(d0,np.arange(-1500,1501,5)); H=np.convolve(H,np.ones(7),'same'); g0=float(-1500+5*H.argmax()+2.5); pico=H.max()/max(1,len(d0)); a=a+g0
    s=desfase(a,c,e,0,n//2); s2=desfase(a,c,e,n//2,n)
    i=np.arange(n)-int(round(s*100)); w=(i>=0)&(i<len(z['valido'])); va=np.zeros(n,bool); va[w]=z['valido'][i[w]]   # solo donde el vídeo enseña la curva
    s0=s; s=reloj(a,c,e,va,s0); b=mueve(a,s,n); h=np.nan_to_num(mueve(alto,s,n),nan=999)
    son=(e>0)&va; ta=~np.isnan(b)&va; q=son&ta; d=c-b
    af=float(np.median(d[q&(e==1)&(np.abs(d)<50)])) if (q&(e==1)).sum()>50 else 0.   # redondeo del Sa del eje a 1 Hz
    D=np.abs(d-af); plano=h<35
    r=dict(k=k,minutos=va.sum()/6000,sa=sa,sa_eje=sa_eje,sa_dibujo=sa_eje*2**((g0+af)/1200),error_rotulo=g0+af,pico=pico,desfase=s0,deriva_reloj=float(np.ptp(s)),desfase2=s2,afino=af,n=n,comunes=int(q.sum()),n_autrim=int(ta.sum()),n_nada=int(son.sum()),
      mediana_abs=float(np.median(D[q])),mediana_plano=float(np.median(D[q&plano])),a50_quieto=100*np.mean(D[q&plano]<=50),a50_rapido=100*np.mean(D[q&~plano]<=50),rapido=100*np.mean(~plano[q]),a35=100*np.mean(D[q]<=35),a50=100*np.mean(D[q]<=50),
      octava=100*np.mean((D[q]>1000)&(np.abs((D[q]+600)%1200-600)<100)),
      firme_a50=100*np.mean(D[q&(e==1)]<=50),dudosa_a50=100*np.mean(D[q&(e==2)]<=50) if (q&(e==2)).any() else np.nan,discr_a50=100*np.mean(D[q&(e==3)]<=50) if (q&(e==3)).any() else np.nan,
      nf=int((q&(e==1)).sum()),nd=int((q&(e==2)).sum()),nx=int((q&(e==3)).sum()),
      solo_nada=100*np.mean(~ta[son]),solo_autrim=100*np.mean(~son[ta]),cubre_firme=100*np.mean((e==1)[ta]&(D[ta]<=50)))
    if p is not None:
        dp=np.abs(p-b-af); w=ta&~np.isnan(p); r['praat_a50']=100*np.mean(dp[w]<=50); r['praat_cubre']=100*np.mean(~np.isnan(p)[ta])
    r['_ray']={x:[round(float(y)+float(s[min(n-1,int(y*100))]),2) for y in z[x] if 0<=y+s0<n/100-.05] for x in ('sam','khali','vibhag')}
    w=np.flatnonzero(np.diff(np.r_[0,va.astype(int),0])); r['_val']=[[round(int(a)/100,2),round(int(b_)/100,2)] for a,b_ in zip(w[::2],w[1::2]) if b_-a>50]
    b=np.where(va,b,np.nan); return r,b,af
def pond(R,k,w): 
    v=[(r[k],r[w]) for r in R if r[w]>0 and r[k]==r[k]]; return sum(a*b for a,b in v)/max(1,sum(b for _,b in v))
if __name__=='__main__':
    arg=[a for a in sys.argv[1:] if a[0]!='-']; dir_=P/(arg[0] if arg else 'medidas')
    cat=json.loads((P/'catalogo.json').read_text(encoding='utf-8-sig'))['videos']; ejes=[int(x) for x in (P/'sa-eje.txt').read_text(encoding='utf-8-sig').split()]
    sha={k:v['sha256'] for k,v in json.loads((P/'streams.json').read_text(encoding='utf-8-sig')).items()}; R=[]; vistos=set(); talas={k:v['tal'] for k,v in json.loads((RAIZ/'Nada - app/ui/autrim.json').read_text(encoding='utf-8-sig')).items()}
    L=[(v,ej) for v,ej in zip(cat,ejes) if (P/'traza-autrim'/(v['resultado'][:3]+'.npz')).exists() and (dir_/v['resultado']).exists()]
    with ProcessPoolExecutor(4) as t: H=list(t.map(compara,[v['resultado'][:3] for v,_ in L],[dir_/v['resultado'] for v,_ in L],[ej for _,ej in L]))
    for (v,ej),(r,b,af) in zip(L,H):
        k=r['k']; r['archivo']=v['archivo']; r['copia']=sha[v['archivo']] in vistos; vistos.add(sha[v['archivo']]); R.append(r)
        if '--json' in sys.argv:
            y=r['_ray']
            if 'Rupak' in talas.get(v['archivo'],''): y['sam'],y['khali']=sorted(y['sam']+y['khali']),[]; y['sam_es_khali']=True   # el ciclo de Rupak empieza en khali
            q=b+r['afino']-1200*np.log2(r['sa_dibujo']/r['sa']); q=np.where(np.isnan(q),-3200,np.clip(q,-3199,3200)); (P/'traza-autrim'/(k+'.json')).write_text(json.dumps(dict(v=1,archivo=v['archivo'],sha256=sha[v['archivo']],sa=round(r['sa_dibujo'],2),sa_rotulo=ej,n=r['n'],paso=.01,desfase=round(r['desfase'],3),c=base64.b64encode(np.round(q*10).astype('<i2').tobytes()).decode(),
                **r['_ray'],valido=r['_val'],resumen={x:round(float(r[x]),2) for x in ('comunes','mediana_abs','a35','a50','octava','solo_nada','solo_autrim','firme_a50')})),encoding='utf8')
    with (P/f'contra-autrim-{dir_.name}.csv').open('w',encoding='utf-8-sig',newline='') as f:
        ks=['archivo']+[x for x in max(R,key=len) if x!='archivo' and x[0]!='_']; w=csv.DictWriter(f,fieldnames=ks); w.writeheader(); w.writerows({a:(round(b,3) if isinstance(b,float) else b) for a,b in r.items() if a[0]!='_'} for r in R)
    U=[r for r in R if not r['copia']]
    print(f'{len(U)} vídeos sin copias · ponderado por cuadros')
    print('  acuerdo ≤50 cents: todo %.1f · firme %.1f · dudoso %.1f · discrepante %.1f'%(pond(U,'a50','comunes'),pond(U,'firme_a50','nf'),pond(U,'dudosa_a50','nd'),pond(U,'discr_a50','nx')))
    print('  ≤35: %.1f · octavas %.2f · mediana abs (mediana de vídeos) %.1f c, en notas quietas %.1f c'%(pond(U,'a35','comunes'),pond(U,'octava','comunes'),np.median([r['mediana_abs'] for r in U]),np.median([r['mediana_plano'] for r in U])))
    print('  de lo que dibuja AUTRIM, Nāda no da nada en %.1f %%, y lo da firme y a ≤50 c en %.1f %%'%(pond(U,'solo_autrim','n_autrim'),pond(U,'cubre_firme','n_autrim')))
    print('  de lo que da Nāda, AUTRIM no dibuja %.1f %%'%pond(U,'solo_nada','n_nada'))
    if any('praat_a50' in r for r in U): print('  PRAAT solo: a50 %.1f, cubre %.1f'%(np.mean([r['praat_a50'] for r in U if 'praat_a50' in r]),np.mean([r['praat_cubre'] for r in U if 'praat_a50' in r])))
    print('  desfase: mediana %.3f s, extremos %.3f a %.3f; |1ª mitad − 2ª| máx %.3f'%(np.median([r['desfase'] for r in U]),min(r['desfase'] for r in U),max(r['desfase'] for r in U),max(abs(r['desfase']-r['desfase2']) for r in U)))
    print('  notas quietas %.1f %% · movimiento rápido %.1f %% (el %.0f %% de los cuadros); reloj: deriva máx %.2f s'%(pond(U,'a50_quieto','comunes'),pond(U,'a50_rapido','comunes'),pond(U,'rapido','comunes'),max(r['deriva_reloj'] for r in U)))
    for r in sorted(U,key=lambda r:r['a50'])[:14]: print('   %s %-42s a50 %.1f firme %.1f oct %.1f solo_autrim %.1f sa %.1f/%d dibujo %.1f desf %.2f/%.2f'%(r['k'],r['archivo'].split('/')[1][:42],r['a50'],r['firme_a50'],r['octava'],r['solo_autrim'],r['sa'],r['sa_eje'],r['sa_dibujo'],r['desfase'],r['desfase2']))
    print('rótulo ≠ sonido (>15 c):',[(r['k'],r['archivo'].split('/')[0],r['sa_eje'],round(r['sa_dibujo'],1),round(r['error_rotulo'])) for r in U if abs(r['error_rotulo'])>15])
    dc=lambda r,b:(1200*np.log2(r['sa']/r[b])+600)%1200-600
    for b in ('sa_eje','sa_dibujo'): print('Sa medido frente a',b,': ≤50 c absoluto',sum(abs(1200*np.log2(r['sa']/r[b]))<=50 for r in U),'· por clase',sum(abs(dc(r,b))<=50 for r in U),'de',len(U),[(r['archivo'].split('/')[0],round(dc(r,b))) for r in U if abs(dc(r,b))>50])
