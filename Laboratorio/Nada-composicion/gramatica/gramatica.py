"""python gramatica.py tr.json salida.json [--sin-reserva] · gramática medida de cada raga. Campos explicados en `_doc` del propio archivo."""
import sys;from comun import *
V=carga(sys.argv[1])
# AUTRIM rotula Jhinjhoti sin Ga, pero Ga ocupa el 14-17 % del tiempo quieto en sus dos intérpretes y en las dos curvas
CORRIGE={'Jhinjhoti':'SRGmPDn'}
MAL={'Uday Bhawalkar'} # errores de octava conocidos (~2 %; Miyan ki malhar 6 %)
esc=lambda v:CORRIGE.get(v['raga'],v['escala'])
R=sorted({v['raga'] for v in V});DOC={
 'letras':'S r R g G m M P d D n N; m = Ma natural, M = Ma tivra (al revés que en ragas.js). La comilla marca octava aguda RELATIVA a la primera octava del giro, no registro',
 'fuente':'curva de Nāda (e>0) pasada por notas.js; solo notas quietas (sin toques), iguales seguidas unidas, se enlazan si entre ellas hay <=0,5 s y ningún silencio de 0,35 s. Solo se listan enlaces y giros que también aparecen en la curva de AUTRIM',
 'peso':'nota: [% del tiempo quieto, % de las notas, % del tiempo total sonado (quieto o de paso), duración mediana en s]',
 'reposo':'nota: [veces que acaba frase antes de 0,5 s o más de silencio, % de todos los reposos]','inicio':'lo mismo para la primera nota. null (también en reposo) si las dos curvas no se parecen: r < 0,8 entre notas; el inicio es el dato menos fiable',
 'sube / baja':'enlaces dirigidos "ab": [cuenta, probabilidad suavizada de b en esa dirección tras a, vídeos en que aparece]. Suma sube+baja de una misma a ≈ 1 (faltan los enlaces de 1 vez). p=(n+5·q)/(N_a+5), q = lo que hacen los demás ragas que tienen esas notas',
 'paso':'nota: [se posa en ella al subir de largo, la sobrepasa sin posarse, ídem al bajar ×2]. Sobrepasar NO es prohibir: la voz puede deslizarse por ella',
 'omite':'notas que al subir (o bajar) se sobrepasan claramente más que en la otra dirección, en las dos curvas y en todos los vídeos con datos. Es medida de estos vídeos, no norma',
 'giros':'hasta 4 notas: [giro, cuenta, veces más frecuente que en los demás ragas que tienen esas notas, G² con signo, vídeos en que aparece]',
 'registro':'semitonos desde Sa medio: percentiles 2, 10, 50, 90 y 98 del tiempo sonado; reparto % grave/medio/agudo','domina':'nota con más tiempo quieto, y la segunda','fuertes / débiles':'peso quieto por nota relativo a repartir por igual entre las notas del raga: >=1,4 / <=0,4',
 'dos_formas':'veces que se siguen las dos formas de una nota (T16), y por cada 100 enlaces','ajenas':'notas fuera de la escala con >=1,5 % del tiempo quieto en ambas curvas: kan, afinación o rótulo dudoso','n':'notas quietas, enlaces y tramos enlazados','fiab':'parecido (r) de los enlaces entre la curva de Nāda y la de AUTRIM',
 'reserva':'SIN los vídeos de J. Mevundi, M. A. Khan y V. Sahasrabuddhe, guardados para la prueba final: apto para integrar' if '--sin-reserva' in sys.argv else 'CON todos los vídeos, incluidos los de prueba final: solo consulta, no integrar','cautela':'un solo intérprete en la mayoría: estilo, pieza y raga se confunden. Extractos de 7 a 18 min. Los errores comunes a ambas curvas no se ven aquí'}
B={}
for v in V:
    e=esc(v);r={}
    for f in 'NA':
        F,aj,n=en_escala(frases(v,f),e);r[f]={'F':F,'T':trans(F),'C':cruces(F,e),'g':collections.Counter()}
        for k in(2,3,4):r[f]['g'].update(ngramas(F,k))
        r[f]['w0']=peso(frases(v,f))
    B[id(v)]=r
