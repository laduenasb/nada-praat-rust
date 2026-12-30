"""Comparacion emparejada por forma y tramo (juez.py solo la da para khayal). python porforma.py <nueva> <base> <forma> <semillas>. Positivo = gana la nueva en A y B."""
import sys,os,argparse,collections,numpy as np
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','juez')); import juez as J
n,b,forma,sem=sys.argv[1:5]; a=argparse.Namespace(semillas=sem,otras=9,formas=forma,ins='voz',min=30,orden=None,sin_copia=False,ragas='Bhairav,Deshkar,Todi,Bhimpalasi,Marwa,Yaman,Bhoopali,Kamod,Malkauns')
R=J.carga_real(); E=[J.evalua(J.rinde(d,a),R,a,np.random.default_rng(1)) for d in(n,b)]
for q in 'ABC':
    x,y=E[0][q].get('_piezas',{}),E[1][q].get('_piezas',{}); g=collections.defaultdict(list)
    for k in x:
        if k in y: g[k.split('|')[3] if k.count('|')>2 else 'todo'].append((k.split('|')[0],y[k],x[k]))
    for t,v in g.items():
        d=[u[1]-u[2] for u in v]; print(q,t.ljust(10),f"base {np.mean([u[1] for u in v]):.3f} nueva {np.mean([u[2] for u in v]):.3f} dif {np.mean(d):+.3f}",J.iv(J.ic(d,np.random.default_rng(2),[u[0] for u in v],5000),3),'n',len(v))
for nom,e in zip(('nueva','base'),E): print(nom,'copia',{k:v for k,v in e.get('D',{}).items() if k[0]!='_' and isinstance(v,(int,float))})
