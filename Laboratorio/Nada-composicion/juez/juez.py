#!/usr/bin/env python
"""Juez de Nada. Uso (Bash, con PYTHONUTF8=1):
  python juez.py [CARPETA_SRC] [--semillas j1,j2] [--otras 1] [--ragas Yaman,Todi] [--formas khayal,dhrupad,contemplativa,instrumental]
                 [--ins voz|propio|bansuri...] [--min 30] [--contra OTRA_SRC] [--json salida.json] [--sin-copia] [--validar] [--reserva]
--contra compara dos src con las MISMAS semillas (diferencias emparejadas por pieza). --reserva: solo para la decision final; queda anotado."""
import json, sys, os, subprocess, argparse, time, math
import numpy as np, warnings
warnings.filterwarnings('ignore',category=RuntimeWarning)
AQ = os.path.dirname(os.path.abspath(__file__)); RAIZ = os.path.abspath(os.path.join(AQ, '../../..'))
BASE = os.path.join(RAIZ, 'Nada - codigo', 'src')
EQ = {'Bhairav':'Bhairav','Deshkar':'Deshkar','Todi':'Miyan ki todi','Bhimpalasi':'Bhimpalasi','Marwa':'Marva','Yaman':'Yaman','Bhoopali':'Bhupali','Kamod':'Kamod','Malkauns':'Malkauns',
 'Durga':'Durga','Darbari':'Darbari kanada','Kedar':'Kedar','Hansadhwani':'Hansadhvani','Hindol':'Hindol','Gujari':'Gujari todi','Multani':'Multani','Madhuvanti':'Madhuvanti','Patdeep':'Patdip','Jaunpuri':'Jaunpuri','Puriya':'Puriya','Bageshri':'Bageshri'}
# parientes que comparten notas o casi: confundirse con ellos cuenta aparte
PAR = {'Yaman':['Yaman kalyan','Shuddh kalyan'],'Bhupali':['Deshkar','Shuddh kalyan'],'Deshkar':['Bhupali','Shuddh kalyan'],'Marva':['Puriya','Sohini'],'Bhimpalasi':['Patdip','Dhanashri'],'Miyan ki todi':['Gujari todi','Bahaduri todi','Multani'],'Malkauns':['Jogkauns'],'Bhairav':['Ramkali'],'Kamod':['Hamir','Kedar','Chhayanat']}
UMBRAL = {'aviso': 36, 'copia': 42}
KH = ['alap', 'lento', 'vivo']
DESC = dict(a_repite='repite la misma nota',a_vecina='pasos a la nota vecina',a_salto='saltos de 3 grados o mas',a_intervalo='tamano medio del intervalo (st)',a_sube='movimientos que suben',a_giro='cambios de direccion',a_idayvuelta='va y vuelve a la misma nota',a_ambito='ambito del minuto (st)',a_entropia='reparto entre las notas',a_domina='peso de la nota principal',a_notasFrase='notas por frase (log2)',a_ambitoFrase='ambito de la frase (st)',a_finLargo='la frase acaba en su nota mas larga',a_finMismo='acaba donde acabo la anterior',a_cima='sitio de la cima en la frase',a_finAltura='altura del final frente a la frase',
 b_notas_s='notas por segundo (log2)',b_toques_s='toques por segundo',b_ioi='tiempo entre ataques (log2 s)',b_ioiVaria='variedad de ese tiempo',b_rapidas='notas muy rapidas (<0,2 s)',b_ioiSalto='brusquedad del ritmo',b_dur='duracion de nota (log2 s)',b_durVaria='variedad de duraciones',b_larga='notas mas largas (s)',b_suena='parte del tiempo que suena',b_frase='duracion de frase (log2 s)',b_fraseVaria='variedad de frases',b_pausa='pausas (log2 s)',b_pausaVaria='variedad de pausas',b_quieta='tiempo en nota quieta',b_seMueve='tiempo deslizando',b_vel='velocidad del deslizamiento (log2)',b_velAlta='deslizamientos mas rapidos (log2)',b_ondula='ondulacion 3-8 Hz en la nota (log2 c)',b_notaMovida='movimiento dentro de la nota (log2 c)',b_afinaVaria='variacion de afinacion (c)',b_ondaLenta='ondas lentas de la curva (log2 c)',b_entrada='entrada de la frase desde lejos (st)')

def carga_real():
    p = os.path.join(AQ, 'cache', 'real.json')
    if not os.path.exists(p): subprocess.run(['node', 'extraer-real.cjs'], cwd=AQ, check=True, stderr=subprocess.DEVNULL)
    if not os.path.exists(os.path.join(AQ, 'cache', 'copia.json')): subprocess.run(['node', 'base-copia.cjs'], cwd=AQ, check=True)
    R = json.load(open(p, encoding='utf8')); falsa = os.environ.get('JUEZ_RESERVA_FALSA')  # solo para probar el programa sin tocar la reserva
    if falsa: R = [dict(v, reserva=v['artista'] in falsa.split(',')) for v in R if not v['reserva']]
    return R
