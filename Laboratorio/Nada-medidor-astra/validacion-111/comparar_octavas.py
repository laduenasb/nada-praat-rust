import sys;sys.argv=[''];exec(open(__file__.replace('an2.py','arb.py'),encoding='utf8').read().split("if __name__")[0]);import os
V={};tot={}
for k in sorted(T):
    if k=='054': continue
    A=json.load(open(W+'referencia/'+T[k]['autrim'],encoding='utf8'));a=d(A['c'])/10.;a=np.where(a<-3000,np.nan,a);v=[]
    for D in('verificada/','final111/'):
        M=json.load(open('D:/Nada-pruebas/'+D+k+'.json'));c=d(M['c'])/10.+1200*np.log2(M['sa']/A['sa']);e=d(M['e'],np.uint8);n=min(len(c),len(a));c,e=c[:n],e[:n];z=a[:n];g=~np.isnan(z);D1=abs(c-z);v.append((c,e))
        r=[g.sum()]+[x for s in((e==1),(e>0)) for x in((g&s).sum(),(g&s&(D1<50)).sum(),(g&s&(abs(D1-1200)<50)).sum())]
        for gr in('todos','Bhawalkar' if 'Bhaw' in T[k]['musico'] else 'los otros diez'): tot.setdefault((gr,D),np.zeros(7));tot[(gr,D)]+=r
    (c0,e0),(c1,e1)=v;m=min(len(c0),len(c1),len(z));f=abs(c1[:m]-c0[:m]-1200)<20;V[k]=(f.sum(),(f&(abs(c1[:m]-z[:m])<50)).sum(),(f&(abs(c0[:m]-z[:m])<50)).sum(),(f&np.isnan(z[:m])).sum())
for q,r in tot.items(): print(q,f'firme cubre {100*r[1]/r[0]:.2f} <50 {100*r[2]/r[1]:.3f} octava {100*r[3]/r[1]:.3f} | todo cubre {100*r[4]/r[0]:.2f} <50 {100*r[5]/r[4]:.3f} octava {100*r[6]/r[4]:.3f} aciertos/ref {100*r[5]/r[0]:.3f}')
for n,F in(('Bhawalkar',lambda k:'Bhaw' in T[k]['musico']),('otros',lambda k:'Bhaw' not in T[k]['musico'])): print(n,'cambiados, aciertan, estropean, sin ref',np.sum([V[k] for k in V if F(k)],0))
print('peores',sorted(((int(v[2]),k,T[k]['musico'],tuple(map(int,v))) for k,v in V.items()),reverse=True)[:6])
