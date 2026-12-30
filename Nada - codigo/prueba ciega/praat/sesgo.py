import sys
src=open('nota.py',encoding='utf8').read().split('A=[(b.replace')[0]+"\n";exec(src)
def par(y): # notas quietas y transiciones (Viraraghavan 2017): 0,3 semitonos, 80 ms, pendiente < 1 st/s
    n=len(y);cp=np.zeros(n,bool);i=0
    while i<n-8:
        k=i+8;ok=False
        while k<=n:
            w=y[i:k]
            if np.isnan(w).any() or np.abs(w-w.mean()).max()>30 or abs(np.polyfit(np.arange(k-i)/100,w,1)[0])>100:break
            ok=True;k+=1
        if ok:cp[i:k-1]=True;i=k-1
        else:i+=1
    return cp
if __name__=='__main__':
    B=[b.replace('\\','/') for b in sorted(glob.glob('b/*.json'))];list(T(6).map(caso,[(b,'todo',m) for b in B for m in('mio','ac2','shs')]))
    ac={}
    for b in B:
        J=json.load(open(b));v=np.array([np.nan if q is None else q for q in J['v']]);s=E.carga(b[:-5]+'_solo.wav',0,20);niv=np.array([np.sqrt(np.mean(s[max(0,i*160-320):i*160+320]**2)+1e-12) for i in range(2000)]);su=(niv>np.percentile(niv,95)*10**(-22/20))&~np.isnan(v)
        vel=np.abs(np.gradient(v))*100;fam='veena' if b[:-5].endswith(('alap','jor','chau')) else 'otros'
        for nom,k in(('quieta <100 c/s',vel<100),('media',(vel>=100)&(vel<1500)),('rapida >1500 c/s',vel>=1500)):
            k=k&su
            for m in('mio','ac2','shs','mio+ac2','mio+shs','2 de 3'):
                Z=lambda q:Y[(b,'todo',q)]
                if '+' in m:p,q=m.split('+');y=np.where(np.abs(Z(p)-Z(q))<50,Z(p),np.nan)
                elif m=='2 de 3':y=np.where((np.abs(Z('mio')-Z('ac2'))<50)|(np.abs(Z('mio')-Z('shs'))<50),Z('mio'),np.where(np.abs(Z('ac2')-Z('shs'))<50,Z('ac2'),np.nan))
                else:y=Z(m)
                h=k&~np.isnan(y);ac.setdefault((fam,m,nom),[]).append([k.sum(),h.sum(),(np.abs(y-v)[h]<50).sum()])
        if fam=='veena':
            r=[100*par(np.where(su,v,np.nan))[su].mean()]
            for m in('mio','ac2'):
                y=Y[(b,'todo',m)];g=~np.isnan(y);r.append(100*par(y)[g].mean())
            print(b,'%% de nota quieta: verdad %.0f, mio %.0f, praat %.0f'%tuple(r))
    for (f,m,n),q in sorted(ac.items()):q=np.sum(q,0);print('%-6s %-8s %-17s da valor %3.0f %%  acierta %3.0f %%  (n %d)'%(f,m,n,100*q[1]/q[0],100*q[2]/max(1,q[1]),q[0]))