def rinde(src, a, var=0):
    sal = os.path.join(AQ, 'cache', f'nada-{os.getpid()}.json')
    o = dict(src=os.path.abspath(src), semillas=a.semillas.split(','), otras=a.otras, formas=a.formas.split(','), ins=a.ins, min=a.min, var=var, copia=0 if a.sin_copia else 1)
    if a.ragas: o['ragas'] = a.ragas.split(',')
    if a.orden: o['orden'] = a.orden.split(',')
    r = subprocess.run(['node', 'rinde-nada.cjs', sal, json.dumps(o)], cwd=AQ)
    if r.returncode: sys.exit('El compositor de esa carpeta no carga o falla; ver el error de arriba.')
    d = json.load(open(sal, encoding='utf8')); os.remove(sal); return d

# ---------- tabla de ventanas ----------
class T:  # X, est (estrato), grupo (interprete o raga de Nada), unidad (video o extracto)
    def __init__(s, F, filas): s.F=F; s.X=np.array([[w['r'].get(f) if w['r'].get(f) is not None else np.nan for f in F] for w,_ in filas],float).reshape(-1,len(F)); s.est=np.array([w['es'] for w,_ in filas]); s.gr=np.array([g[0] for _,g in filas]); s.un=np.array([g[1] for _,g in filas]); s.ra=np.array([g[2] for _,g in filas])
    def sub(s, m): r=T.__new__(T); r.F=s.F; [setattr(r,k,getattr(s,k)[m]) for k in('X','est','gr','un','ra')]; return r
def tabla_real(R, F, clave='vent', reserva=False): return T(F,[(w,(v['artista'],v['id'],v['raga'])) for v in R if v['reserva']==reserva for w in v[clave]])
def tabla_nada(N, F, clave='vent'):  # extractos de 10 ventanas como mucho, del tamano de un video
    L=[]
    for x in N:
        c={}
        for w in x[clave]:
            k=c.get(w['es'],0); c[w['es']]=k+1; L.append((w,(x['raga'],f"{x['raga']}|{x['forma']}|{x['semilla']}|{w['es']}|{k//10}",EQ.get(x['raga'],x['raga']))))
    return T(F,L)
def junta(a,b): r=T.__new__(T); r.F=a.F; [setattr(r,k,np.concatenate([getattr(a,k),getattr(b,k)])) for k in('X','est','gr','un','ra')]; return r

# ---------- clasificador: regresion logistica con freno (ridge), estandarizada por estrato con lo real de entrenamiento ----------
def normaliza(X, est, Xr, er):
    Z=np.zeros_like(X)
    for e in np.unique(est):
        q=Xr[er==e]; q=q if len(q)>15 else Xr; m=np.nanmedian(q,0); s=np.nanstd(q,0)+1e-6; Z[est==e]=np.clip((X[est==e]-m)/s,-4,4)
    return np.nan_to_num(Z)
def logistica(Z, y, w, lam=10.):
    A=np.c_[Z,np.ones(len(Z))]; b=np.zeros(A.shape[1]); P=np.eye(len(b))*lam; P[-1,-1]=1e-6
    for _ in range(12):
        p=1/(1+np.exp(-np.clip(A@b,-30,30))); W=w*p*(1-p)+1e-9; g=A.T@(w*(p-y))+P@b; d=np.linalg.solve((A*W[:,None]).T@A+P,g); b-=d
        if abs(d).max()<1e-5: break
    return b
def pesos(y, est):
    w=np.zeros(len(y))
    for e in np.unique(est):
        for c in(0,1):
            m=(est==e)&(y==c)
            if m.any(): w[m]=1/m.sum()
    # los estratos sin alguna de las clases no ensenan nada
    for e in np.unique(est):
        if len(np.unique(y[est==e]))<2: w[est==e]=0
    return w*200/max(w.sum(),1e-9)
def auc(p, n):
    if not len(p) or not len(n): return np.nan
    o=np.sort(n); return (np.searchsorted(o,p,'left')+np.searchsorted(o,p,'right')).mean()/2/len(o)
def pliegues(gr, k, rng):
    g=np.unique(gr); g=rng.permutation(g); return {x:i%k for i,x in enumerate(g)}
