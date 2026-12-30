"""El juez de curva y melodia de siempre, con Nada medida desde el AUDIO (nada.exe, igual que los videos) y con la curva teorica. python juez_audio.py <carpeta json>"""
import sys,os,json,subprocess,numpy as np
sys.path.insert(0,os.path.abspath('../juez')); import juez as J
js=r"""const K=require('../juez/comun.cjs'),fs=require('fs'),p=require('path'),d=process.argv[1],G='SrRgGmMPdDnN',o=[];const E={Bhairav:'S r G m P d N',Deshkar:'S R G P D',Todi:'S r g M P d N',Bhimpalasi:'S R g m P D n',Marwa:'S r G M D N',Yaman:'S R G M P D N',Bhoopali:'S R G P D',Kamod:'S R G m M P D N',Malkauns:'S g m d n'};
for(const f of fs.readdirSync(d).filter(f=>f.endsWith('.json'))){const r=f.slice(0,-5),D=K.Notas.aplica(K.Notas.abre(JSON.parse(fs.readFileSync(p.join(d,f)))),[]),M=K.mide(D.c,D.e),esc=E[r].split(' ').map(x=>G.indexOf(x));o.push({raga:r,vent:K.ventanas(M,[[60,D.n/100,'lento']],esc,D.c,D.e)})}console.log(JSON.stringify(o))"""
N=json.loads(subprocess.run(['node','-e',js,sys.argv[1]],capture_output=True,text=True,encoding='utf8',check=True).stdout)
R=[v for v in J.carga_real() if not v['reserva']]; W=[(w,v['artista'],v['id']) for v in R for w in v['vent'] if w['es']=='lento']; F=lambda J_:[f for f in J.DESC if f.startswith(J_)]
rng=np.random.default_rng(1)
for q,n in(('a_','melodia'),('b_','curva y tiempo')):
    fs=F(q); X=np.array([[w['r'].get(f) if w['r'].get(f) is not None else np.nan for f in fs] for w,_,_ in W],float); Y=np.array([[w['r'].get(f) if w['r'].get(f) is not None else np.nan for f in fs] for x in N for w in x['vent']],float); ra=np.array([x['raga'] for x in N for w in x['vent']]); g=np.array([a for _,a,_ in W])
    m,s=np.nanmean(X,0),np.nanstd(X,0)+1e-9; X=np.nan_to_num((X-m)/s); Y=np.nan_to_num((Y-m)/s)
    def ent(P,Q): C=(np.cov(P.T)+np.cov(Q.T))/2+.3*np.eye(P.shape[1]); return np.linalg.solve(C,P.mean(0)-Q.mean(0))
    au=lambda p,n:np.mean(p[:,None]>n[None]); o=[au(X[g==a]@(w:=ent(X[g!=a],Y[ra!=r])),Y[ra==r]@w) for a in set(g) if (g==a).sum()>5 for r in set(ra)]
    su=[]; # un interprete frente al resto, medio y medio
    for a in set(g):
        i=np.where(g==a)[0]; 
        if len(i)<16: continue
        k=np.where(g!=a)[0]; vi=np.array([W[j][2] for j in i]); vs=sorted(set(vi)); 
        if len(vs)<2: continue
        A=i[np.isin(vi,vs[::2])]; B_=i[np.isin(vi,vs[1::2])]; k=rng.permutation(k); w=ent(X[A],X[k[::2]]); su.append(au(X[B_]@w,X[k[1::2]]@w))
    z=Y.mean(0); t=np.argsort(-abs(z))[:5]; print(f"{n}: Nada (audio) se separa {100*np.mean(o):.0f} % | un cantante del resto {100*np.mean(su):.0f} % | lo que mas:",', '.join(f"{J.DESC[fs[j]]} {z[j]:+.1f}" for j in t))
