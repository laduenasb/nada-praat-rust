"""python fiabilidad.py tr.json · ¿qué estadísticas aguantan cambiar la curva de Nāda (N) por la de AUTRIM (A), o quedarse con lo firme (F)?"""
import sys;from comun import *
V=carga(sys.argv[1])
def empareja(X,Y,tol=.06):
    """nota a nota: misma altura y solape >= 50 % de la más corta"""
    ok=0;j=0
    for t,d,s,*_ in X:
        while j<len(Y) and Y[j][0]+Y[j][1]<t:j+=1
        k=j
        while k<len(Y) and Y[k][0]<t+d:
            u=min(t+d,Y[k][0]+Y[k][1])-max(t,Y[k][0])
            if Y[k][2]==s and u>=.5*min(d,Y[k][1]):ok+=1;break
            k+=1
    return ok
tot=collections.Counter();aj={'N':[0,0],'A':[0,0]}
for v in V:
    w=v['valido'];q=lambda L,k:[n for n in L if n[4]==k and any(a<=n[0] and n[0]+n[1]<=b for a,b in w)]
    for k in(0,1):
        X,Y=q(v['N'],k),q(v['A'],k);tot['nN',k]+=len(X);tot['nA',k]+=len(Y);tot['p',k]+=empareja(X,Y);tot['r',k]+=empareja(Y,X)
        if k==0:
            L=[n for n in X if n[1]>=.25];M=[n for n in Y if n[1]>=.25];tot['L']+=len(L);tot['pL']+=empareja(L,Y);tot['M']+=len(M);tot['rL']+=empareja(M,X)
    for f in 'NA':
        _,a,n=en_escala(frases(v,f,ventana=w),v['escala']);aj[f][0]+=a;aj[f][1]+=n
for k,no in((0,'notas quietas'),(1,'toques')):print(f"{no}: Nāda {tot['nN',k]}, AUTRIM {tot['nA',k]}; de las de Nāda está en AUTRIM {100*tot['p',k]/tot['nN',k]:.1f} %; de las de AUTRIM está en Nāda {100*tot['r',k]/tot['nA',k]:.1f} %")
print(f"quietas de 0,25 s o más: {100*tot['pL']/tot['L']:.1f} % (n={tot['L']}) y {100*tot['rL']/tot['M']:.1f} % (n={tot['M']})")
print('notas quietas ajenas a la escala (incluye kan y notas de paso legítimas): '+', '.join(f"{f} {100*a/n:.1f} %" for f,(a,n) in aj.items()))
# cada estadística: parecido del mismo vídeo entre fuentes frente a parecido con los otros vídeos, y correlación de lo que se aparta de la media
def est(v,f,toq=False,w=None):
    F=frases(v,f,toq,w);T=trans(F);i,z=ini_fin(v,f,ventana=w)
    r={'peso (tiempo quieto)':peso(F),'peso (cuenta)':peso(F,False),'reposo final (cuenta)':z[0],'nota inicial':i,'transiciones dirigidas':T}
    for n in(3,4):r[f'{n}-gramas']=ngramas(F,n)
    return r
def vec(L):
    if isinstance(L[0],collections.Counter):
        K=sorted(set().union(*L));K=[k for k in K if sum(c[k] for c in L)>=20];M=np.array([[c[k] for k in K] for c in L],float)
    else:M=np.array([np.ravel(x) for x in L],float)
    return M/np.maximum(1,M.sum(1,keepdims=True))
def tabla(f1,t1,f2,t2,vent):
    X=[est(v,f1,t1,v['valido'] if vent else None) for v in V];Y=[est(v,f2,t2,v['valido'] if vent else None) for v in V]
    print(f'\n{f1}{"+toques" if t1 else ""} contra {f2}{"+toques" if t2 else ""}: r = correlación de las desviaciones respecto a la media de todos los vídeos; acierta = la otra fuente del MISMO vídeo es la más parecida entre {len(V)}')
    for k in X[0]:
        M=vec([x[k] for x in X]+[y[k] for y in Y]);A,B=M[:len(V)],M[len(V):];A=A-A.mean(0);B=B-B.mean(0)
        r=[coseno(a,b) for a,b in zip(A,B)];h=np.mean([int(np.argmax([coseno(a,b) for b in B])==i) for i,a in enumerate(A)])
        print(f'  {k:26s} r mediana {np.median(r):.2f}  peor décimo {np.percentile(r,10):.2f}  acierta {100*h:.0f} %')
tabla('N',0,'A',0,1);tabla('N',1,'A',1,1);tabla('N',0,'F',0,0)