def puntua(P, N, rng, k=5, porvideo=True):
    """P: el sospechoso (Nada o un interprete). N: los demas. Aparta a la vez trozos de P (videos, o ragas de Nada) y personas enteras de N."""
    gp=P.un if porvideo else P.gr; fp=pliegues(gp,k,rng); fn=pliegues(N.gr,min(k,len(np.unique(N.gr))),rng); kn=len(set(fn.values()))
    ip=np.array([fp[x] for x in gp]); in_=np.array([fn[x] for x in N.gr]); sp=np.full(len(gp),np.nan); sn=np.zeros(len(N.gr)); cn=np.zeros(len(N.gr))
    for f in range(k):
        a=ip!=f; b=in_!=(f%kn)
        if not(~a).any() or not a.any(): continue
        Xt=np.r_[P.X[a],N.X[b]]; et=np.r_[P.est[a],N.est[b]]; y=np.r_[np.ones(a.sum()),np.zeros(b.sum())]; Z=normaliza(Xt,et,N.X[b],N.est[b]); c=logistica(Z,y,pesos(y,et))
        s=lambda q,m: np.c_[normaliza(q.X[m],q.est[m],N.X[b],N.est[b]),np.ones(m.sum())]@c
        sp[~a]=s(P,~a); sn[~b]+=s(N,~b); cn[~b]+=1
    return sp, np.where(cn>0,sn/np.maximum(cn,1),np.nan)
def resumen(sp, ep, sn, en):
    A=[];D=[];w=[]
    for e in np.unique(ep):
        p=sp[(ep==e)&~np.isnan(sp)]; n=sn[(en==e)&~np.isnan(sn)]
        if len(p)<5 or len(n)<5: continue
        A.append(auc(p,n)); D.append((p.mean()-n.mean())/math.sqrt((p.var()+n.var())/2+1e-9)); w.append(len(p))
    return (np.average(A,weights=w),np.average(D,weights=w)) if A else (np.nan,np.nan)
def suelo(R, rng, rep=3):
    o={}
    for i in np.unique(R.gr):
        if len(np.unique(R.un[R.gr==i]))<5: continue
        P=R.sub(R.gr==i); N=R.sub((R.gr!=i)&np.isin(R.est,np.unique(P.est))); v=[resumen(*(lambda s:(s[0],P.est,s[1],N.est))(puntua(P,N,rng))) for _ in range(rep)]; o[i]=tuple(np.mean(v,0))
    return o
def igualado(P, N, rng, n=10, rep=8):
    """mismo tamano que un interprete: n extractos al azar"""
    v=[]
    for _ in range(rep):
        u=np.unique(P.un); q=P.sub(np.isin(P.un,rng.choice(u,min(n,len(u)),replace=False))); s=puntua(q,N,rng); v.append(resumen(s[0],q.est,s[1],N.est))
    return np.nanmean(v,0)
def ic_auc(P, N, sp, sn, rng, B=300):
    v=[];gp=np.unique(P.gr);gn=np.unique(N.gr);ip={g:np.where(P.gr==g)[0] for g in gp};iN={g:np.where(N.gr==g)[0] for g in gn}
    for _ in range(B):
        a=np.concatenate([ip[g] for g in rng.choice(gp,len(gp))]); b=np.concatenate([iN[g] for g in rng.choice(gn,len(gn))]); v.append(resumen(sp[a],P.est[a],sn[b],N.est[b]))
    return np.nanpercentile(np.array(v),[2.5,97.5],axis=0)

# ---------- distancia: no se satura y sirve pieza a pieza ----------
def unidades(t):
    U={}
    for u in np.unique(t.un):
        for e in np.unique(t.est[t.un==u]):
            m=(t.un==u)&(t.est==e)
            if m.sum()>=2: U[(u,e)]=(np.nanmean(t.X[m],0),t.gr[m][0],t.ra[m][0])
    return U
def referencia(U, e, sin=None):
    g={}
    for (u,x),(v,a,_) in U.items():
        if x==e and a!=sin: g.setdefault(a,[]).append(v)
    if not g: return None
    M=np.array([np.nanmean(v,0) for v in g.values()]); todo=np.concatenate([np.array(v) for v in g.values()]); return np.nanmean(M,0),np.nanstd(todo,0)+1e-6,M
def dist(v, ref): z=np.clip((v-ref[0])/ref[1],-5,5); return z, math.sqrt(np.nanmean(z**2))
def ic(v, rng, gr=None, B=1000):
    v=np.asarray(v,float); gr=np.arange(len(v)) if gr is None else np.asarray(gr); g=np.unique(gr); 
    if len(g)<2: return [None,None]
    d={x:v[gr==x] for x in g}; m=[np.concatenate([d[x] for x in rng.choice(g,len(g))]).mean() for _ in range(B)]; return [round(float(q),3) for q in np.percentile(m,[2.5,97.5])]

