# python sim.py etiqueta : .f32 -> .npz (mitades a y b)
import sys,glob,os,numpy as np
D=os.path.dirname(os.path.abspath(__file__))
for k in range(10):
    x=np.fromfile(f'{D}/c/{sys.argv[1]}{k}.f32',np.float32).reshape(-1,2);c,e=x[:,0].astype(float),x[:,1].astype(float);e=np.convolve(e,np.ones(5)/5,'same');e/=np.percentile(e[e>0],95);v=e>10**(-13/20);v[1:]&=~(np.abs(np.diff(c))>65)
    for h,(a,b) in dict(a=(0,90000),b=(90000,177000)).items():np.savez(f'{D}/c/{sys.argv[1]}{k}{h}',c=c[a:b],e=e[a:b],v=v[a:b],sa=139.)
    os.remove(f'{D}/c/{sys.argv[1]}{k}.f32')
