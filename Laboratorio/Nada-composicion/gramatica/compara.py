"""python compara.py tr.json nada.json · enlaces, peso y reposos de Nāda frente a las grabaciones. Notación de ragas.js (M natural, m tivra)."""
import sys;from comun import *
V=carga(sys.argv[1]);W=carga(sys.argv[2]);L='SrRgGMmPdDnN';FL='/\\'
def lj(L):return json.dumps(L)
for r in dict.fromkeys(w['nada'] for w in W):
    P=[w for w in W if w['nada']==r];Q=[v for v in V if v['raga']==P[0]['raga']]
    if not Q:continue
    e=P[0]['escala'];f=lambda v,k:en_escala(frases(v,k),e)[0];s=lambda X,k,g:sum(g(f(v,k)) for v in X)
    TN,TA,TC,TP=s(Q,'N',trans),s(Q,'A',trans),s(P,'N',trans),s(P,'P',trans);n,nA,nC,nP=[x.sum() for x in(TN,TA,TC,TP)]
    print(f"\n== {r} ({len(Q)} vídeos, {len({v['artista'] for v in Q})} intérpretes; enlaces reales {n:.0f}, Nāda {nC:.0f})")
    falta=[];sobra=[]
    for D in(0,1):
        for a in range(12):
            for b in range(12):
                x,y,z,p=TN[D,a,b],TA[D,a,b],TC[D,a,b],TP[D,a,b];k=sum(trans(f(v,'N'))[D,a,b]>0 for v in Q);no=f"{L[a]}{FL[D]}{L[b]}"
                if x>=5 and y>=4 and x/n>=.012 and z/nC<x/n/6:falta.append((x/n,f"{no} {x:.0f} ({100*x/n:.1f} %; Nāda {100*z/nC:.1f} %, partitura {100*p/nP:.1f} %; en {k} de {len(Q)})"))
                es=z/nC*n
                if es>=5 and x/n<z/nC/6 and y/nA<z/nC/6:sobra.append((z/nC,f"{no} Nāda {100*z/nC:.1f} % (partitura {100*p/nP:.1f} %), real {x:.0f} de {es:.0f} esperadas"))
    print(' FALTA:','; '.join(t for _,t in sorted(falta,reverse=True)) or '—');print(' SOBRA:','; '.join(t for _,t in sorted(sobra,reverse=True)) or '—')
    w=lambda X,g:(lambda y:100*y/y.sum())(sum(g(v)/g(v).sum() for v in X))
    a,b=w(Q,lambda v:peso(f(v,'N'))),w(P,lambda v:peso(f(v,'N')));c,d=[(lambda y:100*y/y.sum())(sum(ini_fin(v,'N',e)[1][0] for v in X)) for X in(Q,P)]
    G=[i for i in range(12) if SW[i] in e];print(' peso real/Nāda:',' '.join(f"{L[i]} {a[i]:.0f}/{b[i]:.0f}" for i in G),'| reposo:',' '.join(f"{L[i]} {c[i]:.0f}/{d[i]:.0f}" for i in G))
