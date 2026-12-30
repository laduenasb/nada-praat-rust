"""Ejecutar desde la raíz con NumPy. Una ventana centrada por cuadro."""
from base import *
import wave
from pathlib import Path

def f0(x):
    # Autocorrelación normalizada por energía de las dos secciones solapadas.
    x=x-x.mean(axis=1,keepdims=True)
    s=np.fft.rfft(x,2048)
    ac=np.fft.irfft(s.real**2+s.imag**2)[:,:249]
    e=np.cumsum(x*x,axis=1)
    den=e[:,-1:]+e[:,-1:-250:-1]-np.column_stack((np.zeros(len(x)),e[:,:248]))
    q=2*ac/(den+1e-14)
    peaks=(q[:,1:-1]>q[:,:-2])&(q[:,1:-1]>=q[:,2:])
    peaks[:,:21]=False
    z=np.where(peaks,q[:,1:-1],0)
    j=1+np.argmax(z>=.70,axis=1)
    rows=np.arange(len(x))
    l,m,h=q[rows,j-1],q[rows,j],q[rows,j+1]
    delta=np.clip(.5*(l-h)/(l-2*m+h+1e-16),-.5,.5)
    return np.where((m>=.70)&(j>=22),16000/(j+delta),np.nan)

def synthetic():
    rng=np.random.default_rng(33)
    u=np.arange(960)/16000
    f=np.geomspace(75,600,500)
    def tone(freq,n):
        return sum(np.sin(2*np.pi*freq[:,None]*k*u+rng.uniform(0,6.283,(len(f),1)))/k for k in range(1,n+1))
    out=[]
    voice=tone(f,7)
    drone=tone(rng.uniform(100,220,len(f)),5)
    for name,x in [('seno',tone(f,1)),('armónicos',voice),('mezcla 0.4',voice+.4*drone),('mezcla 1',voice+drone)]:
        p=f0(x+.04*rng.normal(size=x.shape))
        err=np.abs(1200*np.log2(p/f))
        out.append(dict(test=name,n=len(f),acepta=np.isfinite(p).sum(),acierta25=(err<25).sum(),mediana=np.nanmedian(err)))
    write('sintesis',out)
def runs(mask):
    return np.flatnonzero(np.diff(np.r_[False,mask,False])).reshape(-1,2)
def classify(d1,d2,ok):
    return np.where(ok&(d1<25)&(d2>=50),'AUTRIM',np.where(ok&(d2<25)&(d1>=50),'Nada','duda'))
def real():
    rows=[];events=[]
    for i,m,g,a,b,r in data():
        path=Path('audio/'+i+'.wav')
        if not path.exists():continue
        with wave.open(str(path)) as w:
            assert w.getparams()[:4]==(1,2,16000,1440000)
            x=np.frombuffer(w.readframes(1440000),'<i2')/32768.
        win=np.lib.stride_tricks.sliding_window_view(np.pad(x,480),960)[::160][:9000]
        p=np.concatenate([f0(win[j:j+256]) for j in range(0,len(win),256)])
        y=1200*np.log2(p/r['sa'])
        sl=slice(12000,21000)
        c=(arr(a)+offset(a,r))[sl];ref=arr(r)[sl]
        d1=np.abs(y-c);d2=np.abs(y-ref)
        ok=(np.abs(y-shift(y,1))<35)&(np.abs(y-shift(y,-1))<35)
        test=valid(r)[sl]&(arr(a,'e')[sl]==1)&(np.abs(c-ref)>=50)
        control=valid(r)[sl]&(arr(a,'e')[sl]==1)&(np.abs(c-ref)<20)&ok
        lab=classify(d1,d2,ok)
        count=lambda mask:{k:int(np.sum(mask&(lab==k))) for k in ('Nada','AUTRIM','duda')}
        row=dict(id=i,control=control.sum(),control25=(control&(d1<25)).sum(),n=test.sum(),**count(test))
        for k in ('Nada','AUTRIM','duda'):row['epis_'+k]=0
        for l,h in runs(test):
            votes=count(test & (np.arange(len(test))>=l)&(np.arange(len(test))<h))
            winner=next((k for k in ['Nada','AUTRIM'] if votes[k]>(h-l)/2),'duda')
            row['epis_'+winner]+=1
            events.append(dict(id=i,inicio=120+l/100,fin=120+h/100,**votes,veredicto=winner))
        rows.append(row)
    write('arbitraje',rows);write('episodios',events)
    print({k:sum(int(z[k]) for z in rows) for k in rows[0] if k!='id'})
if __name__=='__main__':
    synthetic()
    real()


