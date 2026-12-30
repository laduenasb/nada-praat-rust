import sys,numpy as np
from formas import carga,golpes,SR,H
f,p,q=sys.argv[1].rsplit(':',2);x=carga(f,float(p),float(q));on,T,E,C=golpes(x);dt=H/SR;R=[]
for h,i,z in zip([0]+on,on,on[1:]+[len(T)]):
    k=i+int(np.argmax(T[i:i+8]))
    if k+34<min(z,len(T)) and k>6:R.append(((i-h)*dt,T[k],T[k+6]-T[k],T[k+30]-T[k],E[2][k+6]-E[2][k],T[k]-T[max(0,i-6):i].min()))
R=np.array(R);print(sys.argv[1][-22:],'golpes',len(R));
for a,b in((0,.15),(.15,.23),(.23,.4),(.4,.8),(.8,9)):
    m=(R[:,0]>=a)&(R[:,0]<b)
    if m.sum()>8:print('  antes %.2f-%.2f n%4d  30ms %.1f  150ms %.1f  agudo30 %.1f subida %.0f'%(a,b,m.sum(),*np.median(R[m,2:],0)))
u=np.percentile(R[:,1],[33,67]);print('  flojos/medios/fuertes 150ms',*['%.1f'%np.median(R[m,3]) for m in(R[:,1]<u[0],(R[:,1]>=u[0])&(R[:,1]<u[1]),R[:,1]>=u[1])],'| 30ms',*['%.1f'%np.median(R[m,2]) for m in(R[:,1]<u[0],(R[:,1]>=u[0])&(R[:,1]<u[1]),R[:,1]>=u[1])])
