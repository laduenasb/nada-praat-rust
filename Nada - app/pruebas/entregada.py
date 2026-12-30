"""La lectura de notas de la app tal como se entrega, de punta a punta, frente a la que hacía con Praat. Misma referencia para las dos: la curva de AUTRIM y, en el banco, las notas conocidas.
NADA_EXE=nada.exe NADA_SALIDA=carpeta NADA_PRAAT_BANCO=carpeta python entregada.py [cuántos | todos]"""
import sys
from segunda import *
def fila(k):
    n_=CA.nuestra(D/k); v,va=verdad(k,len(n_[1])); r=CA.nuestra(PB/k if k[:2]=='b_' else CA.P/'medidas-eje'/k); ok=va&~np.isnan(v); o=[]
    for m,c,e,p in(n_,r):
        w=min(len(c),len(v)); c,e,V,K,A=c[:w],e[:w],v[:w],ok[:w],va[:w]; d=np.abs(c-V); f=e==1; s=e>0; oc=np.abs(d-1200)<100
        o.append([K.sum(),(f&K).sum(),(f&K&(d<50)).sum(),(f&K&(d<20)).sum(),(s&K).sum(),(s&K&(d<50)).sum(),(s&K&oc).sum(),(f&K&oc).sum(),(f&A&np.isnan(V)).sum()])
    return k,np.array(o,float)
if __name__=='__main__':
    D.mkdir(parents=True,exist_ok=True); L=[(k,CA.RAIZ/'Videos de ragas'/a,sa) for k,a,sa in lista(sys.argv[1])]+[('b_'+os.path.basename(b),b[:-5]+'_todo.wav',json.load(open(b))['sa']) for b in sorted(glob.glob(B.B+'*.json'))]
    list(T(4).map(mide,L)); aj={k for k,_,_ in lista(9)}
    with PP(5) as ex: R=list(ex.map(fila,[k for k,_,_ in L]))
    for t,G in(('vídeos no usados para ajustar',[r for k,r in R if k[:2]!='b_' and k not in aj]),('banco de notas conocidas',[r for k,r in R if k[:2]=='b_'])):
        A=np.array(G); print(f'{t} ({len(G)})')
        for i,n in enumerate(('entregada','con Praat')):
            q=A[:,i].sum(0); print(f'  {n:10} firme: cubre {100*q[1]/q[0]:.1f} %, a <50 c {100*q[2]/q[1]:.2f} %, a <20 c {100*q[3]/q[1]:.2f} %, octava {100*q[7]/q[1]:.2f} % | todo lo dibujado: cubre {100*q[4]/q[0]:.1f} %, a <50 c {100*q[5]/q[4]:.2f} %, octava {100*q[6]/q[4]:.2f} % | en silencio {100*q[8]/(q[1]+q[8]):.1f} %')
        g=np.random.default_rng(1).integers(0,len(G),(4000,len(G))); Q=A[g].sum(1); z=lambda a,b:np.percentile(100*(Q[:,0,a]/Q[:,0,b]-Q[:,1,a]/Q[:,1,b]),[2.5,97.5]); print('  diferencia (95 %%): firme cubre %+.1f a %+.1f · acierto firme %+.2f a %+.2f · acierto de todo %+.2f a %+.2f'%(*z(1,0),*z(2,1),*z(5,4))); a=A[:,:,2]/A[:,:,1]; print('  piezas en que acierta más la entregada:',(a[:,0]>a[:,1]).sum(),'de',len(G),'| peor pieza',f'{100*a[:,0].min():.1f} % frente a {100*a[:,1].min():.1f} %')
