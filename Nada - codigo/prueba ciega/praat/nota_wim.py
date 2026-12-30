import sys,json,glob,subprocess,numpy as np
from concurrent.futures import ThreadPoolExecutor as T
sys.path.insert(0,sys.argv[1]+'/Nada - codigo/prueba ciega');import extraer as E
EX=sys.argv[1]+'/Praat.exe';ME=['mio','ac2','shs','wim1','wim2','wimcc']
def praat(f,m,sa):
    lo,hi=(sa*.7,sa*4.1)
    r=subprocess.run([EX,'--run','--utf8','--no-pref-files','altura.praat',f,m,str(round(lo)),str(round(hi))],capture_output=True);t=r.stdout.decode('utf8','ignore').split('\n');L=[l.split() for l in t if len(l.split())==2];assert len(L)>1500,(f,m,r.stderr[:300],len(L))
    x=np.array([float(a) for a,_ in L]);y=np.array([np.nan if 'und' in b else 1200*np.log2(float(b)/sa) for _,b in L]);g=np.arange(2000)/100;i=np.clip(np.searchsorted(x,g-.005),0,len(x)-1);y=y[i];y[np.abs(x[i]-g)>.012]=np.nan;return y
def caso(a):
    b,c,m=a;J=json.load(open(b));sa=J['sa'];f=b[:-5]+'_'+c+'.wav'
    if m=='mio':
        ce,e,v,_=E.curva(E.carga(f,0,20),sa);y=np.where(v,ce,np.nan)[:2000]
    else:y=praat(f,m,sa)
    Y[(b,c,m)]=np.pad(y,(0,2000-len(y)),constant_values=np.nan)[:2000];return mide(b,c,m,Y[(b,c,m)],sa,J)
Y={}
def mide(b,c,m,y,sa,J):
    s=E.carga(b[:-5]+'_solo.wav',0,20);niv=np.array([np.sqrt(np.mean(s[max(0,i*160-320):i*160+320]**2)+1e-12) for i in range(2000)]);suena=niv>np.percentile(niv,95)*10**(-22/20);calla=niv<np.percentile(niv,95)*10**(-40/20)
    v=np.array([np.nan if q is None else q for q in J['v']]);d=y-v;ok=suena&~np.isnan(v);h=ok&~np.isnan(d);D=np.abs(d[h]);oc=np.abs(np.abs(d[h])-1200)<60
    return b[2:-5],c,m,[100*h.sum()/ok.sum(),100*np.mean(D<50),100*oc.mean(),np.median(D[D<50]) if (D<50).any() else 99,100*(D<50).sum()/ok.sum(),100*np.mean(~np.isnan(y[calla])) if calla.any() else np.nan]
A=[(b.replace('\\','/'),c,m) for b in sorted(glob.glob('b/*.json')) for c in('solo','tan','todo') for m in ME];
R=list(T(6).map(caso,A))
for b in sorted(glob.glob('b/*.json')):
    b=b.replace('\\','/');J=json.load(open(b))
    for c in('solo','tan','todo'):
        for n,p,q in(('mio+ac2','mio','ac2'),('mio+shs','mio','shs'),('mio+shs2','mio','shs'),('mio+wimcc','mio','wimcc'),('mio+wim2','mio','wim2')):
            u,w=Y[(b,c,p)],Y[(b,c,q)];z=np.where(np.abs(u-w)<50,u,np.nan);R.append(mide(b,c,n,z,J['sa'],J))
ME+=['mio+shs','mio+wim2','mio+wimcc'];json.dump(R,open('nota_wim.json','w'))
pu=('alap','jor','chau')
for fam in('veena','flauta/arco/sitar'):
    for c in('solo','tan','todo'):
        print(fam,c,'| da valor, acierto donde da, octava, error fino c, acierto total')
        for m in ME:
            q=[r for r in R if r[1]==c and r[2]==m and (r[0].endswith(pu)==(fam=='veena'))];a=np.array([r[3] for r in q]);print('  %-8s'%m,' '.join('%6.1f'%x for x in np.nanmean(a,0)[:5]),'| falsa altura en silencio %3.0f'%np.nanmean(a[:,5]) if not np.isnan(a[:,5]).all() else '', ' por pieza',' '.join('%3.0f'%x for x in a[:,1]))
