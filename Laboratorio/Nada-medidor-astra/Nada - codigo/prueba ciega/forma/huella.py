# huella.py nada=arch:ini:fin,... : 34 rasgos de la forma del sonido. Cuenta cuántos caen fuera del rango de las grabaciones reales y cuánto
import sys,os,json,numpy as np
from formas import carga,golpes,SR,H,BD
from concurrent.futures import ThreadPoolExecutor
def rasgos(x):
    on,T,E,C=golpes(x);d={};dt=H/SR;R={k:[] for k in('sub','sub3','c30','c100','c200','a30','a100','a200','br','lazo','pic')}
    for i,z in zip(on,on[1:]+[len(T)]):
        k=i+int(np.argmax(T[i:i+8]));A=E[2]
        if k<6 or k+3>=len(T):continue
        R['sub'].append(T[k]-T[max(0,i-6):i].min());R['sub3'].append(A[k]-A[max(0,i-6):i].min());R['pic'].append(T[k])
        for t in(30,100,200):
            j=k+int(t/1000/dt)
            if j<z-3:R['c%d'%t].append(T[j]-T[k]);R['a%d'%t].append(A[j]-A[k])
        j=min(z-2,k+int(.2/dt));j0=max(0,k-6)
        if j-j0>8:u=T[j0:j]-T[j0:j].mean();w=(C[j0:j]-C[j0:j].mean())/200;R['br'].append((C[k]-C[j-1]));R['lazo'].append(.5*np.sum(u[:-1]*w[1:]-u[1:]*w[:-1])/(np.ptp(u)*np.ptp(w)+1e-6))
    for k,v in R.items():
        if k!='pic':d[k]=np.median(v) if len(v)>5 else np.nan
    d['acento']=np.std(np.diff(R['pic']));io=np.diff(on)*dt;d['ritmo']=len(on)*SR/len(x);d['io_cv']=np.std(io)/np.mean(io);d['io_med']=np.median(io)
    q=np.array([np.percentile(T[w:w+400],[98,50,10]) for w in range(0,len(T)-400,200)]);d['pico']=np.median(q[:,0]-q[:,1]);d['valle']=np.median(q[:,1]-q[:,2])
    for n,e in zip('gmaA',E):
        e=np.maximum(e,np.percentile(e,2));h=np.percentile(e,[95,20]);d['hueco_'+n]=h[0]-h[1];u=e-np.convolve(e,np.ones(400)/400,'same');P=np.abs(np.fft.rfft(u*np.hanning(len(u))))**2;f=np.arange(len(P))/(len(u)*dt);s=P[(f>.5)&(f<32)].sum()
        for a,b in((1,3),(3,7),(7,16)):d['mod%d_%s'%(a,n)]=100*P[(f>=a)&(f<b)].sum()/s
    return {k:float(v) for k,v in d.items()}
def lee(s):
    X=[]
    for a in s.split(','):
        f,p,q=a.rsplit(':',2);x=carga(f,float(p),float(q));X+=[x[i:i+SR*26] for i in range(0,len(x)-SR*25,SR*26)]
    return [rasgos(x) for x in X]
if __name__=='__main__':
    RE={'r5':'../ref3/r5.wav:120:640','r5t':'../ref3/r5.wav:1300:1690','r6':'../ref3/r6.wav:600:990','r0':'../ref3/r0.wav:2900:3420'}
    if os.path.exists('reales.json'):Z=json.load(open('reales.json'))
    else:Z={k:lee(v) for k,v in RE.items()};json.dump(Z,open('reales.json','w'))
    V={}
    for a in sys.argv[1:]:
        n,s=a.split('=');V[n]=lee(s)
    K=list(Z['r5'][0]);md=lambda L,k:float(np.nanmedian([q[k] for q in L]));tot={n:[0,0.] for n in V};lo_={}
    print('%-8s'%'rasgo',*['%7s'%n for n in list(Z)+list(V)])
    for k in K:
        r=[md(Z[n],k) for n in Z];a,b=min(r),max(r);w=b-a+1e-9;o=[]
        for n in V:
            m=md(V[n],k);assert m==m,('sin datos',n,k);f=max(0,a-m,m-b)/w;tot[n][0]+=f>.1;tot[n][1]+=min(f,2);o.append('%6.2f%s'%(m,'*' if f>.1 else ' '))
        print('%-8s'%k,*['%7.2f'%q for q in r],*o)
    # suelo: cada real frente a los otros tres
    for n in Z:
        c=0;t=0
        for k in K:
            r=[md(Z[m],k) for m in Z if m!=n];m=md(Z[n],k);f=max(0,min(r)-m,m-max(r))/(max(r)-min(r)+1e-9);c+=f>.1;t+=min(f,2)
        print('suelo %s: fuera %d de %d, exceso %.1f'%(n,c,len(K),t))
    for n in V:print('%s: FUERA %d de %d, exceso %.1f'%(n,tot[n][0],len(K),tot[n][1]))
