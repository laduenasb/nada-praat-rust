"""Compara el color medido con color.py. python color_juez.py <reales> <nada> [otra...]"""
import sys,glob,os,numpy as np,collections
BA=[350,500,700,950,1250,1600,2050,2600,3200,3900];LAG=[(3,'0,06 s'),(10,'0,2 s'),(30,'0,6 s'),(100,'2 s')]
def rasgos(X):
    X=X[X[:,5]<1500]; E=X[:,6:].copy(); ref=np.nanmean(E[:,:8],1);E-=ref[:,None]; o={}  # forma del color, sin nivel
    if len(X)<400: return None
    for i,b in enumerate(BA): o[f'media {b}']=np.nanmedian(E[:,i])
    for i,b in enumerate(BA[:9]): o[f'varía {b}']=np.nanstd(E[:,i])
    q=np.round(X[:,0]*50).astype(int);pos={(k):i for i,k in enumerate(q)};quieto=X[:,5]<250
    for l,n in LAG:
        P=[(i,pos[k+l]) for i,k in enumerate(q) if k+l in pos and (l>=100 or X[i,1]==X[pos[k+l],1])];P=np.array(P);
        if len(P)<50: o['cambia '+n]=o['cambia mucho '+n]=np.nan;continue
        # misma altura (medio semitono): así no cuenta el paso de los armónicos por los formantes
        s=abs(np.log2(X[P[:,1],2]/X[P[:,0],2]))*12<.5;P=P[s];D=E[P[:,1],1:8]-E[P[:,0],1:8];d=np.sqrt(np.nanmean(D**2,1));o['cambia '+n]=np.nanmedian(d);o['cambia mucho '+n]=np.nanpercentile(d,90)
        if l==3:
            o['saltos >6 dB por s']=np.nansum((d[1:]>6)&(d[:-1]<=6))/(len(d)*.02)
    # frontera entre tramos con voz: ¿cambia la vocal de un tramo a otro?
    L=X[:,3];hi=np.nanmean(E[:,7:9],1);r=[];g=[]
    for k in np.unique(X[:,1]):
        m=X[:,1]==k
        if m.sum()>25 and L[m].std()>1.5: r.append(np.polyfit(L[m],hi[m],1)[0])
    o['agudo por dB de fuerza']=np.nanmedian(r) if r else np.nan
    C=E[:,1:8];C=C[~np.isnan(C).any(1)]
    if len(C)>200: w=np.linalg.eigvalsh(np.cov(C.T))[::-1];o['dimensiones del color']=w.sum()**2/(w**2).sum()
    o['voz sobre fondo dB']=np.median(X[:,4]);o['altura Hz']=np.median(X[:,2]);return o
def lee(d): 
    T={}
    for f in sorted(glob.glob(d+'/*.npy')):
        r=rasgos(np.load(f))
        if r: T[os.path.basename(f)[:-4]]=r
    return T
if __name__=='__main__':
    R=lee(sys.argv[1]);R={k:v for k,v in R.items() if 'Bhawalkar' not in k};K=list(next(iter(R.values())));V=[lee(d) for d in sys.argv[2:]];mu=collections.defaultdict(list);[mu[k.split('__')[0]].append(v) for k,v in R.items()]
    hombres=[m for m in mu if np.median([v['altura Hz'] for v in mu[m]])<270];print('reales',len(R),'voces graves:',hombres)
    A=lambda L,k:np.nanmean([v.get(k,np.nan) for v in L])
    print(f"{'':26}{'todos':>7}{'graves':>7}{'   (de a a)':>14}",*[f'{os.path.basename(d.rstrip("/"))[:9]:>9}' for d in sys.argv[2:]])
    for k in K:
        m=[A(mu[x],k) for x in mu];h=[A(mu[x],k) for x in hombres];print(f"{k:26}{np.mean(m):7.2f}{np.mean(h):7.2f} {min(m):6.1f} {max(m):6.1f}",*[f'{A(list(v.values()),k):9.2f}' for v in V])
    # ¿se distingue una pieza entera por el color? Se deja fuera un cantante y un raga cada vez. 50 % = no. Sin los rasgos que dependen de la mezcla o la altura
    fs=[k for k in K if k not in('voz sobre fondo dB','altura Hz')];M=lambda D:np.array([[v.get(k,np.nan) for k in fs] for v in D],float);X=M(R.values());G=np.array([k.split('__')[0] for k in R]);m,s=np.nanmean(X,0),np.nanstd(X,0)+1e-9;Z=lambda Q:np.clip(np.nan_to_num((Q-m)/s),-6,6);X=Z(X)
    au=lambda p,n:np.mean(p[:,None]>n[None]);w_=lambda P,Q:np.linalg.solve(np.cov(np.r_[P-P.mean(0),Q-Q.mean(0)].T)+1.*np.eye(P.shape[1]),P.mean(0)-Q.mean(0))
    print('un cantante frente a los demás, medio y medio:',f"{100*np.mean([au(X[i[1::2]]@(w:=w_(X[i[::2]],X[k[::2]])),X[k[1::2]]@w) for g in set(G) for i,k in[(np.where(G==g)[0],np.where(G!=g)[0])] if len(i)>=6]):.0f} %")
    for d,v in zip(sys.argv[2:],V):
        Y=Z(M(v.values()));n=np.arange(len(Y));print(f"{os.path.basename(d.rstrip('/')):8} se separa {100*np.mean([au(X[G==g]@(w:=w_(X[G!=g],Y[n!=r])),Y[n==r]@w) for g in set(G) for r in n]):.0f} % · distancia media {np.sqrt((Y**2).mean(1)).mean():.2f} (cantantes {np.sqrt((X**2).mean(1)).mean():.2f}) · lo que más:",', '.join(f'{fs[i]} {Y.mean(0)[i]:+.1f}' for i in np.argsort(-abs(Y.mean(0)))[:4]))
