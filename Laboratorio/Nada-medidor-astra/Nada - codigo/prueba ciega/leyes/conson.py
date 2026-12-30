# ¿las notas sostenidas caen donde la voz roza menos con la tanpura? rugosidad de Sethares; y flecha del tiempo; y arco de frase
import sys,numpy as np
from leyes import *
def rug(f1,a1,f2,a2):
    F1,F2=np.meshgrid(f1,f2);A=np.minimum(*np.meshgrid(a1,a2));s=.24/(.0207*np.minimum(F1,F2)+18.96);d=np.abs(F1-F2);return(A*(np.exp(-3.51*s*d)-np.exp(-5.75*s*d))).sum()
def curva_rug(sa,quinta=1):
    h=np.arange(1,13);T=[(sa/2,1),(sa,1),(sa*(1.5 if quinta else 4/3)/1,.8)];tf=np.concatenate([f*h for f,_ in T]);ta=np.concatenate([a*.88**h for _,a in T]);C=np.arange(-60,1260);return C,np.array([rug(sa*2**(c/1200)*h,.88**h,tf,ta)for c in C])
J=np.array([0,112,204,316,386,498,590,702,814,884,1018,1088])
for g in sys.argv[1:]:
    P=[];n0=[]
    for x in g.split('=')[-1].split('+'):
        z=np.load(f'c/{x}.npz');c,v=z['c'],z['v'];Q=[]
        for a,b in trozos(v):
            if b-a<25:continue
            for i,j in mesetas(c[a:b]):
                if j-i>=30:Q.append((np.median(c[a+i:a+j]),(j-i)/100))
        Q=np.array(Q);m=Q[:,0]%1200;m=np.where(m>1100,m-1200,m);s=np.abs(m)<70;off=np.median(m[s]) if s.sum()>4 else 0;P.append(np.c_[Q[:,0]-off,Q[:,1]]);n0.append(off)
    P=np.concatenate(P);C,Ru=curva_rug(float(z['sa']));m=P[:,0]%1200
    o=[]
    for k in range(1,12):
        d=(m-100*k+600)%1200-600;s=np.abs(d)<60
        if s.sum()>=12:o.append((k,np.median(d[s]),(J[k]-100*k),s.sum(),np.percentile(d[s],75)-np.percentile(d[s],25)))
    et=np.mean([abs(x[1])for x in o]);ji=np.mean([abs(x[1]-x[2])for x in o]);R0=Ru[(np.round(m).astype(int))%1200+60];nul=[Ru[(np.round(m+s).astype(int))%1200+60].mean()for s in(-45,-30,-15,15,30,45)]
    print(g.split('=')[0].ljust(9),'Sa corr',np.round(n0,0),'| error a temperado %.1f, a justo %.1f'%(et,ji),'| rugosidad 0: %.3f; movida ±15,30,45:'%R0.mean(),np.round(nul,3),'|',' '.join(f"{'SrRgGMmPdDnN'[a]}:{b:+.0f}(j{c:+d};n{n};iqr{q:.0f})"for a,b,c,n,q in o))
