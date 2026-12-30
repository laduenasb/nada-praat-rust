# teorias de memoria: notas = mesetas >=80 ms redondeadas. bits por nota segun el orden, prediccion adaptativa; sorpresa frente a velocidad; retorno; territorio; flecha; muelle predictivo
import sys,numpy as np
from collections import defaultdict
from leyes import *
def notas(n):
    z=np.load(f'c/{n}.npz');c,v=z['c'],z['v'];N=[];f=0
    for a,b in trozos(v):
        if b-a<25:continue
        f+=1;vel=np.abs(np.gradient(np.convolve(np.pad(c[a:b],3,'edge'),np.ones(7)/7,'valid')))*100
        for i,j in trozos(vel<200):
            if j-i>=8:
                p=int(round(np.median(c[a+i:a+j])/100))
                if N and N[-1][3]==f and N[-1][1]==p:N[-1][2]=(a+j)/100-N[-1][0];continue
                N.append([(a+i)/100,p,(j-i)/100,f])
    return N
def bits(q,K,olvido=None):
    """mezcla KT de ordenes 0..K (PPM sencillo): devuelve sorpresa por nota"""
    C=[defaultdict(lambda:defaultdict(float))for _ in range(K+1)];o=[];A=sorted(set(q));m=len(A)
    for i,x in enumerate(q):
        P=1/m
        for k in range(K+1):
            if i<k:break
            h=tuple(q[i-k:i]);D=C[k][h];t=sum(D.values());P=(D[x]+ (m**.5 if k==0 else 2)*P)/(t+(m**.5 if k==0 else 2)) if t else P
        o.append(-np.log2(P))
        for k in range(K+1):
            if i<k:break
            D=C[k][tuple(q[i-k:i])]
            if olvido:
                for y in D:D[y]*=olvido
            D[x]+=1
    return np.array(o)
def jsd(p,q):m=(p+q)/2;return .5*((p*np.log2(p/m)).sum()+(q*np.log2(q/m)).sum())
for g in sys.argv[1:]:
    R=[]
    for n in g.split('=')[-1].split('+'):
        N=notas(n);q=[x[1]for x in N];t=np.array([x[0]for x in N]);d=np.array([x[2]for x in N]);r={'n':len(q)};k=len(q)//4
        for K in(0,1,2,3):r[f'b{K}']=bits(q,K)[k:].mean()
        r['olvido']=r['b1']-bits(q,1,.93)[k:].mean()
        b=bits(q,2);i=np.arange(k,len(q)-1);ioi=np.log(np.maximum(.05,np.diff(t)))[i];s=b[i];tt=i/len(q);X=np.c_[np.ones(len(i)),tt,tt**2];re=lambda y:y-X@np.linalg.lstsq(X,y,rcond=None)[0];r['r(sorpresa,espera)']=np.corrcoef(re(s),re(ioi))[0,1];r['r(sorpresa,dur)']=np.corrcoef(re(s),re(np.log(d[i])))[0,1]
        r['bits/s']=s.sum()/(t[-1]-t[k])
        z=np.load(f'c/{n}.npz');c,v=z['c'],z['v'];H=[]
        for a in range(0,len(c)-5999,6000):x=c[a:a+6000][v[a:a+6000]];h=np.histogram(x,np.arange(-950,2451,100))[0]+.5;H.append(h/h.sum())
        r['terr1']=np.mean([jsd(H[i],H[i+1])for i in range(len(H)-5)]);r['terr5']=np.mean([jsd(H[i],H[i+5])for i in range(len(H)-5)]);r['terrΔ']=r['terr5']-r['terr1']
        # nota dominante por minuto: ¿cuánto manda y cuántos minutos seguidos?
        W=[]
        for m0 in range(int(t[-1]//60)):
            s=(t>=60*m0)&(t<60*m0+60)
            if s.sum()>4:
                w=defaultdict(float)
                for a,b2 in zip(np.array(q)[s],d[s]):w[a]+=b2
                u=max(w,key=w.get);W.append((u,w[u]/sum(w.values()),max(np.array(q)[s]),np.average(np.array(q)[s],weights=d[s])))
        r['domina']=np.mean([w[1]for w in W]);r['cambia_dom']=np.mean([a[0]!=b[0]for a,b in zip(W,W[1:])]);r['techo_sd']=np.std([w[2]for w in W]);r['centro_rango']=np.ptp([w[3]for w in W])
        # rachas: exploracion alrededor de una nota
        u=np.array(q);r['repite2']=np.mean(u[2:]==u[:-2]);
        tri=[tuple(np.diff(u[i:i+4]))for i in range(len(u)-3)];rv=lambda T:tuple(-x for x in T[::-1]);C=defaultdict(int)
        for T in tri:C[T]+=1
        r['irrev']=sum(abs(C[T]-C.get(rv(T),0))for T in list(C))/max(1,sum(C[T]+C.get(rv(T),0)for T in list(C)))
        R.append(r)
    print(g.split('=')[0].ljust(9),' '.join(f'{k}:{np.mean([r[k]for r in R]):.2f}'for k in R[0]))
