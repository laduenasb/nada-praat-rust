"""Piezas comunes: de la transcripción a frases, pesos, transiciones y n-gramas. Letras de los datos: m = Ma natural, M = Ma tivra."""
import json,math,collections,re,sys
import numpy as np
SW='SrRgGmMPdDnN'
CORTE=.35   # s de silencio que separan frases
ENLACE=.5   # s máximos entre dos notas quietas para llamarlas seguidas
REPOSO=.5   # s de silencio que cierran una frase
RESERVA=re.compile('mevundi|mashkoor|sahas+r?abuddh?e',re.I)   # intérpretes que el juez guarda para la decisión final
def carga(f):
    """con --sin-reserva en la línea de órdenes, sin los vídeos de los tres intérpretes reservados"""
    V=json.load(open(f,encoding='utf8'));return [v for v in V if not RESERVA.search(v['artista'])] if '--sin-reserva' in sys.argv else V
def frases(v,f,toques=False,ventana=None):
    """tramos enlazados [[(t,d,s,k),…],…] de la fuente f; junta notas iguales seguidas. Los toques dudosos nunca cuentan.
    Se corta donde hay silencio >= CORTE o donde pasan más de ENLACE s de altura en movimiento (el enlace sería una suposición).
    ventana: tramos en que ambas fuentes son comparables"""
    S=v['sil'+f];o=[];u=None;j=0
    for t,d,s,ce,k,du in v[f]:
        if k and (not toques or du):continue
        if ventana and not any(a<=t and t+d<=b for a,b in ventana):u=None;continue
        if u is not None:
            while j<len(S) and S[j][1]<=u:j+=1
            i=j;cal=False
            while i<len(S) and S[i][0]<t:cal|=min(t,S[i][1])-max(u,S[i][0])>=CORTE;i+=1
        if u is None or cal or t-u>ENLACE:o.append([])
        q=o[-1]
        if q and q[-1][2]==s:w=q[-1];q[-1]=(w[0],w[1]+d,s,w[3]and k)
        else:q.append((t,d,s,k))
        u=t+d
    return o
def en_escala(F,esc):
    """a la nota de la escala: quita las ajenas (errores, kan, notas de paso) y vuelve a unir; devuelve también cuántas eran"""
    o=[];aj=n=0
    for f in F:
        g=[]
        for q in f:
            n+=1
            if SW[q[2]%12] not in esc:aj+=1;continue
            if g and g[-1][2]==q[2]:g[-1]=(g[-1][0],g[-1][1]+q[1],q[2],0)
            else:g.append(q)
        if g:o.append(g)
    return o,aj,n
def peso(F,tiempo=True):
    w=np.zeros(12)
    for f in F:
        for t,d,s,k in f:w[s%12]+=d if tiempo else 1
    return w
def trans(F):
    """T[0=sube|1=baja][a][b], por clase de altura"""
    T=np.zeros((2,12,12))
    for f in F:
        for a,b in zip(f,f[1:]):T[0 if b[2]>a[2] else 1,a[2]%12,b[2]%12]+=1
    return T
def ini_fin(v,f,esc=SW,ventana=None):
    """notas iniciales y de reposo final. Una frase va de silencio a silencio (>= REPOSO s). Final = la última nota quieta si acaba a <= 0,25 s del silencio; inicial, igual al otro lado"""
    i=np.zeros(12);z=np.zeros((2,12));N=[n for n in v[f] if not n[4] and SW[n[2]%12] in esc and(not ventana or any(a<=n[0] and n[0]+n[1]<=b for a,b in ventana))];k=0
    for a,b in v['sil'+f]:
        if b-a<REPOSO:continue
        while k<len(N) and N[k][0]+N[k][1]<=a+.1:k+=1
        if k and a-N[k-1][0]-N[k-1][1]<=.25:z[0,N[k-1][2]%12]+=1;z[1,N[k-1][2]%12]+=N[k-1][1]
        if k<len(N) and -.1<=N[k][0]-b<=.25:i[N[k][2]%12]+=1
    return i,z
def ngramas(F,n):
    c=collections.Counter()
    for f in F:
        for i in range(len(f)-n+1):
            g=[q[2] for q in f[i:i+n]];b=12*(min(g)//12);c[tuple(x-b for x in g)]+=1
    return c
def txt(g):return ' '.join(SW[x%12]+("'" if x>=12 else '') for x in g)
def cruces(F,esc):
    """por nota x de la escala, al subir y al bajar: [pasa posándose, llega y da la vuelta, salta por encima]"""
    G=[i for i in range(12) if SW[i] in esc];R=np.zeros((2,12,3))
    for f in F:
        s=[q[2] for q in f]
        for i in range(1,len(s)):
            a,b=s[i-1],s[i];d=0 if b>a else 1
            for x in range(min(a,b)+1,max(a,b)):
                if x%12 in G:R[d,x%12,2]+=1
            if i+1<len(s):R[d,b%12,0 if (s[i+1]>b)==(d==0) else 1]+=1
            else:R[d,b%12,1]+=1
    return R
def coseno(a,b):
    a,b=np.ravel(a),np.ravel(b);n=np.linalg.norm(a)*np.linalg.norm(b);return float(a@b/n) if n else 0.