# ---------- juez C ----------
def cuenta(notas):
    u=np.full(12,0.); b=np.zeros((12,12)); p=None
    for t,d,s,f in notas:
        g=int(s)%12; u[g]+=min(d,2.)
        if p is not None and t-p[1]<1.5 and g!=p[0]: b[p[0],g]+=1
        p=(g,t+d)
    return u,b
class Ragas:
    def __init__(s, V):  # V: [(raga, id, notas)]
        s.V=[(r,i)+cuenta(n) for r,i,n in V]; s.rs=sorted({r for r,*_ in s.V})
    def modelo(s, sin=()):
        ub=sum(u/u.sum() for r,i,u,b in s.V); ub/=ub.sum(); bb=sum(b/max(1,b.sum()) for *_,b in s.V)+1e-3; bb/=bb.sum(1,keepdims=True); M={}
        for r in s.rs:
            q=[(u,b) for x,i,u,b in s.V if x==r and i not in sin]
            if not q: continue
            u=sum(x/x.sum() for x,_ in q)/len(q); b=sum(y for _,y in q); M[r]=(np.log((u+.02*ub)/1.02),np.log((b+8*bb)/(b+8*bb).sum(1,keepdims=True)))
        return M
def reconoce(notas, M, raga):
    u,b=cuenta(notas); u=u/u.sum(); n=max(1,b.sum()); P={r:float(u@m[0]) for r,m in M.items()}; Q={r:float((b*m[1]).sum()/n) for r,m in M.items()}; S={r:P[r]+Q[r] for r in M}
    o=sorted(S,key=S.get,reverse=True); ot=[x for x in o if x!=raga and x not in PAR.get(raga,[])]
    return dict(puesto=o.index(raga)+1,puesto_fam=1+sum(1 for x in ot if S[x]>S[raga]),margen=S[raga]-S[ot[0]],primero=o[0],paso=Q[raga],altura=P[raga])
def orden_ok(notas, M, raga, rng, n=20):
    """¿siguen las notas el orden del raga mejor que las mismas notas barajadas? en desviaciones tipicas"""
    s=np.array([q[2] for q in notas]); a=reconoce(notas,M,raga)['paso']; v=[]
    for _ in range(n): p=rng.permutation(s); v.append(reconoce([[q[0],q[1],int(x),q[3]] for q,x in zip(notas,p)],M,raga)['paso'])
    return (a-np.mean(v))/(np.std(v)+1e-9)

# ---------- juez E ----------
def grams(s,k=5): return [tuple(s[i:i+k]) for i in range(len(s)-k+1)]
def sinrep(notas): s=[q[2] for q in notas]; return [x for i,x in enumerate(s) if not i or x!=s[i-1]]
BL=250
def repite(notas,k=5):
    s=sinrep(notas)[:BL]
    if len(s)<BL: return None
    g=grams(s,k); return 1-len(set(g))/len(g)
def comparte(a,b,k=5):
    a,b=sinrep(a)[:BL],sinrep(b)[:BL]
    if len(a)<BL or len(b)<BL: return None
    A,B=set(grams(a,k)),set(grams(b,k)); return len(A&B)/min(len(A),len(B))

