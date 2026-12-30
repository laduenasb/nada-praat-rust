import numpy as np
b=open('t1.raw','rb').read();t=b.decode('utf-16' if b[:2]==b'\xff\xfe' else 'utf-16-le' if b[1:2]==b'\0' else 'utf8').lstrip('\ufeff').split('\n')
for l in t:
    a=l.split()
    if not a: continue
    if a[0]=='C':
        y=np.array([float(v) for v in a[2:]]);x=np.arange(len(y))*1e-4
        # el valor puede venir ya en dB o en potencia
        out=[]
        for yy in ([y] if y.min()<0 else [y,10*np.log10(y+1e-30)]):
            X,Y=x[1:],yy[1:];i,j=np.triu_indices(len(X),1);out.append(np.median((Y[j]-Y[i])/(X[j]-X[i])))
        print('\nexacta',len(y),out)
    elif a[0]=='S':print(a[1],end=' ')
