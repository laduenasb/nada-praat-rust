# python timbre.py sa fmin fmax archivo ini fin : cuerda pulsada. Ataques, caída y armónicos de las notas que no son del bordón
import sys,numpy as np
import subprocess
sa,lo,hi=map(float,sys.argv[1:4]);a,b=float(sys.argv[5]),float(sys.argv[6]);sr=22050
x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-ss',str(a),'-t',str(b-a),'-i',sys.argv[4],'-ac','1','-ar',str(sr),'-f','f32le','-'],capture_output=True).stdout,np.float32)
x=x*(.1/x.std())
n=4096;h=220;w=np.hanning(n);NF=16384;SW=np.lib.stride_tricks.sliding_window_view(x,n)[::h];M=np.concatenate([np.abs(np.fft.rfft(SW[i:i+500]*w,NF)).astype(np.float32) for i in range(0,len(SW),500)])*4/n;df=sr/NF
fondo=np.percentile(M,20,0)
# altura: suma de armónicos por encima del fondo
g=lo*2**(np.arange(int(1200*np.log2(hi/lo)/10))*10/1200);X=np.sqrt(np.maximum(M-fondo,0));sal=np.zeros((len(M),len(g)),np.float32)
for k in range(1,13):sal+=.86**(k-1)*X[:,np.minimum((k*g/df).round().astype(int),M.shape[1]-1)]
# penaliza la octava de abajo: exige armónicos impares
imp=np.zeros_like(sal)
for k in (1,3,5,7):imp+=X[:,np.minimum((k*g/df).round().astype(int),M.shape[1]-1)]
sal=sal+.8*imp;j=sal.argmax(1);f=g[j];c=1200*np.log2(f/sa);B=np.log(1e-4+np.maximum(M[:,int(150/df):int(3000/df)]-fondo[int(150/df):int(3000/df)],0).sum(1));fl=np.maximum(0,B[6:]-B[:-6]);fl=np.r_[0,0,0,fl,0,0];fl=np.r_[0,fl];fl-=np.convolve(fl,np.ones(41)/41,'same');u=np.percentile(fl,96)
on=[i for i in range(20,len(fl)-20) if fl[i]>u and fl[i]==fl[i-15:i+16].max()];dt=h/sr
print('registro (cents desde Sa, cuartiles)',np.percentile(c,[5,25,50,75,95]).round(),'| pulsaciones/s %.2f'%(len(on)*1./(b-a)),'separación',np.percentile(np.diff(on)*dt,[25,50,75]).round(2))
filas=[]
for i,z in zip(on,on[1:]+[len(M)]):
    if (z-i)*dt<1.2:continue
    k0=np.median(c[i+12:i+45]);pc=k0%1200
    if np.std(c[i+12:i+45])>25 or min(pc,1200-pc)<50 or abs(pc-702)<50:continue
    r=[]
    for t in (.12,.5,1.,1.8,3.):
        q=i+int(t/dt)
        if q+4>=min(z,len(M)):r.append([np.nan]*20);continue
        A=[]
        for k in range(1,21):
            fb=np.median(f[q-3:q+4])*k/df;y=M[q-3:q+4,int(fb*.985):int(fb*1.015)+2].max(1).mean();ff=fondo[int(fb*.985):int(fb*1.015)+2].max();A.append(20*np.log10(max(y-ff,1e-7)))
        r.append(A)
    filas.append(r)
F=np.array(filas);print(len(F),'notas');np.save(sys.argv[4]+'.timbre.npy',F)
for e,t in enumerate((.12,.5,1.,1.8,3.)):
    v=F[:,e];m=np.nanmedian(v-np.nanmax(F[:,0],1)[:,None],0);print('t=%.2f'%t,' '.join('%4d'%y for y in m))