def evalua(N, R, a, rng, res=False, fijo=None):
    """todos los jueces sobre las piezas N. R: videos reales. res=True: los reales de prueba son los reservados"""
    out={}; fA=[f for f in DESC if f[0]=='a']; fB=[f for f in DESC if f[0]=='b']; kh=[x for x in N if x['forma']=='khayal']
    for J,F in(('A',fA),('B',fB)):
        o=out[J]={}; r=tabla_real(R,F); r=r.sub(np.isin(r.est,KH)); t=tabla_nada(kh,F)
        if len(t.un):
            if not res:
                sp,sn=puntua(t,r,rng,porvideo=False); A,D=resumen(sp,t.est,sn,r.est); q=ic_auc(t,r,sp,sn,rng); S=fijo[J] if fijo else suelo(r,np.random.default_rng(11)); o['_suelo']=S; sa=[x[0] for x in S.values()]; sd=[x[1] for x in S.values()]; m=igualado(t,r,np.random.default_rng(12),rep=16)
                o.update(auc=A,auc_ic=q[:,0].tolist(),d=D,d_ic=q[:,1].tolist(),auc_igualado=m[0],d_igualado=m[1],suelo_auc=np.mean(sa),suelo_auc_rango=[min(sa),max(sa)],suelo_d=np.mean(sd),suelo_d_rango=[min(sd),max(sd)])
                for e in KH: o['auc_'+e]=auc(sp[t.est==e],sn[r.est==e])
                w=np.isin(r.ra,list(EQ.values())); v=[(auc(sp[(t.est==e)&(t.ra==g)],sn[(r.est==e)&(r.ra==g)]),1) for g in np.unique(t.ra) for e in KH if ((t.est==e)&(t.ra==g)).sum()>2 and (w&(r.est==e)&(r.ra==g)).sum()>2]; o['auc_mismo_raga']=float(np.mean([x[0] for x in v])) if v else None; o['n_mismo_raga']=len(v)
            else: # entrena con desarrollo, prueba con interpretes reservados y (para Nada) ragas apartados; suelo: cada reservado contra los otros
                h=tabla_real(R,F,reserva=True); h=h.sub(np.isin(h.est,KH)); sp=np.full(len(t.un),np.nan); sh=[]
                fp=pliegues(t.gr,min(5,len(np.unique(t.gr))),rng)
                for f in set(fp.values()):
                    m=np.array([fp[x]==f for x in t.gr])
                    if m.all(): m2=m
                    else: m2=~m
                    Xt=np.r_[t.X[m2],r.X]; et=np.r_[t.est[m2],r.est]; y=np.r_[np.ones(m2.sum()),np.zeros(len(r.un))]; c=logistica(normaliza(Xt,et,r.X,r.est),y,pesos(y,et)); g=lambda z,i:np.c_[normaliza(z.X[i],z.est[i],r.X,r.est),np.ones(i.sum())]@c; sp[m]=g(t,m); sh.append(g(h,np.ones(len(h.un),bool)))
                sh=np.mean(sh,0); A,D=resumen(sp,t.est,sh,h.est); q=ic_auc(t,h,sp,sh,rng); todo=junta(r,h); S=[]
                for i in np.unique(h.gr): P=h.sub(h.gr==i); X=todo.sub((todo.gr!=i)&np.isin(todo.est,np.unique(P.est))); s=puntua(P,X,rng); S.append(resumen(s[0],P.est,s[1],X.est))
                o.update(auc=A,auc_ic=q[:,0].tolist(),d=D,d_ic=q[:,1].tolist(),suelo_auc=np.mean([x[0] for x in S]),suelo_d=np.mean([x[1] for x in S]))
        # distancia, con todas las formas
        r=tabla_real(R,F); Ur=unidades(r); Ut=unidades(tabla_nada(N,F)); Uh=unidades(tabla_real(R,F,reserva=True)) if res else Ur; L=[]; Z={e:[] for e in KH}
        for (u,e),(v,g,ra) in Ut.items(): z,d=dist(v,referencia(Ur,e)); L.append((u,e,d)); Z[e].append(z) if e in KH and '|khayal|' in u else None
        H=[(g,e,dist(v,referencia(Ur,e,None if res else g))) for (u,e),(v,g,_) in Uh.items() if e in KH]; h=[x[2][1] for x in H]
        dk=[(x[2],x[0].split('|')[0]) for x in L if '|khayal|' in x[0]]
        if dk: o.update(D=np.mean([x[0] for x in dk]),D_ic=ic([x[0] for x in dk],rng,[x[1] for x in dk]),D_real=np.mean(h),D_real_ic=ic(h,rng,[x[0] for x in H]))
        o['_piezas']={u+'·'+e:d for u,e,d in L}
        q=[]  # ¿varian las piezas de Nada entre si tanto como los videos? 1 = igual; muy por debajo = piezas clonicas
        for e in KH:
            a1=[v for (u,x),(v,_,_) in Ut.items() if x==e and '|khayal|' in u]; b1=[v for (u,x),(v,_,_) in Ur.items() if x==e]
            if len(a1)>3: q.append(np.nanmedian(np.nanstd(np.array(a1),0)/(np.nanstd(np.array(b1),0)+1e-9)))
        o['variedad_entre_piezas']=float(np.mean(q)) if q else None
        dh=[]  # dhrupad: un solo cantante; la referencia es el mismo en otro video
        K={k:v for k,v in Ur.items() if k[1].startswith('dhr')}
        for (u,e) in K:
            q=[v[0] for (x,y),v in K.items() if y==e and x!=u]; dh.append(math.sqrt(np.nanmean(np.clip((K[(u,e)][0]-np.nanmean(q,0))/(np.nanstd(q,0)+1e-6),-5,5)**2)))
        o['D_dhrupad_mismo_cantante']=float(np.mean(dh))
        c={}
        for u,e,d in L: rg,fo,_,_,_=u.split('|'); c.setdefault((rg,fo),[]).append(d)
        o['por_raga_forma']={f'{x}|{y}':[round(float(np.mean(v)),2),len(v)] for (x,y),v in c.items()}
        o['por_estrato']={}
        for e in KH+['dhr-alap','dhr-tala']:
            for fo in sorted({x['forma'] for x in N}): 
                v=[(d,u.split('|')[0]) for u,x,d in L if x==e and f'|{fo}|' in u]
                if v: o['por_estrato'][f'{fo}|{e}']=[round(float(np.mean([x[0] for x in v])),2),*ic([x[0] for x in v],rng,[x[1] for x in v]),len(v)]
        if not res and dk: # rasgos que delatan: sesgo medio en unidades entre interpretes
            G=[]
            for e in KH:
                if not Z[e]: continue
                m=np.nanmean(Z[e],0); ref=referencia(Ur,e); si=np.nanstd((ref[2]-ref[0])/ref[1],0); lo=np.nanmin(ref[2],0);hi=np.nanmax(ref[2],0); x=np.nanmean([v[0] for (u,y),v in Ut.items() if y==e and '|khayal|' in u],0)
                for i,f in enumerate(F): G.append((f,e,float(m[i]),float(x[i]),float(ref[0][i]),float(lo[i]),float(hi[i]),bool(x[i]<lo[i] or x[i]>hi[i])))
            o['rasgos']=G
    # C
    dev=[v for v in R if not v['reserva']]; Q=Ragas([(v['raga'],v['id'],v['notas']) for v in dev]); M=Q.modelo(); C=out['C']={}; fil=[]
    for x in N:
        for e in x['ext']:
            if EQ.get(x['raga']) not in M or len(e['notas'])<80: continue
            fil.append((x['raga'],x['forma'],x['semilla'],e['es'],reconoce(e['notas'],M,EQ[x['raga']]),orden_ok(e['notas'],M,EQ[x['raga']],rng)))
    if fil:
        g=[f[0] for f in fil]; C.update(n=len(fil),candidatos=len(M),primero=np.mean([f[4]['puesto']==1 for f in fil]),primero_ic=ic([f[4]['puesto']==1 for f in fil],rng,g),primero_sin_parientes=np.mean([f[4]['puesto_fam']==1 for f in fil]),margen=np.mean([f[4]['margen'] for f in fil]),margen_ic=ic([f[4]['margen'] for f in fil],rng,g),orden_z=np.mean([f[5] for f in fil]),orden_z_ic=ic([f[5] for f in fil],rng,g))
        C['por_raga']={r:dict(primero=float(np.mean([f[4]['puesto']==1 for f in fil if f[0]==r])),sin_parientes=float(np.mean([f[4]['puesto_fam']==1 for f in fil if f[0]==r])),margen=round(float(np.mean([f[4]['margen'] for f in fil if f[0]==r])),3),orden_z=round(float(np.mean([f[5] for f in fil if f[0]==r])),1),se_confunde=sorted({f[4]['primero'] for f in fil if f[0]==r and f[4]['puesto']>1})) for r in dict.fromkeys(g)}
        C['_piezas']={f'{f[0]}|{f[1]}|{f[2]}|{f[3]}':f[4]['margen'] for f in fil}
    # D
    b=[(x['raga'],x['forma'],x['semilla'],e['es'],e['copia']) for x in N for e in x['ext'] if e.get('copia')]
    if b:
        B=json.load(open(os.path.join(AQ,'cache','copia.json'))); v=[q[4]['bits'] for q in b]; w=[q[0] for q in B['maximo']]
        out['D']=dict(n=len(b),mediana=float(np.median(v)),maximo=max(v),avisos=sum(x>UMBRAL['aviso'] for x in v),copias=sum(x>UMBRAL['copia'] for x in v),real_mediana=float(np.median(w)),real_p95=float(np.percentile(w,95)),real_maximo=max(w),sospechosas=['|'.join(q[:4])+f" {q[4]['bits']} bits, {q[4]['notas']} notas" for q in b if q[4]['bits']>UMBRAL['aviso']])
    # E
    E=out['E']={}
    for e in('lento','vivo'):
        n=[(repite(x2['notas']),x['raga']) for x in kh for x2 in x['ext'] if x2['es']==e]; n=[z for z in n if z[0] is not None]
        rr=[(repite([q for q in v['notas'] if q[0]>=v['tramos'][-1][0]]),v['artista']) for v in R if v['es']==e and v['reserva']==res]; rr=[z for z in rr if z[0] is not None]
        if n and rr: E['dentro_'+e]=dict(nada=np.mean([z[0] for z in n]),nada_ic=ic([z[0] for z in n],rng,[z[1] for z in n]),real=np.mean([z[0] for z in rr]),real_ic=ic([z[0] for z in rr],rng,[z[1] for z in rr]),real_p10_p90=np.percentile([z[0] for z in rr],[10,90]).tolist(),n=[len(n),len(rr)])
    ps=[];
    for i,x in enumerate(kh):
        for y in kh[i+1:]:
            if x['raga']==y['raga']:
                for p in x['ext']:
                    for q in y['ext']:
                        if p['es']==q['es']!='alap': c=comparte(p['notas'],q['notas']); ps.append((c,x['raga'])) if c is not None else None
    V=[v for v in R if res or not v['reserva']]; pr=[];po=[]
    for i,v in enumerate(V):
        for w in V[i+1:]:
            if v['artista']!=w['artista']:
                if v['raga']==w['raga'] or (not res and (int(v["id"])*31+int(w["id"]))%6==0): c=comparte(v['notas'],w['notas']); (pr if v['raga']==w['raga'] else po).append(c) if c is not None else None
    if ps: E['entre_semillas']=dict(nada=np.mean([z[0] for z in ps]),nada_ic=ic([z[0] for z in ps],rng,[z[1] for z in ps]),n=[len(ps),len(pr)],real_mismo_raga_otro_interprete=np.mean(pr) if pr else None,real_ic=ic(pr,rng) if len(pr)>1 else None,real_otro_raga=np.mean(po) if po else None)
    out['auditor']=dict(pasan=sum(1 for x in N if x.get('audita')),n=len(N))
    return out

