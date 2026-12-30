# python alap.py nada.json voz1.json voz2.json ... : separa a Nāda de cada voz y a cada voz de las demás, con intervalo
# discriminante lineal; deja fuera bloques enteros de 26 s (y sus vecinos), iguala el peso de los grupos y repite con remuestreo de bloques
import sys,json,numpy as np
K=['entrada','posarse','notas_s','toques_s','toques_arriba','quieto','largo_est','max_est','desliz','micro','temblor_fuerza','curva_fuerza','giros_s','frase','frases','pausa','dinamica']
def lee(f):
    F=json.load(open(f));g=[(q['_g'].rsplit('@',1)[0],int(q['_g'].rsplit('@',1)[1])) for q in F];return np.array([[np.nan if q.get(k) is None else q[k] for k in K] for q in F],float),g
def auc(A,ga,B,gb):
    X=np.r_[A,B];y=np.r_[np.zeros(len(A)),np.ones(len(B))];X=np.where(np.isnan(X),np.nanmedian(X,0),X);lo,hi=np.percentile(X,[3,97],0);X=np.clip(X,lo,hi);X=(X-X.mean(0))/(X.std(0)+1e-9);g=[(0,)+q for q in ga]+[(1,)+q for q in gb];s=np.zeros(len(y))
    for q in set(g):
        t=np.array([r==q for r in g]);vec=np.array([r[:2]==q[:2] and abs(r[2]-q[2])<=1 for r in g]);U=X[~vec];v=y[~vec]
        if (v==0).sum()<4 or (v==1).sum()<4:U=X[~t];v=y[~t]
        m0,m1=U[v==0].mean(0),U[v==1].mean(0);C=(np.cov(U[v==0].T)+np.cov(U[v==1].T))/2;C=.6*C+.4*np.eye(len(C));w=np.linalg.solve(C,m1-m0);s[t]=X[t]@w-w@(m0+m1)/2
    return s[:len(A)],s[len(A):]
def ac(a,b):return 50*((a<0).mean()+(b>0).mean())
def info(a,A,ga,B,gb):
    p,q=auc(A,ga,B,gb);R=np.random.default_rng(1);o=[]
    def bl(g):
        u=sorted(set(g));return [np.array([i for i,r in enumerate(g) if r==k]) for k in u]
    x,z=bl(ga),bl(gb)
    for _ in range(300):o.append(ac(p[np.concatenate([x[i] for i in R.integers(0,len(x),len(x))])],q[np.concatenate([z[i] for i in R.integers(0,len(z),len(z))])]))
    print('%-34s %3.0f %%  [%2.0f-%2.0f]  ventanas %d/%d'%(a,ac(p,q),*np.percentile(o,[10,90]),len(p),len(q)));return ac(p,q)
if __name__=='__main__':
    N,gn=lee(sys.argv[1]);V=[(f.split('/')[-1][:-5],)+lee(f) for f in sys.argv[2:]]
    m=[info('Nada / '+n,X,g,N,gn) for n,X,g in V];print('media %.0f %%'%np.mean(m));
    if '-v' in sys.argv or len(V)>1 and __import__('os').environ.get('REAL'):
        for i in range(len(V)):
            for j in range(i):info(V[j][0]+' / '+V[i][0],*V[j][1:],*V[i][1:])
    print('%-15s %6s'%('rasgo','Nada'),*['%16s'%n[:14] for n,_,_ in V])
    for j,k in enumerate(K):
        a=N[:,j];r=['%6.2f (%.2f)'%(np.nanmedian(X[:,j]),np.nanmean([(np.sum(a>x)+.5*np.sum(a==x))/np.sum(~np.isnan(a)) for x in X[:,j] if x==x])) for _,X,_ in V];print('%-15s %6.2f'%(k,np.nanmedian(a)),*['%16s'%q for q in r])
