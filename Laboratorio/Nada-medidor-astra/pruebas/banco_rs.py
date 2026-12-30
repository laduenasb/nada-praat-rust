import sys,glob,json,os,base64,subprocess,numpy as np
from concurrent.futures import ThreadPoolExecutor as T
S=os.environ['LOCALAPPDATA']+'/Temp/claude/s/508051374889/scratchpad/';B=S+'praat/b/';X='D:/Rust/obra/nada/release/nada.exe';PR=os.path.abspath('../Praat.exe');X=os.getenv('NADA_EXE',X)
project=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','Laboratorio','Nada-ragas')
B=os.getenv('NADA_BANCO',os.path.join(project,'banco-sintetico'))+os.sep
S=os.getenv('NADA_SALIDA',project)+os.sep
os.makedirs(S+'rs',exist_ok=True)
def med(f,sal,sa=None):
    subprocess.run([X,'--medir',os.path.abspath(f),sal,PR]+([str(sa)] if sa else []),check=True);D=json.load(open(sal,encoding='utf8'))
    if D.get('error') or D.get('praat'): raise RuntimeError(D.get('error') or D['praat'])
    if 'c' in D:
        D['c']=np.frombuffer(base64.b64decode(D['c']),'<i2')/10;D['a']=np.frombuffer(base64.b64decode(D['a']),'<i2')/10;D['e']=np.frombuffer(base64.b64decode(D['e']),np.uint8);D['f']=np.frombuffer(base64.b64decode(D['f']),np.uint8)
    return D
# Recuentos de una curva en cents sobre `ref`, comparada en Hz absolutos con la verdad `v`, en cents sobre `sa`.
# Dos grupos: firmes (los dos medidores coinciden) y todo lo que suena (estados 1, 2 y 3).
def cuenta(C,es,ref,v,sa):
    h=~np.isnan(v);t=C+1200*np.log2(ref/sa);r=[h.sum()]
    for g in(es==1,es>0):
        z=g&h;d=np.abs(t[z]-v[z]);o=np.abs(d-1200*np.round(d/1200));r+=[z.sum(),(d<50).sum(),(d<20).sum(),((d>=50)&(o<50)).sum(),(g&~h).sum()]
    return np.array(r,float)
def tabla(titulo,F):
    print('\n'+titulo);print('pieza | firmes: cubre, a <50 cents, a <20 cents, mal por octava, en silencio de la melodía | todo lo que suena: lo mismo')
    def lin(r): return ' '.join('%6.1f'%(100*a/b if b else np.nan) for k in(1,6) for a,b in((r[k],r[0]),(r[k+1],r[k]),(r[k+2],r[k]),(r[k+3],r[k]),(r[k+4],r[k]+r[k+4])))
    for n,r,x in F: print('%-14s'%n,lin(r),x)
    s=sum(r for _,r,_ in F);print('PONDERADA     ',lin(s),'(%d de %d cuadros firmes a menos de 50 cents)'%(s[2],s[1]))
def uno(b):
    J=json.load(open(b));sa=J['sa'];nm=os.path.basename(b)[:-5];D=med(b[:-5]+'_todo.wav',S+'rs/b_'+nm+'.json',sa);A=med(b[:-5]+'_todo.wav',S+'rs/s_'+nm+'.json');n=D['n'];v=np.array([np.nan if q is None else q for q in J['v']]);v=np.pad(v,(0,max(0,n-len(v))),constant_values=np.nan)[:n];C=D['c'];es=D['e'];o=[]
    for k in(1,2,3):
        z=(es==k)&~np.isnan(v);o+=[100*z.sum()/(~np.isnan(v)).sum(),100*np.mean(np.abs(C[z]-v[z])<50) if z.sum()>20 else np.nan]
    es=[(1200*np.log2(c[0]/sa)+600)%1200-600 for c in A['cand']];return nm,o,[round(q) for q in es],cuenta(C,D['e'],D['sa'],v,sa),cuenta(A['c'],A['e'],A['sa'],v,sa),A['sa'],sa
if __name__=='__main__':
    R=list(T(3).map(uno,sorted(glob.glob(B+'*.json'))))
    if not R: raise RuntimeError('Falta el banco de verdad conocida')
    print('pieza | coinciden cubre acierta | medias | discrepan || error en cents de cada candidato a Sa')
    for n,o,s,*_ in R:print('%-14s'%n,' '.join('%6.1f'%x for x in o),'||',s)
    print('MEDIA         ',' '.join('%6.1f'%x for x in np.nanmean([o for _,o,*_ in R],0)))
    # La media de arriba da el mismo peso a cada pieza; estas tablas cuentan cuadros de 10 ms.
    tabla('Sa dado, por cuadros',[(r[0],r[3],'') for r in R])
    tabla('Sa automático, por cuadros y en Hz absolutos (no depende de qué Sa eligió)',[(r[0],r[4],'| Sa %.1f Hz; el verdadero es %.1f (%+d cents)'%(r[5],r[6],round(1200*np.log2(r[5]/r[6])))) for r in R])
