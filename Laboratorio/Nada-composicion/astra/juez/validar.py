"""Pruebas del propio juez: trampas, contraejemplos y controles. Se llama con juez.py --validar"""
import numpy as np, json, subprocess, os
def corre(R, N, J):
    rng=np.random.default_rng(3); o={}; fA=[f for f in J.DESC if f[0]=='a']; fB=[f for f in J.DESC if f[0]=='b']; fM=['m_grano','m_huecosCortos','m_huecosMedios']; kh=[x for x in N if x['forma']=='khayal']; dev=[v for v in R if not v['reserva']]
    k=lambda t:t.sub(np.isin(t.est,J.KH))
    def prueba(F,cn,cr='vent'):
        r=k(J.tabla_real(R,F,cr)); t=J.tabla_nada(kh,F,cn); s=J.puntua(t,r,rng,porvideo=False); a,d=J.resumen(s[0],t.est,s[1],r.est); Ur=J.unidades(r); D=np.mean([J.dist(v,J.referencia(Ur,e))[1] for (u,e),(v,_,_) in J.unidades(t).items()]); return dict(auc=a,d=d,D=D)
    print('\n--- validación del juez ---')
    for n,F in(('solo huellas del medidor',fM),('A',fA),('B',fB)):
        o[n]={c:prueba(F,c) for c in('cruda','vent','doble')}; o[n]['real solo e==1']=prueba(F,'vent','firme'); print(n.ljust(26)+' | '.join(f"{a}: {x['auc']:.2f} d {x['d']:.2f} D {x['D']:.2f}" for a,x in o[n].items()))
    g={'altura fina (ondula, notaMovida, afinaVaria, entrada)':['b_ondula','b_notaMovida','b_afinaVaria','b_entrada'],'deslizamiento (vel, velAlta, seMueve, quieta, ondaLenta)':['b_vel','b_velAlta','b_seMueve','b_quieta','b_ondaLenta'],'frases y pausas':['b_suena','b_frase','b_fraseVaria','b_pausa','b_pausaVaria'],'ritmo de notas':['b_notas_s','b_toques_s','b_ioi','b_ioiVaria','b_rapidas','b_ioiSalto','b_dur','b_durVaria','b_larga']}
    o['grupos']={}
    for n,F in g.items(): x=prueba(F,'vent'); y=prueba([f for f in fB if f not in F],'vent'); o['grupos'][n]=dict(solo=x['auc'],sin=y['auc']); print(f"B solo con {n}: {x['auc']:.2f}; sin ello {y['auc']:.2f}")
    # control nulo: videos reales al azar haciendo de sospechoso
    for n,F in(('A',fA),('B',fB)):
        r=k(J.tabla_real(R,F)); v=[]
        for _ in range(12):
            u=rng.choice(np.unique(r.un),10,replace=False); m=np.isin(r.un,u); P=r.sub(m); X=r.sub(~m); s=J.puntua(P,X,rng); v.append(J.resumen(s[0],P.est,s[1],X.est)[0])
        o['nulo_'+n]=[np.mean(v),np.std(v)]; print(f'control nulo {n} (10 vídeos reales al azar): {np.mean(v):.2f} ± {np.std(v):.2f}')
    # C: suelo real y contraejemplos
    Q=J.Ragas([(v['raga'],v['id'],v['notas']) for v in dev]); rs=[v['raga'] for v in dev]; L=[]
    for v in dev:
        if rs.count(v['raga'])>1:
            M=Q.modelo((v['id'],)); x=J.reconoce(v['notas'],M,v['raga']); L.append((x['puesto']==1,x['puesto_fam']==1,x['puesto'],J.orden_ok(v['notas'],M,v['raga'],rng,10),x['margen']))
    L=np.array(L,float); o['C_real']=dict(n=len(L),primero=L[:,0].mean(),sin_parientes=L[:,1].mean(),entre3=(L[:,2]<=3).mean(),orden_z=L[:,3].mean(),margen=L[:,4].mean()); print(f"C real (vídeo apartado, otro del mismo raga en el modelo, n={len(L)}): primero {L[:,0].mean():.0%}, entre 3 {(L[:,2]<=3).mean():.0%}, orden {L[:,3].mean():.1f} sigmas, margen {L[:,4].mean():.3f}")
    M=Q.modelo(); ok=[];mal=[];bar=[];esc={x['raga']:x['esc'] for x in kh}; seg=[]
    for x in kh:
        for e in x['ext']:
            if len(e['notas'])<80: continue
            ra=J.EQ[x['raga']]; ok.append(J.reconoce(e['notas'],M,ra)['puesto_fam']==1); s=np.array([q[2] for q in e['notas']]); p=rng.permutation(s); b=[[q[0],q[1],int(y),q[3]] for q,y in zip(e['notas'],p)]; bar.append(J.orden_ok(b,M,ra,rng,10))
            for r2 in esc: # la misma pieza llevada a otra escala: ¿sigue diciendo el raga viejo? ¿dice el nuevo?
                if r2==x['raga'] or len(esc[r2])!=len(esc[x['raga']]): continue
                A,B=sorted(esc[x['raga']]),sorted(esc[r2]); z=[[q[0],q[1],12*(q[2]//12)+(B[A.index(q[2]%12)] if q[2]%12 in A else q[2]%12),q[3]] for q in e['notas']]; mal.append(J.reconoce(z,M,ra)['puesto_fam']==1); y=J.reconoce(z,M,J.EQ[r2]); seg.append(y['puesto_fam']==1)
    o['C_contra']=dict(original=np.mean(ok),cambiada_sigue_diciendo_el_viejo=np.mean(mal),cambiada_dice_el_nuevo=np.mean(seg),barajada_orden_z=np.mean(bar),n=[len(ok),len(mal)]); print('C contraejemplos:',{a:(round(float(b),2) if not isinstance(b,list) else b) for a,b in o['C_contra'].items()})
    r=subprocess.run(['node','prueba-copia.cjs'],cwd=J.AQ,capture_output=True,text=True,encoding='utf8'); o['D_positiva']=json.loads(r.stdout); print('D positiva:',json.dumps(o['D_positiva']))
    return o