def limpio(o):
    if isinstance(o,dict): return {k:limpio(v) for k,v in o.items() if not str(k).startswith('_')}
    if isinstance(o,(list,tuple)): return [limpio(x) for x in o]
    if isinstance(o,(np.floating,float)): return None if not np.isfinite(o) else round(float(o),4)
    return o.item() if isinstance(o,np.generic) else o
def f(x,n=2): return '  - ' if x is None or (isinstance(x,float) and not math.isfinite(x)) else f'{x:.{n}f}'
def iv(v,n=2): return f'[{f(v[0],n)}–{f(v[1],n)}]'
def muestra(o, tit):
    print(f'\n=== {tit} ===')
    for J,n in(('A','melodía'),('B','curva y tiempo')):
        x=o[J]
        if 'auc' in x: print(f"Juez {J} ({n}), khayal: separación {f(x['auc'])} {iv(x['auc_ic'])}, d {f(x['d'])} | a tamaño de un intérprete {f(x.get('auc_igualado'))}, d {f(x.get('d_igualado'))} | SUELO humano {f(x['suelo_auc'])}, d {f(x['suelo_d'])}"+(f" (de {f(x['suelo_auc_rango'][0])} a {f(x['suelo_auc_rango'][1])}) | mismo raga {f(x['auc_mismo_raga'])} (n={x['n_mismo_raga']}) | "+' '.join(f"{e} {f(x['auc_'+e])}" for e in KH) if 'suelo_auc_rango' in x else ''))
        if 'D' in x: print(f"         distancia {f(x['D'])} {iv(x['D_ic'])}  frente a humano {f(x['D_real'])} {iv(x['D_real_ic'])}; variedad entre piezas {f(x['variedad_entre_piezas'])} de la real")
        if x['por_estrato']: print('         por forma: '+'; '.join(f"{k.replace('|',' ')} {v[0]} {iv(v[1:3])}" for k,v in x['por_estrato'].items())+f"; (Bhawalkar frente a sí mismo {f(x['D_dhrupad_mismo_cantante'])})")
    c=o['C']
    if c: print(f"Juez C (raga): primero {f(100*c['primero'],0)} % {iv([100*z for z in c['primero_ic']],0) if c['primero_ic'][0] is not None else ''} de {c['candidatos']} candidatos, {f(100*c['primero_sin_parientes'],0)} % sin contar parientes; margen {f(c['margen'],3)}; orden de notas {f(c['orden_z'],1)} sigmas sobre barajado (n={c['n']})")
    d=o.get('D')
    if d: print(f"Juez D (copia): mediana {f(d['mediana'],1)} bits, máximo {f(d['maximo'],1)}; avisos {d['avisos']}, copias {d['copias']} de {d['n']} | entre grabaciones reales: mediana {f(d['real_mediana'],1)}, p95 {f(d['real_p95'],1)}, máximo {f(d['real_maximo'],1)}"); [print('         revisar:',s) for s in d['sospechosas']]
    for k,e in o['E'].items():
        if k=='entre_semillas': print(f"Juez E entre semillas: comparten {f(100*e['nada'],0)} % {iv([100*(z or 0) for z in e['nada_ic']],0)} de giros de 5 notas; dos intérpretes del mismo raga {f(100*e['real_mismo_raga_otro_interprete'],0) if e['real_mismo_raga_otro_interprete'] is not None else '-'} %")
        else: print(f"Juez E {k}: repite {f(100*e['nada'],0)} % {iv([100*(z or 0) for z in e['nada_ic']],0)}; real {f(100*e['real'],0)} % (p10-p90 {iv([100*z for z in e['real_p10_p90']],0)})")
    print(f"Auditor propio de Nāda: {o['auditor']['pasan']}/{o['auditor']['n']}")
    if 'por_raga_forma' in o['A']:
        fo=list(dict.fromkeys(k.split('|')[1] for k in o['A']['por_raga_forma'])); print('\nDistancia A/B por raga y forma (menos es más humano)'); print('raga'.ljust(12)+''.join(x.rjust(16) for x in fo)+'   C 1.º  margen')
        for r in dict.fromkeys(k.split('|')[0] for k in o['A']['por_raga_forma']):
            q=c.get('por_raga',{}).get(r,{}); print(r.ljust(12)+''.join((f(o['A']['por_raga_forma'][f'{r}|{x}'][0])+' / '+f(o['B']['por_raga_forma'][f'{r}|{x}'][0]) if f'{r}|{x}' in o['A']['por_raga_forma'] else '-').rjust(16) for x in fo)+f"   {f(100*q.get('primero',float('nan')),0):>4} % {f(q.get('margen'),2)}  {', '.join(q.get('se_confunde',[]))}")
    if 'rasgos' in o['A']:
        g=sorted(o['A']['rasgos']+o['B']['rasgos'],key=lambda x:-abs(x[2])); print('\nLo que más delata a Nāda (z frente a los vídeos reales; * = fuera del rango de todos los intérpretes)')
        for x in g[:22]: print(f"{x[2]:+5.1f}{'*' if x[7] else ' '} {x[1]:6}{x[0]:14}{DESC[x[0]]:44} Nāda {x[3]:7.2f}  real {x[4]:7.2f} [{x[5]:.2f}–{x[6]:.2f}]")

