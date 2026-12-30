"""Subidas de Yaman y roce de Multani: videos sin reserva y Nada (curva) por el MISMO medidor. python mismo_medidor.py <carpeta> <carpeta>..."""
import sys,os,argparse,collections
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','juez')); import juez as J
def sube(notas):
    c=collections.Counter(); p=None
    for t,d,s,f in notas:
        s=int(s)
        if p and t-p[1]<1.5 and 0<s-p[0]<=7: c[(p[0]%12,s%12)]+=1
        p=(s,t+d)
    return c
def di(n,L):
    c=sum((sube(x) for x in L),collections.Counter())
    q=lambda a,b: (100*c[(a,b)]/max(1,sum(v for k,v in c.items() if k[1]==b)),sum(v for k,v in c.items() if k[1]==b))
    print(f"{n:34} Pa entre las llegadas a Dha subiendo {q(7,9)[0]:5.1f}% (n={q(7,9)[1]})   Sa entre las llegadas a Re {q(0,2)[0]:5.1f}% (n={q(0,2)[1]})")
def re(n,L):
    a=b=0
    for x in L:
        x=[[t,d,int(s)] for t,d,s,f in x]
        for i in range(2,len(x)):
            if x[i][2]%12==1 and x[i][0]-x[i-1][0]-x[i-1][1]<.6:
                if x[i-1][2]%12==3: b+=1
                elif x[i-1][2]%12==0 and x[i-2][2]%12==3 and x[i-1][1]<.35: a+=1; b+=1
    print(f"{n:34} ga->re al bajar, con roce breve de Sa: {a} de {b}")
R=[v for v in J.carga_real() if not v['reserva']]
for r,f in(('Yaman',di),('Multani',re)):
    for v in R:
        if v['raga'].lower().startswith(r.lower()) and 'kalyan' not in v['raga']: f('vídeo '+v['raga']+' '+v['artista'],[v['notas']])
    for d in sys.argv[1:]:
        a=argparse.Namespace(semillas='u1,u2,u3,u4,u5,u6',otras=1,formas='khayal',ins='voz',min=30,ragas=r,orden=None,sin_copia=True)
        f('Nada '+os.path.basename(d),[e['notas'] for x in J.rinde(d,a) for e in x['ext']])
