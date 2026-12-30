import json,base64,glob,subprocess,numpy as np,sys
W='D:/Nada-pruebas/astra33/';T={t['medida'][:3]:t for t in json.load(open(W+'tabla.json',encoding='utf8'))};d=lambda s,t='<i2':np.frombuffer(base64.b64decode(s),t)
def abre(k):
    t=T[k];M=json.load(open(W+'medidas/'+t['medida']));A=json.load(open(W+'referencia/'+t['autrim'],encoding='utf8'));c=d(M['c'])/10.;e=d(M['e'],np.uint8);a=d(A['c'])/10.;a=np.where(a<-3000,np.nan,a)+1200*np.log2(A['sa']/M['sa']);n=min(len(c),len(a));return t,M['sa'],c[:n],e[:n],a[:n]
def aud(k,a,b): return np.frombuffer(subprocess.run(['ffmpeg','-v','error','-ss',str(a),'-t',str(b-a),'-i','Videos de ragas/'+T[k]['archivo'],'-ac','1','-ar','8000','-f','f32le','-'],capture_output=True).stdout,np.float32)
if __name__=='__main__':
    # 073: ¿qué altura tiene de verdad la voz? armónicos con la altura de cada uno
    t,sa,c,e,a=abre('073');print(t['archivo'],sa)
    for q0 in range(100,200,5):
        s=slice(q0*100,q0*100+500);g=(e[s]==1)&~np.isnan(a[s]);x=(c[s]-a[s])[g];print(q0,g.sum(),round(float(np.median(x)),1) if g.sum() else '-',end=' | ')
    print()
    for k in('079','083','100','052'):
        t,sa,c,e,a=abre(k);bad=(e==1)&(np.abs(a-c-1200)<60);i=np.where(np.diff(np.r_[0,bad.astype(int),0]))[0].reshape(-1,2);L=sorted(i.tolist(),key=lambda z:z[0]-z[1])[:4];print(k,t['archivo'],'Sa',sa,'cuadros',bad.sum(),'tramos',len(i),'grados',np.round(np.percentile(c[bad],[5,50,95])))
        for p,q in L:
            x=aud(k,p/100,q/100);n=len(x);w=np.hanning(n);f=sa*2**(np.median(c[p:q])/1200);cc=np.interp(np.arange(n)/80,np.arange(q-p),c[p:q]);ph=np.cumsum(sa*2**(cc/1200))/8000*2*np.pi;H=[20*np.log10(abs((x*w*np.exp(-1j*h*ph)).sum())/w.sum()+1e-7) for h in range(1,11)]
            # lo mismo justo antes o después, cuando la voz calla: lo que pone la tanpura
            z=[j for j in range(max(0,p-1500),min(len(e),q+1500)-30) if (e[j:j+30]==0).all()];B=['-']
            if z: y=aud(k,z[0]/100,z[0]/100+.3);w2=np.hanning(len(y));B=[round(20*np.log10(abs((y*w2*np.exp(-2j*np.pi*h*f*np.arange(len(y))/8000)).sum())/w2.sum()+1e-7)) for h in range(1,11)]
            print('  ',p/100,round((q-p)/100,2),'s f=',round(f,1),'armónicos',np.round(H).astype(int).tolist(),'silencio',B)