def main():
    p=argparse.ArgumentParser(); p.add_argument('src',nargs='?',default=BASE); p.add_argument('--semillas',default='j1,j2'); p.add_argument('--otras',type=int,default=1); p.add_argument('--ragas'); p.add_argument('--formas',default='khayal,dhrupad,contemplativa,instrumental'); p.add_argument('--ins',default='voz'); p.add_argument('--min',type=int,default=30); p.add_argument('--contra'); p.add_argument('--orden',help='archivos .js en orden, si la carpeta trae otros'); p.add_argument('--json'); p.add_argument('--sin-copia',action='store_true'); p.add_argument('--validar',action='store_true'); p.add_argument('--reserva',action='store_true'); a=p.parse_args()
    t0=time.time(); R=carga_real(); N=rinde(a.src,a,1 if a.validar else 0)
    if a.reserva and not os.environ.get('JUEZ_RESERVA_FALSA'): open(os.path.join(AQ,'usos-reserva.log'),'a',encoding='utf8').write(time.strftime('%F %T ')+' '.join(sys.argv[1:])+'\n')
    o=evalua(N,R,a,np.random.default_rng(1),a.reserva); muestra(o,os.path.abspath(a.src)); sal={'src':a.src,'args':vars(a),'resultado':limpio(o)}
    if a.contra:
        N2=rinde(a.contra,a); o2=evalua(N2,R,a,np.random.default_rng(1),a.reserva,None if a.reserva else {J:o[J].get('_suelo') for J in 'AB'} if '_suelo' in o['A'] else None); muestra(o2,os.path.abspath(a.contra)); rng=np.random.default_rng(2); print('\n=== diferencia emparejada (segunda menos primera; negativo = más cerca de lo humano en A y B; en C, positivo = mejor) ==='); dif={}
        for J in 'ABC':
            x,y=o[J].get('_piezas',{}),o2[J].get('_piezas',{}); k=[q for q in x if q in y and ('|khayal|' in q)]
            if k: v=[y[q]-x[q] for q in k]; dif[J]=[float(np.mean(v)),ic(v,rng,[q.split('|')[0] for q in k]),len(k)]; print(f"{J}: {dif[J][0]:+.3f} IC95 {iv(dif[J][1],3)} (n={len(k)}, remuestreo por raga)")
        if 'rasgos' in o['A'] and 'rasgos' in o2['A']:
            h=[(x,y) for J in 'AB' for x,y in zip(o[J]['rasgos'],o2[J]['rasgos'])]; h.sort(key=lambda q:abs(q[1][2])-abs(q[0][2])); print('rasgos que más se acercan (z antes -> después):'); [print(f"  {x[2]:+.1f} -> {y[2]:+.1f}  {x[1]:6}{DESC[x[0]]}") for x,y in h[:6]]; print('y que más se alejan:'); [print(f"  {x[2]:+.1f} -> {y[2]:+.1f}  {x[1]:6}{DESC[x[0]]}") for x,y in h[::-1][:6]]
        sal.update(contra=limpio(o2),diferencia=dif)
    if a.validar: import validar; sal['validacion']=limpio(validar.corre(R,N,sys.modules[__name__]))
    if a.json: json.dump(sal,open(a.json,'w',encoding='utf8'),ensure_ascii=False,indent=1)
    print(f'\n{time.time()-t0:.0f} s')
if __name__=='__main__': main()
