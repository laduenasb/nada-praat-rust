# periodicidad en el tiempo (autocorrelación normalizada por la de la ventana: Boersma 1993, ecuación publicada) en la altura elegida
exec(open(__import__('os').environ['S']+'/filtra.py',encoding='utf8').read().split("if __name__")[0])
def audio(k):
    a=next(CA.RAIZ/'Videos de ragas'/a for q,a,_ in G.lista('todos') if q==k) if k[:2]!='b_' else B.B+k[2:-5]+'_todo.wav'
    b=subprocess.run(['ffmpeg','-v','error','-i',str(a),'-ac','1','-ar','16000','-f','f32le','-'],capture_output=True).stdout;return np.frombuffer(b,'<f4').astype(float)
def per(q):
    k,p,sa=q;f=D/(k+'.acf.npy')
    if f.exists(): return k,np.load(f)
    x=audio(k);n=len(p);L=1024;h=np.hanning(L);N=4096;rw=np.fft.irfft(np.abs(np.fft.rfft(h,N))**2)[:L];rw/=rw[0];o=np.zeros((n,3),np.float32);x=np.pad(x,(L,L*2))
    for i in range(0,n,2000):
        t=np.arange(i,min(n,i+2000));F=x[(t*160+L-L//2)[:,None]+np.arange(L)];F=(F-F.mean(1,keepdims=True))*h;r=np.fft.irfft(np.abs(np.fft.rfft(F,N))**2)[:,:L];r=r/(r[:,:1]+1e-12)/np.maximum(rw,.05);T=16000/(sa*2**(p[t]/1200))
        for j,m in enumerate((1,.5,2)):
            u=np.clip(np.nan_to_num(T*m,nan=1),1,L*.7);a=np.floor(u).astype(int);g=u-a;ii=np.arange(len(t));o[t,j]=np.max([r[ii,np.clip(a+d,0,L-1)]*(1-g)+r[ii,np.clip(a+d+1,0,L-1)]*g for d in(-1,0,1)],0)
    np.save(f,o);return k,o
if __name__=='__main__':
    X=carga();SA={k:CA.nuestra(D/k)[0]['sa'] for k,*_ in X}
    with PP(4) as ex: A=dict(ex.map(per,[(x[0],np.median(x[6][:,:,0],1),SA[x[0]]) for x in X]))
    def nt(R,U,V):
        Z=[]
        for x in X:
            w=x[6];a=w[:,:,0];r=np.median(a,1).copy();r[(a.max(1)-a.min(1)>R)|(np.median(w[:,:,1],1)<U)|(A[x[0]][:len(r),0]<V)]=np.nan;Z.append(x[:3]+(r,)+x[4:])
        return nota(Z,lambda w,p,pr:p)
    print('Praat             ',nota(X,lambda w,p,pr:pr))
    for U in(.0,.02,.025,.028,.03):
        for V in(-9,.2,.3,.4,.5): print('U %.3f V %5.2f'%(U,V),nt(50,U,V))
