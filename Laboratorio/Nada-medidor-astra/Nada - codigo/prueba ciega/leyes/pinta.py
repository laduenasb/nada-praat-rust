import sys,subprocess,numpy as np
G=[a.split(':')for a in sys.argv[2:]];W,H=1500,230;I=np.full((H*len(G),W,3),255,np.uint8)
for k,(n,t0)in enumerate(G):
    z=np.load(f'c/{n}.npz');i=int(float(t0)*100);c,e,v=z['c'][i:i+3000],z['e'][i:i+3000],z['v'][i:i+3000];m=np.median(c[v]);lo,hi=m-900,m+900;Y=lambda s:k*H+int(H-1-np.clip((s-lo)/(hi-lo),0,1)*(H-1))
    for s in range(-24,37):
        if lo<s*100<hi:I[Y(s*100)]=(150,150,150) if s%12==0 else (228,228,228)
    I[k*H]=(255,0,0)
    for x in range(1,len(c)):
        if v[x] and v[x-1]:
            q=int(190*(1-min(1,e[x])**.7));a,b=sorted((Y(c[x-1]),Y(c[x])));I[a:b+2,x//2]=(q,q,min(255,q+90))
open('t.ppm','wb').write(b'P6 %d %d 255\n'%(W,H*len(G))+I.tobytes());subprocess.run(['ffmpeg','-v','error','-y','-i','t.ppm',sys.argv[1]])
