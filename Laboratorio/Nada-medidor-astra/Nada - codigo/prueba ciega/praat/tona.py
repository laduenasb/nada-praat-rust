# tona.py R : tonagrama de van der Meer (ajuste de su script: AC, 0.1 0.45 0.01 0.35 0.14) con pico por nota en cents
import sys,numpy as np
src=open('nota.py',encoding='utf8').read().split('A=[(b.replace')[0];exec(src)
def alt(f,lo,hi):
    r=subprocess.run([EX,'--run','--utf8','--no-pref-files','altura.praat',f,'wim2',str(lo),str(hi)],capture_output=True);o=[l.split() for l in r.stdout.decode('utf8','ignore').split('\n')];h=np.array([np.nan if 'und' in l[1] else float(l[1]) for l in o if len(l)==2]);assert len(h)>5000;return h
N={'Yaman':dict(S=0,R=200,G=400,m=600,P=700,D=900,N=1100),'Malkauns':dict(S=0,g=300,M=500,d=800,n=1000)}
def pico(h,sa,notas):
    c=1200*np.log2(h/sa);g=~np.isnan(c);q=np.zeros(len(c),bool) # solo donde la nota se sostiene: menos de 15 c de cambio en 60 ms
    k=30;q[k:-k]=[np.ptp(c[i-15:i+15])<15 if g[i-15:i+15].all() else False for i in range(k,len(c)-k)];x=c[q]%1200;H=np.bincount(np.round(x).astype(int)%1200,minlength=1200).astype(float);w=np.exp(-.5*(np.arange(-20,21)/6)**2);H=np.convolve(np.r_[H[-20:],H,H[:20]],w,'valid');o={}
    for n,v in notas.items():
        z=(np.arange(-60,61)+v)%1200;j=H[z].argmax();o[n]=(j-60+v,100*H[z].sum()/H.sum()) if 0<j<120 else (np.nan,100*H[z].sum()/H.sum())
    return o,q.mean(),H
for f,r,sa0 in(('Yaman_real','Yaman',104.5),('Yaman_real2','Yaman',104.5),('Yaman_nada1','Yaman',110.9),('Yaman_nada2','Yaman',110.9),('Malkauns_real','Malkauns',None),('Malkauns_nada1','Malkauns',130.8),('Malkauns_nada2','Malkauns',130.8)):
    h=alt('ton/'+f+'.wav',70,500);sas=[sa0] if sa0 else [110*2**(k/12) for k in range(12)]
    def masa(sa):return sum(p for _,p in pico(h,sa,N[r])[0].values())
    if not sa0: # la tonica se busca: la altura que deja mas tiempo cerca de las notas del raga y mas en Sa y Ma
        P=[(pico(h,s*2**(c/1200),N[r])[0],s*2**(c/1200)) for s in sas for c in(-30,0,30)];T0=sorted(((sum(p for _,p in o.values())+.3*(o['S'][1]+o['M'][1]),s) for o,s in P),reverse=True);print('   tonicas posibles',[(round(a),round(s,1)) for a,s in T0[:4]]);sa0=T0[0][1]
    o,_,_=pico(h,sa0,N[r]);sa=sa0*2**(o['S'][0]/1200);o,q,_=pico(h,sa,N[r]);print('%-15s Sa %.1f Hz sostenido %2.0f %% |'%(f,sa,100*q),'  '.join('%s %4.0f (%2.0f%%)'%(n,a,p) for n,(a,p) in o.items()))
