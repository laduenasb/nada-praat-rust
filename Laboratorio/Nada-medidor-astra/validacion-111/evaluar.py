from base import *
from collections import defaultdict,deque

def notes(x):
    q=np.floor((x+50)/100)
    edges=np.r_[0,np.where(q[1:]!=q[:-1])[0]+1,len(q)]
    return [(l,q[l]) for l in edges[:-1][np.diff(edges)>=12] if np.isfinite(q[l])]
def match(pred,truth):
    pool=defaultdict(deque)
    for t,g in truth:pool[g].append(t)
    hist=np.zeros(11,int)
    for t,g in pred:
        p=pool[g]
        while p and p[0]<t-10:p.popleft()
        if p and p[0]<=t+10:hist[abs(t-p.popleft())]+=1
    return hist
names='referencia comunes aciertos50 aciertos20 octava ausentes extra notas_ref notas_app pares recuperables_extra'.split()
metrics='cobertura acuerdo50 acuerdo20 octava_pct rendimiento50 precision exhaustividad mediana_ms'.split()
def stats(mat):
    n,k,f,t,o,_,_,nr,na,h,_=mat[...,:len(names)].T
    hist=mat[...,len(names):].cumsum(axis=-1)
    med=sum((hist<=((h[...,None]-j)//2)).sum(axis=-1) for j in (0,1))*5
    with np.errstate(invalid='ignore',divide='ignore'):
        return np.stack([100*k/n,100*f/k,100*t/k,100*o/k,100*f/n,100*h/na,100*h/nr,np.where(h,med,np.nan)],axis=-1)
def summary(meta,v):
    return {**meta,**dict(zip(names,v)),**dict(zip(metrics,stats(v).round(5)))}
def worst(i,m,g,c,x,mask,d,octv):
    bad=mask&(d>=50)
    # Vecindad de 100 ms para reconocer movimiento, sin atravesar huecos
    rapid=np.abs(shift(x,5)-shift(x,-5))>=100
    grave=x<=-300
    kinds={'octava':octv,'movimiento':rapid&~octv,'grave':grave&~rapid&~octv,'otro':~grave&~rapid&~octv}
    counts={k:int((bad&v).sum()) for k,v in kinds.items()}
    kind=max(counts,key=counts.get)
    sel=bad&kinds[kind]
    at=int(np.argmax(np.convolve(sel.astype(int),np.ones(100,int),'same')))
    ids=np.where(sel)[0];j=ids[np.argmin(abs(ids-at))]
    signed=c-x
    descr={'octava':'octava','movimiento':'cambio rápido en AUTRIM','grave':'registro bajo','otro':'intervalos diversos'}
    pattern=descr[kind]
    if i=='073':pattern='aprox. +100 cents localmente (120–180 s)'
    if i=='038':pattern='predominan distancias de un semitono, ejemplo cercano a cuarta'
    if i=='070':pattern='Nāda cerca de Sa en más de la mitad de los fallos'
    return dict(id=i,cantante=m,raga=g,comunes=mask.sum(),fallos=bad.sum(),pct=round(100*bad.sum()/mask.sum(),5),
                **counts,patron=pattern,cerca_Sa=(bad&(abs(c)<50)).sum(),semitono=(bad&(abs(d-100)<50)).sum(),octava_abajo=(bad&(abs(signed+1200)<50)).sum(),segundo=j/100,Nada_cent=round(c[j],2),AUTRIM_cent=x[j],
                cambio_ref_100ms=round(shift(x,5)[j]-shift(x,-5)[j],1),
                errores_1s=bad[max(0,j-50):j+50].sum())
def main():
    video=[];singer=[];tot=[];sync=[];ranking=[];local=[];groups=defaultdict(dict);seen={}
    for i,m,g,a,b,r in data():
        dup=i=='054'
        seen.setdefault(r['sha256'],[]).append(i)
        valid_t=valid(r);x=np.where(valid_t,arr(r),np.nan)
        ref=np.isfinite(x);truth=notes(x)
        k,plus,minus,zero,best=lag(a,r)
        assert k==0 and zero<=min(plus,minus)
        info=dict(id=i,cantante=m,raga=g,incluido=int(not dup))
        check=dict(**info,desfase_s=r['desfase'],optimo_ms=k*10,MAE_med_mas=plus,MAE_med_menos=minus,MAE_med_cero=zero,sa_ref=r['sa'])
        for version,obj in [('actual',a),('antigua',b)]:
            e=arr(obj,'e');c=arr(obj)+offset(obj,r)
            d=np.abs(c-x)
            check['delta_sa_'+version]=round(offset(obj,r),4)
            check['residuo_'+version]=round(np.nanmedian((c-x)[e==1]),4)
            for mode in ['segura','todo']:
                use=valid_t&np.isfinite(c)&((e==1) if mode=='segura' else (e>0))
                mask=use&ref
                octv=np.abs(d-1200)<50
                pred=notes(np.where(use,c,np.nan));hist=match(pred,truth)
                alt=arr(obj,'a')+offset(obj,r)
                rescue=mask&(d>=50)&(np.abs(alt-x)<50)
                v=np.r_[ref.sum(),mask.sum(),(mask&(d<50)).sum(),(mask&(d<20)).sum(),(mask&octv).sum(),
                        (ref&~use).sum(),(use&~ref).sum(),len(truth),len(pred),hist.sum(),rescue.sum(),hist]
                meta=dict(version=version,modo=mode)
                video.append(summary({**info,**meta},v))
                if dup:continue
                gr=groups[version,mode];gr[m]=gr.get(m,0)+v
                if version=='actual' and mode=='segura':ranking.append(worst(i,m,g,c,x,mask,d,octv))
        sync.append(check)
        if i=='073':
            for l in range(6000,24000,6000):
                sl=slice(l,l+6000)
                z=(arr(a)+offset(a,r)-x)[sl]
                z=z[(arr(a,'e')[sl]==1)&np.isfinite(z)]
                local.append(dict(inicio=l/100,fin=(l+6000)/100,n=len(z),mediana=np.median(z),mas100=(abs(z-100)<50).sum(),fallos=(abs(z)>=50).sum()))
    write('local073',local)
    assert [ids for ids in seen.values() if len(ids)>1]==[['054','061']]
    write('sincronia',sync);write('videos',video)
    write('peores',sorted(ranking,key=lambda z:-z['pct'])[:10])
    artists=sorted(gr)
    weights=np.random.default_rng(33).multinomial(len(artists),np.ones(len(artists))/len(artists),10000)
    boot={};diff=[]
    for (ver,mode),gr in groups.items():
        meta=dict(version=ver,modo=mode)
        for m in artists:singer.append(summary(dict(cantante=m,**meta),gr[m]))
        mat=np.stack([gr[m] for m in artists])
        row=summary(meta,mat.sum(axis=0))
        samples=stats(weights@mat)
        boot[ver,mode]=samples,stats(mat.sum(axis=0))
        for k,(l,h) in zip(metrics,np.percentile(samples,[2.5,97.5],axis=0).T):
            row[k+'_inf']=round(l,5);row[k+'_sup']=round(h,5)
        tot.append(row)
    for mode in ['segura','todo']:
        delta,point=[x-y for x,y in zip(boot['actual',mode],boot['antigua',mode])]
        for k,p,(l,h) in zip(metrics,point,np.percentile(delta,[2.5,97.5],axis=0).T):
            diff.append(dict(modo=mode,metrica=k,diferencia=p,inf=l,sup=h))
    write('cantantes',singer);write('total',tot);write('diferencias',diff)
if __name__=='__main__':main()


