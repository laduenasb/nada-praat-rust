# python medir.py  etiqueta sa archivo ini fin [archivo ini fin ...]
# PASO=4.3 solapa las ventanas; _g marca el bloque de 26 s al que pertenece cada una
# Rasgos del fraseo por ventanas de 13 s, con el mismo extractor para voces reales y Nāda. Imprime mediana [p25 p75] y guarda las filas en etiqueta.json
import sys,json,os,numpy as np
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from extraer import carga,curva
def tramos(m):
    o=[];i=0
    while i<len(m):
        if not m[i]:i+=1;continue
        j=i
        while j<len(m) and m[j]:j+=1
        o.append((i,j));i=j
    return o
def rasgos(c,e,v):
    T=v.sum()*.01;w=25;q=np.zeros(len(c),bool);SW=np.lib.stride_tricks.sliding_window_view;r=np.ptp(SW(c,w),1);ok=SW(v,w).all(1)
    for i in np.where((r<30)&ok)[0]:q[i:i+w]=True
    est=tramos(q);fr=tramos(v);d=np.abs(np.diff(c));vv=v[1:]&v[:-1];mov=v&~q
    L=[(b-a)*.01 for a,b in est];mic=[np.std(c[a+3:b-3]-np.poly1d(np.polyfit(np.arange(b-a-6),c[a+3:b-3],1))(np.arange(b-a-6))) for a,b in est if b-a>45]
    des=[((a2-b)*.01,abs(np.median(c[a2:b2])-np.median(c[a:b]))) for (a,b),(a2,b2) in zip(est,est[1:]) if a2-b<90 and v[b:a2].all()];des=[x for x in des if x[1]>70]
    db=20*np.log10(e+1e-4);am=[np.std(db[a:b]-np.convolve(np.pad(db[a:b],10,'edge'),np.ones(21)/21,'valid')) for a,b in est if b-a>45];tend=[np.std(np.convolve(db[a:b],np.ones(21)/21,'valid')) for a,b in est if b-a>70]
    # giros: cambios de sentido de más de 60 cents por segundo cantado
    g=0
    for a,b in fr:
        hi=lo=c[a];s=0
        for y in c[a:b:2]:
            hi=max(hi,y);lo=min(lo,y)
            if s>=0 and hi-y>60:g+=s>0;s=-1;hi=lo=y
            elif s<=0 and y-lo>60:g+=s<0;s=1;hi=lo=y
    # toques: la altura se aparta 40-350 cents de una nota y vuelve a ella en menos de medio segundo
    up=dn=0;ts=[]
    for a,b in fr:
        i=a+8
        while i<b-12:
            base=np.median(c[i-8:i]);k=c[i:min(b,i+50)]-base
            if np.ptp(c[i-8:i])<22 and abs(k[min(4,len(k)-1)])>12:
                vu=np.where(np.abs(k[6:])<18)[0]
                if len(vu):
                    z=k[:vu[0]+6];m=z[np.abs(z).argmax()]
                    if 40<abs(m)<350:
                        up+=m>0;dn+=m<0;ts.append(i);i+=vu[0]+14;continue
            i+=1
    iv=[(y-x)*.01 for x,y in zip(ts,ts[1:]) if y-x<250]
    en=[];ta=[]
    for a,b in fr:
        k=[x for x in est if a<=x[0]<b]
        if k and k[0][0]-a<120:en.append(np.median(c[k[0][0]:k[0][1]])-np.min(c[a:k[0][0]+1]));ta.append((k[0][0]-a)*.01)
    med=lambda x:float(np.median(x)) if len(x) else np.nan
    return dict(entrada=med(en),posarse=med(ta),notas_s=len(est)/T,toques_s=(up+dn)/T,toques_arriba=100*up/(up+dn) if up+dn else np.nan,irregular=np.std(iv)/np.mean(iv) if len(iv)>2 else np.nan,quieto=100*q.sum()/max(1,v.sum()),largo_est=med(L),max_est=max(L) if L else 0,desliz=med([x[0] for x in des]),micro=med(mic),temblor_fuerza=med(am),curva_fuerza=med(tend),giros_s=g/T,frase=med([(b-a)*.01 for a,b in fr]),frases=len(fr),pausa=med([(b[0]-a[1])*.01 for a,b in zip(fr,fr[1:])]),suena=100*v.mean(),ambito=float(np.ptp(np.percentile(c[v],[3,97]))),dinamica=float(np.ptp(np.percentile(db[v],[10,90]))))
if __name__=='__main__':
    et,sa=sys.argv[1],float(sys.argv[2]);F=[]
    for i in range(3,len(sys.argv),3):
        x=carga(sys.argv[i],float(sys.argv[i+1]),float(sys.argv[i+2])-float(sys.argv[i+1]))
        for a in range(0,len(x)-13*16000+1,int(float(os.environ.get('PASO',13))*16000)):
            c,e,v,L=curva(x[a:a+13*16000],sa)
            if L<.08 and v.mean()>.4:F.append({**rasgos(c,e,v),'_g':f'{sys.argv[i]}@{int((float(sys.argv[i+1])+a/16000)//26)}'})
    json.dump(F,open(et+'.json','w'));print(os.path.basename(et),len(F),'ventanas')
