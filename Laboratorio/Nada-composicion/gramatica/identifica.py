"""python identifica.py tr.json [N|A|F] · deja un vídeo fuera (y los del mismo raga por el mismo intérprete) y pregunta de qué raga es, con modelos de los demás.
   Sin mirar la escala rotulada. Modelos fijados de antemano, sin ajustar parámetros con el acierto."""
import sys;from comun import *
def grams(F,n):
    """n-grama con n-1 notas de contexto; clase de altura + dirección"""
    c=collections.Counter()
    for f in F:
        s=[q[2] for q in f]
        for i in range(n-1,len(s)):
            g=s[i-n+1:i+1];c[(g[0]%12,)+tuple((x%12,int(x>y)) for y,x in zip(g,g[1:]))]+=1
    return c
def rasgos(F):return {'h':np.sqrt(peso(F)/max(1e-9,peso(F).sum())),1:grams(F,1),2:grams(F,2),3:grams(F,3)}
def suma(L):
    r={'h':np.sqrt(np.mean([x['h']**2 for x in L],0))}
    for n in(1,2,3):
        c=collections.Counter()
        for x in L:
            t=max(1,sum(x[n].values()))
            for k,q in x[n].items():c[k]+=q*300/t   # cada vídeo pesa igual (como 300 sucesos): que un vídeo largo no mande
        r[n]=c
    return r
def modelo(M,fondo,a=20):
    """probabilidad con retroceso: trigrama <- bigrama <- nota suelta <- fondo de todos los ragas"""
    t1=sum(M[1].values());f1=sum(fondo[1].values());ctx2=collections.Counter();ctx3=collections.Counter()
    for k,q in M[2].items():ctx2[k[0]]+=q
    for k,q in M[3].items():ctx3[k[:2]]+=q
    def p1(x):return(M[1][(x,)]+2*(fondo[1][(x,)]+.5)/(f1+6))/(t1+2)
    def p2(a0,b):return(M[2][(a0,b)]+a*p1(b[0])*.5)/(ctx2[a0]+a)
    def p3(a0,b,c):return(M[3][(a0,b,c)]+a*p2(b[0],c))/(ctx3[(a0,b)]+a)
    return p1,p2,p3
def puntua(x,M,m):
    p1,p2,p3=m;n=lambda c:max(1,sum(c.values()))
    e1=sum(q*math.log(p1(k[0])) for k,q in x[1].items())/n(x[1]);e2=sum(q*math.log(p2(*k)) for k,q in x[2].items())/n(x[2]);e3=sum(q*math.log(p3(*k)) for k,q in x[3].items())/n(x[3])
    b1=sum(q*math.log(p1(k[1][0])) for k,q in x[2].items())/n(x[2])
    return {'peso de las notas':float(x['h']@M['h']),'enlaces de 2':e2,'enlaces de 3':e3,'solo el orden (enlaces menos peso)':e2-b1,'peso + enlaces de 3':e1+e3}
if __name__=='__main__':
    V=carga(sys.argv[1]);fu='A' if 'A' in sys.argv else 'N';X=[rasgos(frases(v,fu)) for v in V];R=sorted({v['raga'] for v in V});esc={v['raga']:v['escala'] for v in V}
    J=[i for i,v in enumerate(V) if any(w['raga']==v['raga'] and w['artista']!=v['artista'] for w in V)]
    D=[]
    for i in J:
        T=[k for k in range(len(V)) if k!=i and not(V[k]['raga']==V[i]['raga'] and V[k]['artista']==V[i]['artista'])];fondo=suma([X[k] for k in T]);P={}
        for r in R:
            M=suma([X[k] for k in T if V[k]['raga']==r]);P[r]=puntua(X[i],M,modelo(M,fondo))
        D.append((i,P))
    print(f'fuente {fu}: {len(J)} vídeos de {len({V[i]["raga"] for i in J})} ragas; {len(R)} candidatos; azar {100/len(R):.1f} %')
    for m in next(iter(D[0][1].values())):
        a1=a3=0;err=[];ge=g=0;gz=0;mism=0;err2=[]
        for i,P in D:
            o=sorted(R,key=lambda r:-P[r][m]);ver=V[i]['raga'];a1+=o[0]==ver;a3+=ver in o[:3]
            if o[0]!=ver:
                err.append(f'{ver} ({V[i]["artista"].split()[0]}) -> {o[0]}');mism+=any(w['raga']==o[0] and w['artista']==V[i]['artista'] for w in V)
            C=[r for r in R if esc[r]==esc[ver]]
            if len(C)>1:
                g+=1;gz+=1/len(C);b=max(C,key=lambda r:P[r][m]);ge+=b==ver
                if b!=ver:err2.append(f'{ver} ({V[i]["artista"].split()[0]}) -> {b}')
        n=len(D);p=a1/n;ic=1.96*math.sqrt(p*(1-p)/n)
        print(f'\n{m}: primero {a1}/{n} = {100*p:.0f} % (±{100*ic:.0f}); entre los tres primeros {100*a3/n:.0f} %; con las mismas notas {ge}/{g} = {100*ge/g:.0f} % (azar {100*gz/g:.0f} %); fallos hacia un raga que canta el mismo intérprete {mism}/{len(err)}')
        if m=='peso + enlaces de 3' or m.startswith('solo'):print('  fallos:','; '.join(err));print('  entre iguales:','; '.join(err2))
    # ragas con las mismas notas y un solo vídeo: media grabación contra la otra media. MISMO intérprete y misma pieza: es un techo optimista
    print('\nMitad contra mitad entre ragas con las mismas notas (mismo vídeo; cota optimista)')
    A=[frases(v,fu) for v in V];mid=[v[fu][-1][0]/2 for v in V];H=[[rasgos([f for f in F if (f[0][0]>=m)==h]) for h in(0,1)] for F,m in zip(A,mid)]
    gr=collections.defaultdict(list)
    for i,v in enumerate(V):gr[v['escala']].append(i)
    ok={k:0 for k in('peso de las notas','solo el orden (enlaces menos peso)','peso + enlaces de 3')};n=0;az=0;conf=collections.defaultdict(list)
    for e,I in gr.items():
        C=sorted({V[i]['raga'] for i in I})
        if len(C)<2:continue
        for i in I:
            for h in(0,1):
                tr=[H[k][1-h] if k==i else X[k] for k in range(len(V)) if k==i or V[k]['raga']!=V[i]['raga']];rg=[V[k]['raga'] for k in range(len(V)) if k==i or V[k]['raga']!=V[i]['raga']];fo=suma(tr);P={}
                for r in C:M=suma([t for t,q in zip(tr,rg) if q==r]);P[r]=puntua(H[i][h],M,modelo(M,fo))
                n+=1;az+=1/len(C)
                for m in ok:
                    b=max(C,key=lambda r:P[r][m]);ok[m]+=b==V[i]['raga']
                    if b!=V[i]['raga']:conf[m].append(V[i]['raga']+' -> '+b)
    for m in ok:print(f'  {m}: {ok[m]}/{n} = {100*ok[m]/n:.0f} % (azar {100*az/n:.0f} %). Confunde: '+'; '.join(f'{k} ×{q}' if q>1 else k for k,q in collections.Counter(conf[m]).items()))
