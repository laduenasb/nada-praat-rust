# territorio por minutos: nota dominante (grado con octava), su cuota, y JSD segun la distancia en minutos
import sys,numpy as np
def H(p):p=p[p>0];return -(p*np.log2(p)).sum()
def hist(c,v,n=6000):
    o=[]
    for i in range(0,len(c)-n+1,n):
        x=c[i:i+n][v[i:i+n]]
        o.append(np.bincount(np.clip(np.round(x/100).astype(int)+24,0,60),minlength=61)/len(x) if len(x)>600 else None)
    return o
if __name__=='__main__':
    det='-d' in sys.argv
    for g in [a for a in sys.argv[1:] if a!='-d']:
        J={k:[]for k in(1,2,3,5,8)};D=[];S=[]
        for w in g.split('=')[-1].split(','):
            h=[]
            for n in w.split('+'):z=np.load(f'c/{n}.npz');h+=hist(z['c'],z['v'])
            for k in J:
                for a,b in zip(h,h[k:]):
                    if a is not None and b is not None:J[k].append(H((a+b)/2)-(H(a)+H(b))/2)
            D+=[x.max()for x in h if x is not None];s=' '.join(('%d:%.0f'%(x.argmax()-24,100*x.max()))if x is not None else '-' for x in h)
            if det:print('   ',w[:12],s)
        print(g.split('=')[0][:9].ljust(9),'JSD por minutos',' '.join(f'{k}:{np.mean(x):.2f}'for k,x in J.items() if x),'cuota dominante %.2f'%np.mean(D))
