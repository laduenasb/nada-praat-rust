exec(open(__import__('os').environ['S']+'/filtra.py',encoding='utf8').read().split("if __name__")[0])
def norma(R,U,P):
    def f(w,p,pr):
        a=w[:,:,0];m=np.median(a,1);r=m.copy();q=np.median(w[:,:,1],1)*(f.sa*2**(m/1200)/139)**-P;r[(a.max(1)-a.min(1)>R)|~(q>=U)]=np.nan;return r
    return f
def nota2(X,g):
    def h(w,p,pr): return g(w,p,pr)
    o=[];Y=[]
    for x in X: Y.append(x)
    # Sa por pieza
    class Q: pass
    return Y
if __name__=='__main__':
    X=carga();SA={k:CA.nuestra(D/k)[0]['sa'] for k,*_ in X}
    import types
    def nt(g):
        r=[]
        Z=[]
        for x in X:
            g.sa=SA[x[0]] ; y=g(x[6],x[3],x[7]); Z.append(x[:3]+(y,)+x[4:])
        return nota(Z,lambda w,p,pr:p)
    for P in(0,.3,.5,.75):
        for R in(50,30):
            u=np.concatenate([(np.median(x[6][:,:,1],1)*(SA[x[0]]*2**(np.median(x[6][:,:,0],1)/1200)/139)**-P)[x[2]>0] for x in X])
            for q in(5,8,12):
                U=np.nanpercentile(u,q);print('P %.2f R %d U %.4f'%(P,R,U),nt(norma(R,U,P)))
