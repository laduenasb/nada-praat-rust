# python distingue.py A.json B.json [C.json ...] : ¿puede un clasificador separar cada grupo de A? Discriminante lineal regularizado, dejando fuera de cinco en cinco ventanas seguidas
# 50 % = no puede; 100 % = siempre. Imprime también los rasgos que más pesan
import sys,json,numpy as np
G=[json.load(open(f)) for f in sys.argv[1:]];K=[k for k in G[0][0] if k not in('irregular','suena','ambito')]
M=lambda g:np.array([[np.nan if f.get(k) is None else f[k] for k in K] for f in g],float)
def prueba(A,B):
    X=np.r_[A,B];y=np.r_[np.zeros(len(A)),np.ones(len(B))];md=np.nanmedian(X,0);X=np.where(np.isnan(X),md,X);lo,hi=np.percentile(X,[3,97],0);X=np.clip(X,lo,hi);X=(X-X.mean(0))/(X.std(0)+1e-9)
    b=np.r_[np.arange(len(A))//5,1000+np.arange(len(B))//5];s=np.zeros(len(y));ws=0
    def aj(X,y):
        m0,m1=X[y==0].mean(0),X[y==1].mean(0);C=(np.cov(X[y==0].T)+np.cov(X[y==1].T))/2;C=.6*C+.4*np.eye(len(C));w=np.linalg.solve(C,m1-m0);return w,-w@(m0+m1)/2
    for q in np.unique(b):
        t=b==q;w,c=aj(X[~t],y[~t]);s[t]=X[t]@w+c
    w,_=aj(X,y);return 50*((s[y==0]<0).mean()+(s[y==1]>0).mean()),sorted(zip(np.round(w,1),K),key=lambda z:-abs(z[0]))[:4]
for f,g in zip(sys.argv[2:],G[1:]):
    p,w=prueba(M(G[0]),M(g));print('%-18s'%f.split('/')[-1][:-5],'se distingue el %d %%'%p,' · '.join(f'{k} {a:+}' for a,k in w))
