exec(open(__import__('os').environ['S']+'/filtra.py',encoding='utf8').read().split("if __name__")[0])
def dos(R,U,W=False):
    def f(w,p,pr):
        a=np.sort(w[:,:,0],1);d1=a[:,1]-a[:,0];d2=a[:,2]-a[:,1];r=a[:,1].copy();r[(np.minimum(d1,d2)>R)|(np.median(w[:,:,1],1)<U)]=np.nan;return r
    return f
def larga(R,U):   # las dos ventanas largas mandan; la corta solo desempata
    def f(w,p,pr):
        a=w[:,:,0];r=np.median(a,1).copy();r[(np.abs(a[:,1]-a[:,2])>R)|(np.median(w[:,:,1],1)<U)]=np.nan;return r
    return f
if __name__=='__main__':
    X=carga();print('Praat        ',nota(X,lambda w,p,pr:pr))
    for n,g in(('tres',filtro),('dos',dos),('largas',larga)):
        for R in(50,30):
            for U in(.02,.025,.03,.032): print('%-7s %d %.3f'%(n,R,U),nota(X,g(R,U)))