def g2(a,na,b,nb):
    """razón de verosimilitud de a/na frente a b/nb, con signo"""
    p=(a+b)/(na+nb);t=0
    for x,n in((a,na),(b,nb)):
        for y,q in((x,p),(n-x,1-p)):
            if y>0:t+=y*math.log(y/(n*q))
    return 2*t*(1 if a/na>b/max(1,nb) else -1)
out={'_doc':DOC,'ragas':{}};tab=[]
for r in R:
    W=[v for v in V if v['raga']==r];O=[v for v in V if v['raga']!=r];e=esc(W[0]);G=[i for i in range(12) if SW[i] in e];z=lambda f,k:sum(B[id(v)][f][k] for v in W)
    F=[f for v in W for f in B[id(v)]['N']['F']];FA=[f for v in W for f in B[id(v)]['A']['F']]
    w=sum(peso(B[id(v)]['N']['F']) for v in W);c=sum(peso(B[id(v)]['N']['F'],False) for v in W);h=np.sum([v['tot'] for v in W],0);tt=np.array([h[i::12].sum() for i in range(12)],float)
    dur={i:np.median([q[1] for f in F for q in f if q[2]%12==i] or [0]) for i in G};I=sum(ini_fin(v,'N',e)[0] for v in W);Z=sum(ini_fin(v,'N',e)[1][0] for v in W)
    T,TA=z('N','T'),z('A','T')
    gT=sum(B[id(v)]['N']['T'] for v in O if set(e)<=set(esc(v))) if any(set(e)<=set(esc(v)) for v in O) else 0
    gT=gT+sum(B[id(v)]['N']['T'] for v in O)*.05;M=np.zeros((2,12,12));M[np.ix_([0,1],G,G)]=1;gT=gT*M+.2*M*(1-np.eye(12))
    d={'escala':e,'videos':[[v['artista'],v['forma']] for v in W],'interpretes':len({v['artista'] for v in W}),'n':[int(c.sum()),int(T.sum()),len(F)],
       'fiab':round(float(np.mean([np.corrcoef(B[id(v)]['N']['T'][np.ix_([0,1],G,G)].ravel(),B[id(v)]['A']['T'][np.ix_([0,1],G,G)].ravel())[0,1] for v in W])),2),
       'peso':{SW[i]:[round(100*w[i]/w.sum(),1),round(100*c[i]/c.sum(),1),round(100*tt[i]/tt.sum(),1),round(float(dur[i]),2)] for i in G}}
    q=np.array([w[i]/w.sum()*len(G) for i in G]);d['domina']=[SW[G[i]] for i in np.argsort(-q)[:2]];d['fuertes']=''.join(SW[g] for g,x in zip(G,q) if x>=1.4);d['debiles']=''.join(SW[g] for g,x in zip(G,q) if x<=.4)
    for k,x in(('reposo',Z),('inicio',I)):d[k]={SW[i]:[int(x[i]),round(100*x[i]/x.sum())] for i in sorted(G,key=lambda i:-x[i]) if x[i]}
    IA,ZA=[sum(ini_fin(v,'A',e)[0] for v in W),sum(ini_fin(v,'A',e)[1][0] for v in W)]
    for k,x,y in(('reposo',Z,ZA),('inicio',I,IA)):
        if np.corrcoef(x[G],y[G])[0,1]<.8:d[k]=None
    N=T.sum((0,2));nv=sum((B[id(v)]['N']['T']>0).astype(int) for v in W)
    for D,k in((0,'sube'),(1,'baja')):
        L=[]
        for a in G:
            q=gT[:,a]/gT[:,a].sum()
            for b in G:
                if T[D,a,b]>=2 and TA[D,a,b]>=1:L.append((a,b,[int(T[D,a,b]),round(float((T[D,a,b]+5*q[D,b])/(N[a]+5)),2),int(nv[D,a,b])]))
        d[k]={SW[a]+SW[b]:x for a,b,x in sorted(L,key=lambda y:(y[0],-y[2][0]))}
    C,CA=z('N','C'),z('A','C');d['paso']={SW[i]:[int(C[0,i,0]),int(C[0,i,2]),int(C[1,i,0]),int(C[1,i,2])] for i in G if i};d['omite']={'subir':'','bajar':''}
    ta=lambda X,D,i:(X[D,i,0]+.5)/(X[D,i,0]+X[D,i,2]+1)
    for i in G:
        for D,k in((0,'subir'),(1,'bajar')):
            ok=True
            for X in(C,CA):
                n1=X[D,i,0]+X[D,i,2];n2=X[1-D,i,0]+X[1-D,i,2];ok&=n1>=15 and n2>=15 and ta(X,D,i)<=.35 and ta(X,1-D,i)>=2*ta(X,D,i) and ta(X,1-D,i)-ta(X,D,i)>=.2
            for v in W:
                X=B[id(v)]['N']['C'];ok&=X[D,i].take([0,2]).sum()<6 or X[1-D,i].take([0,2]).sum()<6 or ta(X,D,i)<ta(X,1-D,i)
            if ok:d['omite'][k]+=SW[i]
    gr=sum((B[id(v)]['N']['g'] for v in W),collections.Counter());gA=sum((B[id(v)]['A']['g'] for v in W),collections.Counter());ln={k:sum(q for g,q in gr.items() if len(g)==k) for k in(2,3,4)};L=[]
    for g,n in gr.items():
        if len(g)<3 or n<5 or gA[g]<3:continue
        need={SW[x%12] for x in g};K=[v for v in O if need<=set(esc(v))]
        if len(K)<3:continue
        b=sum(B[id(v)]['N']['g'][g] for v in K);nb=sum(sum(q for y,q in B[id(v)]['N']['g'].items() if len(y)==len(g)) for v in K);s=g2(n,ln[len(g)],b,nb)
        if s>10.8:L.append([txt(g),n,round((n/ln[len(g)])/((b+.5)/nb),1),round(s),sum(B[id(v)]['N']['g'][g]>0 for v in W)])
    L.sort(key=lambda x:(-(x[4]>=min(2,len(W))),-x[3]));d['giros']=L[:14]
    cu=np.cumsum(h)/h.sum();d['registro']={'p':[int(np.searchsorted(cu,p))-24 for p in(.02,.1,.5,.9,.98)],'zonas':[round(100*h[:24].sum()/h.sum()),round(100*h[24:36].sum()/h.sum()),round(100*h[36:].sum()/h.sum())]}
    par=[(1,2),(3,4),(5,6),(8,9),(10,11)];k={SW[a]+SW[b]:[int(T[0,a,b]),int(T[1,b,a])] for a,b in par if a in G and b in G};
    if k:d['dos_formas']={**k,'por100':round(100*sum(map(sum,k.values()))/T.sum(),1)};kA=sum(TA[0,a,b]+TA[1,b,a] for a,b in par if a in G and b in G);d['dos_formas']['por100_autrim']=round(100*float(kA)/TA.sum(),1)
    x,y=[sum(B[id(v)][f]['w0'] for v in W) for f in 'NA'];d['ajenas']={SW[i]:round(100*x[i]/x.sum(),1) for i in range(12) if i not in G and min(x[i]/x.sum(),y[i]/y.sum())>=.015}
    if any(v['artista'] in MAL for v in W):d['octava_dudosa']=True
    out['ragas'][r]=d
def J(o,s=0):
    if s<2 and isinstance(o,dict):return '{\n'+',\n'.join(' '*(s+1)+json.dumps(k,ensure_ascii=False)+':'+J(v,s+1) for k,v in o.items())+'}'
    return json.dumps(o,ensure_ascii=False,separators=(',',':'))
if len(sys.argv)>2:open(sys.argv[2],'w',encoding='utf8').write(J(out)+'\n')
print(len(out['ragas']),'ragas; con dos o más intérpretes',sum(d['interpretes']>1 for d in out['ragas'].values()))
